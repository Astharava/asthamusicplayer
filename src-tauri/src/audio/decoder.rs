//! Streaming decoder. Output is always interleaved stereo `f32` at the file's
//! own sample rate.

use std::fs::File;
use std::path::Path;
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::{Time, TimeBase};

/// Consecutive undecodable packets before a file is treated as broken.
const MAX_BAD_PACKETS: u32 = 64;

#[derive(Debug, Clone, thiserror::Error)]
pub enum AudioError {
    #[error("The file could not be opened. It may have been moved, renamed or deleted.")]
    Open(String),
    #[error("This file is damaged or is not a supported audio format.")]
    Unsupported(String),
    #[error("No audio output device is available.")]
    NoDevice(String),
}

impl AudioError {
    fn unsupported(error: impl std::fmt::Display) -> Self {
        Self::Unsupported(error.to_string())
    }

    /// Technical detail for the diagnostic log.
    pub fn detail(&self) -> &str {
        match self {
            Self::Open(d) | Self::Unsupported(d) | Self::NoDevice(d) => d,
        }
    }
}

pub struct AudioFile {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track_id: u32,
    time_base: Option<TimeBase>,
    sample_rate: u32,
    channels: usize,
    duration_ms: Option<u64>,
    /// Decoded samples not yet handed out (stereo).
    pending: Vec<f32>,
    scratch: Vec<f32>,
    /// Frames to drop after a seek that landed before the target.
    skip_frames: u64,
    ended: bool,
}

impl AudioFile {
    pub fn open(path: &Path) -> Result<Self, AudioError> {
        let file = File::open(path).map_err(|e| AudioError::Open(e.to_string()))?;
        let source = MediaSourceStream::new(Box::new(file), Default::default());
        let mut hint = Hint::new();
        if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
            hint.with_extension(extension);
        }
        let format = symphonia::default::get_probe()
            .probe(
                &hint,
                source,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(AudioError::unsupported)?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or_else(|| AudioError::unsupported("no audio track"))?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or_else(|| AudioError::unsupported("no audio parameters"))?;
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .map_err(AudioError::unsupported)?;

        let track_id = track.id;
        let time_base = track.time_base;
        let duration_ms = match (track.num_frames, params.sample_rate) {
            (Some(frames), Some(rate)) if rate > 0 => Some(frames * 1000 / u64::from(rate)),
            _ => None,
        };

        let mut this = Self {
            format,
            decoder,
            track_id,
            time_base,
            sample_rate: 0,
            channels: 0,
            duration_ms,
            pending: Vec::new(),
            scratch: Vec::new(),
            skip_frames: 0,
            ended: false,
        };
        // Some containers only reveal the real rate and layout once decoded.
        if !this.decode_packet()? {
            return Err(AudioError::unsupported("no decodable audio"));
        }
        Ok(this)
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    /// Channel count of the source file.
    pub fn channels(&self) -> usize {
        self.channels
    }

    pub fn duration_ms(&self) -> Option<u64> {
        self.duration_ms
    }

    /// Appends the next block of stereo frames. Returns `false` once the file
    /// is exhausted.
    pub fn read(&mut self, out: &mut Vec<f32>) -> Result<bool, AudioError> {
        loop {
            if !self.pending.is_empty() {
                out.append(&mut self.pending);
                return Ok(true);
            }
            if !self.decode_packet()? {
                return Ok(false);
            }
        }
    }

    /// Moves to `ms` from the start.
    pub fn seek(&mut self, ms: u64) -> Result<(), AudioError> {
        let ms = match self.duration_ms {
            Some(duration) => ms.min(duration),
            None => ms,
        };
        let time = Time::try_from_secs_f64(ms as f64 / 1000.0)
            .ok_or_else(|| AudioError::unsupported("seek time out of range"))?;
        self.pending.clear();
        self.skip_frames = 0;
        let target = SeekTo::Time {
            time,
            track_id: Some(self.track_id),
        };
        match self.format.seek(SeekMode::Accurate, target) {
            Ok(seeked) => {
                self.decoder.reset();
                self.ended = false;
                let ticks = seeked.required_ts.get() - seeked.actual_ts.get();
                if let (Some(base), Ok(ticks)) = (self.time_base, u64::try_from(ticks)) {
                    self.skip_frames =
                        ticks * u64::from(base.numer.get()) * u64::from(self.sample_rate)
                            / u64::from(base.denom.get());
                }
                Ok(())
            }
            // Containers refuse positions at or beyond the last packet.
            Err(_) if self.duration_ms.is_some_and(|d| ms >= d) => {
                self.ended = true;
                Ok(())
            }
            Err(error) => Err(AudioError::unsupported(error)),
        }
    }

    /// Decodes one packet into `pending`. Returns `false` at the end.
    fn decode_packet(&mut self) -> Result<bool, AudioError> {
        let mut bad = 0;
        while !self.ended {
            let packet = match self.format.next_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) => break,
                // A truncated file ends where its data ends.
                Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(error) => return Err(AudioError::unsupported(error)),
            };
            if packet.track_id != self.track_id {
                continue;
            }
            let buffer = match self.decoder.decode(&packet) {
                Ok(buffer) => buffer,
                Err(Error::DecodeError(reason)) => {
                    bad += 1;
                    if bad >= MAX_BAD_PACKETS {
                        return Err(AudioError::unsupported(reason));
                    }
                    continue;
                }
                Err(Error::ResetRequired) => {
                    self.decoder.reset();
                    continue;
                }
                Err(error) => return Err(AudioError::unsupported(error)),
            };
            let channels = buffer.num_planes();
            let rate = buffer.spec().rate();
            if channels == 0 || rate == 0 || buffer.frames() == 0 {
                continue;
            }
            self.channels = channels;
            self.sample_rate = rate;
            self.scratch.resize(buffer.samples_interleaved(), 0.0);
            buffer.copy_to_slice_interleaved(&mut self.scratch);

            let frames = self.scratch.len() / channels;
            let skip = usize::try_from(self.skip_frames)
                .unwrap_or(usize::MAX)
                .min(frames);
            self.skip_frames -= skip as u64;
            if skip == frames {
                continue;
            }
            append_stereo(
                &self.scratch[skip * channels..],
                channels,
                &mut self.pending,
            );
            return Ok(true);
        }
        self.ended = true;
        Ok(false)
    }
}

/// Maps any channel layout to stereo. Surround files fold the centre channel
/// into both sides.
fn append_stereo(input: &[f32], channels: usize, out: &mut Vec<f32>) {
    match channels {
        1 => out.extend(input.iter().flat_map(|&s| [s, s])),
        2 => out.extend_from_slice(input),
        _ => {
            const CENTRE: f32 = std::f32::consts::FRAC_1_SQRT_2;
            for frame in input.chunks_exact(channels) {
                let centre = frame[2] * CENTRE;
                out.push((frame[0] + centre) / (1.0 + CENTRE));
                out.push((frame[1] + centre) / (1.0 + CENTRE));
            }
        }
    }
}
