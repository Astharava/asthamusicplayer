//! One track at a time: decode, resample, equalise, buffer.
//!
//! [`Engine`] runs on an ordinary thread and keeps a short ring buffer full.
//! [`Renderer`] is handed to the sound card callback and only reads that buffer
//! and a few atomics: it never allocates, locks, logs or touches a file.

use super::decoder::{AudioError, AudioFile};
use super::eq::{EqSettings, Equalizer};
use super::resample::Resampler;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

/// Buffered audio, as a fraction of a second.
const BUFFER_DIVISOR: u32 = 4;
/// Time taken to fade in or out, to avoid clicks.
const RAMP_SECONDS: f32 = 0.005;

#[derive(Default)]
struct Shared {
    playing: AtomicBool,
    /// Linear gain, stored as `f32` bits.
    gain: AtomicU32,
    /// Frames taken from the ring since it was created.
    read: AtomicU64,
    /// Frames before this count are stale and must be skipped.
    discard_until: AtomicU64,
    /// The whole track is in the ring.
    ended: AtomicBool,
    underruns: AtomicU64,
}

pub struct Renderer {
    consumer: rtrb::Consumer<f32>,
    shared: Arc<Shared>,
    gain: f32,
    step: f32,
}

impl Renderer {
    /// Fills `out`, which holds interleaved frames of `channels` samples.
    pub fn render<T>(&mut self, out: &mut [T], channels: usize)
    where
        T: cpal::Sample + cpal::FromSample<f32>,
    {
        out.fill(T::from_sample(0.0));
        if channels == 0 {
            return;
        }
        let shared = &*self.shared;
        let mut read = shared.read.load(Ordering::Relaxed);
        let discard_until = shared.discard_until.load(Ordering::Acquire);
        if read < discard_until {
            let stale = usize::try_from(discard_until - read).unwrap_or(usize::MAX);
            let frames = stale.min(self.consumer.slots() / 2);
            if let Ok(chunk) = self.consumer.read_chunk(frames * 2) {
                chunk.commit_all();
                read += frames as u64;
            }
        }

        let playing = shared.playing.load(Ordering::Relaxed);
        let target = if playing {
            f32::from_bits(shared.gain.load(Ordering::Relaxed))
        } else {
            0.0
        };
        let wanted = out.len() / channels;
        let frames = wanted.min(self.consumer.slots() / 2);
        let mut used = 0;
        if let Ok(chunk) = self.consumer.read_chunk(frames * 2) {
            let (head, tail) = chunk.as_slices();
            let mut samples = head.iter().chain(tail).copied();
            for frame in out.chunks_exact_mut(channels).take(frames) {
                if !playing && self.gain == 0.0 {
                    break;
                }
                self.gain += (target - self.gain).clamp(-self.step, self.step);
                let (Some(left), Some(right)) = (samples.next(), samples.next()) else {
                    break;
                };
                let (left, right) = (left * self.gain, right * self.gain);
                match frame {
                    [mono] => *mono = T::from_sample((left + right) * 0.5),
                    [l, r, ..] => {
                        *l = T::from_sample(left);
                        *r = T::from_sample(right);
                    }
                    [] => {}
                }
                used += 1;
            }
            chunk.commit(used * 2);
        }
        shared.read.store(read + used as u64, Ordering::Release);

        if playing && used < wanted && !shared.ended.load(Ordering::Acquire) {
            shared.underruns.fetch_add(1, Ordering::Relaxed);
        }
    }
}

struct Output {
    producer: rtrb::Producer<f32>,
    shared: Arc<Shared>,
    rate: u32,
    /// Frames put into the ring since it was created.
    written: u64,
}

struct Track {
    file: AudioFile,
    resampler: Option<Resampler>,
    decoder_done: bool,
    /// Nothing has been read since the file was opened.
    fresh: bool,
}

pub struct Engine {
    output: Option<Output>,
    track: Option<Track>,
    eq: Equalizer,
    eq_settings: EqSettings,
    playing: bool,
    volume: f32,
    muted: bool,
    /// Where in the track the current stretch of buffered audio began.
    base_ms: u64,
    /// Ring frame count at which that stretch began.
    segment_start: u64,
    decoded: Vec<f32>,
    pending: Vec<f32>,
    pending_sent: usize,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    pub fn new() -> Self {
        Self {
            output: None,
            track: None,
            eq: Equalizer::new(48_000),
            eq_settings: EqSettings::default(),
            playing: false,
            volume: 1.0,
            muted: false,
            base_ms: 0,
            segment_start: 0,
            decoded: Vec::new(),
            pending: Vec::new(),
            pending_sent: 0,
        }
    }

    /// Creates the buffer for an output running at `rate` and returns the half
    /// that feeds it. A loaded track continues from where it was.
    pub fn connect(&mut self, rate: u32) -> Result<Renderer, AudioError> {
        if rate == 0 {
            return Err(AudioError::NoDevice("device reports a zero rate".into()));
        }
        let position = self.position_ms();
        let capacity = (rate / BUFFER_DIVISOR) as usize * 2;
        let (producer, consumer) = rtrb::RingBuffer::new(capacity);
        let shared = Arc::new(Shared::default());
        self.output = Some(Output {
            producer,
            shared: shared.clone(),
            rate,
            written: 0,
        });
        self.eq = Equalizer::new(rate);
        self.eq.set(self.eq_settings);
        self.publish();
        if self.track.is_some() {
            self.restart_at(position)?;
        }
        Ok(Renderer {
            consumer,
            shared,
            gain: 0.0,
            step: 1.0 / (rate as f32 * RAMP_SECONDS),
        })
    }

    /// Replaces the current track. The new one is paused at its start.
    pub fn load(&mut self, path: &Path) -> Result<(), AudioError> {
        self.stop();
        self.track = Some(Track {
            file: AudioFile::open(path)?,
            resampler: None,
            decoder_done: false,
            fresh: true,
        });
        self.restart_at(0)
    }

    pub fn play(&mut self) {
        self.playing = self.track.is_some();
        self.publish();
    }

    pub fn pause(&mut self) {
        self.playing = false;
        self.publish();
    }

    /// Unloads the track.
    pub fn stop(&mut self) {
        self.playing = false;
        self.track = None;
        self.drop_buffered(0);
        self.publish();
    }

    pub fn seek(&mut self, ms: u64) -> Result<(), AudioError> {
        if self.track.is_none() {
            return Ok(());
        }
        self.restart_at(ms)
    }

    /// `volume` runs from 0 to 1.
    pub fn set_volume(&mut self, volume: f32) {
        if volume.is_finite() {
            self.volume = volume.clamp(0.0, 1.0);
            self.publish();
        }
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        self.publish();
    }

    pub fn set_eq(&mut self, settings: EqSettings) {
        self.eq_settings = settings.clamped();
        self.eq.set(self.eq_settings);
    }

    pub fn volume(&self) -> f32 {
        self.volume
    }

    pub fn muted(&self) -> bool {
        self.muted
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn is_loaded(&self) -> bool {
        self.track.is_some()
    }

    pub fn duration_ms(&self) -> Option<u64> {
        self.track.as_ref().and_then(|t| t.file.duration_ms())
    }

    pub fn position_ms(&self) -> u64 {
        if self.track.is_none() {
            return 0;
        }
        let heard = self.output.as_ref().map_or(0, |o| {
            let frames = o
                .shared
                .read
                .load(Ordering::Acquire)
                .saturating_sub(self.segment_start);
            frames * 1000 / u64::from(o.rate)
        });
        let position = self.base_ms + heard;
        self.duration_ms().map_or(position, |d| position.min(d))
    }

    /// Every frame of the loaded track has been played.
    pub fn finished(&self) -> bool {
        let (Some(track), Some(output)) = (&self.track, &self.output) else {
            return false;
        };
        track.decoder_done
            && self.pending_sent >= self.pending.len()
            && output.shared.read.load(Ordering::Acquire) >= output.written
    }

    /// Times the sound card asked for audio that was not ready.
    pub fn underruns(&self) -> u64 {
        self.output
            .as_ref()
            .map_or(0, |o| o.shared.underruns.load(Ordering::Relaxed))
    }

    /// Tops up the ring buffer. Call every few milliseconds.
    pub fn pump(&mut self) -> Result<(), AudioError> {
        let (Some(output), Some(track)) = (&mut self.output, &mut self.track) else {
            return Ok(());
        };
        loop {
            let free = output.producer.slots() & !1;
            let count = (self.pending.len() - self.pending_sent).min(free);
            let next = &self.pending[self.pending_sent..self.pending_sent + count];
            if output.producer.push_entire_slice(next).is_ok() {
                self.pending_sent += count;
                output.written += (count / 2) as u64;
            }
            if self.pending_sent < self.pending.len() {
                return Ok(());
            }
            self.pending.clear();
            self.pending_sent = 0;
            if track.decoder_done {
                output.shared.ended.store(true, Ordering::Release);
                return Ok(());
            }

            self.decoded.clear();
            track.fresh = false;
            let more = match track.file.read(&mut self.decoded) {
                Ok(more) => more,
                Err(error) => {
                    // Play out what was decoded before the damage.
                    track.decoder_done = true;
                    return Err(error);
                }
            };
            match &mut track.resampler {
                Some(resampler) if more => resampler.process(&self.decoded, &mut self.pending)?,
                Some(resampler) => resampler.finish(&mut self.pending)?,
                None => self.pending.append(&mut self.decoded),
            }
            track.decoder_done = !more;
            self.eq.process(&mut self.pending);
        }
    }

    fn restart_at(&mut self, ms: u64) -> Result<(), AudioError> {
        let rate = self.output.as_ref().map(|o| o.rate);
        let Some(track) = &mut self.track else {
            return Ok(());
        };
        let ms = track.file.duration_ms().map_or(ms, |d| ms.min(d));
        // A freshly opened file is already at its start.
        if ms > 0 || !track.fresh {
            track.file.seek(ms)?;
        }
        track.decoder_done = false;
        track.resampler = match rate {
            Some(rate) if rate != track.file.sample_rate() => {
                Some(Resampler::new(track.file.sample_rate(), rate)?)
            }
            _ => None,
        };
        self.drop_buffered(ms);
        Ok(())
    }

    /// Marks everything already buffered as stale.
    fn drop_buffered(&mut self, base_ms: u64) {
        self.pending.clear();
        self.pending_sent = 0;
        self.eq.reset();
        self.base_ms = base_ms;
        self.segment_start = 0;
        if let Some(output) = &self.output {
            self.segment_start = output.written;
            output.shared.ended.store(false, Ordering::Release);
            output
                .shared
                .discard_until
                .store(output.written, Ordering::Release);
        }
    }

    fn publish(&self) {
        let Some(output) = &self.output else { return };
        let gain = if self.muted {
            0.0
        } else {
            self.volume * self.volume
        };
        output.shared.gain.store(gain.to_bits(), Ordering::Relaxed);
        output.shared.playing.store(self.playing, Ordering::Relaxed);
    }
}
