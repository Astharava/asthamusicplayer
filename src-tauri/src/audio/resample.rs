//! Converts interleaved stereo from the file's rate to the device's rate.

use super::decoder::AudioError;
use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Resampler as _};

const CHUNK_FRAMES: usize = 1024;

pub struct Resampler {
    inner: Fft<f32>,
    from: u32,
    to: u32,
    input: Vec<f32>,
    output: Vec<f32>,
    /// Filter delay still to be trimmed from the front.
    delay: usize,
    frames_in: u64,
    frames_out: u64,
}

fn failed(error: impl std::fmt::Display) -> AudioError {
    AudioError::Unsupported(format!("resampling failed: {error}"))
}

impl Resampler {
    pub fn new(from: u32, to: u32) -> Result<Self, AudioError> {
        let inner = Fft::<f32>::new(
            from as usize,
            to as usize,
            CHUNK_FRAMES,
            2,
            FixedSync::Input,
        )
        .map_err(failed)?;
        let delay = inner.output_delay();
        let output = vec![0.0; inner.output_frames_max() * 2];
        Ok(Self {
            inner,
            from,
            to,
            input: Vec::new(),
            output,
            delay,
            frames_in: 0,
            frames_out: 0,
        })
    }

    pub fn process(&mut self, input: &[f32], out: &mut Vec<f32>) -> Result<(), AudioError> {
        self.frames_in += (input.len() / 2) as u64;
        self.input.extend_from_slice(input);
        self.drain(out, u64::MAX)
    }

    /// Flushes the tail at the end of a file.
    pub fn finish(&mut self, out: &mut Vec<f32>) -> Result<(), AudioError> {
        let expected = (self.frames_in * u64::from(self.to)).div_ceil(u64::from(self.from));
        while self.frames_out < expected {
            let needed = self.inner.input_frames_next() * 2;
            if self.input.len() < needed {
                self.input.resize(needed, 0.0);
            }
            self.drain(out, expected)?;
        }
        self.input.clear();
        Ok(())
    }

    fn drain(&mut self, out: &mut Vec<f32>, limit: u64) -> Result<(), AudioError> {
        let mut used = 0;
        loop {
            let frames = self.inner.input_frames_next();
            if self.input.len() - used < frames * 2 {
                break;
            }
            let capacity = self.output.len() / 2;
            let source = InterleavedSlice::new(&self.input[used..used + frames * 2], 2, frames)
                .map_err(failed)?;
            let mut target =
                InterleavedSlice::new_mut(&mut self.output, 2, capacity).map_err(failed)?;
            let (consumed, produced) = self
                .inner
                .process_into_buffer(&source, &mut target, None)
                .map_err(failed)?;
            used += consumed * 2;

            let skip = self.delay.min(produced);
            self.delay -= skip;
            let room = usize::try_from(limit.saturating_sub(self.frames_out)).unwrap_or(usize::MAX);
            let take = (produced - skip).min(room);
            out.extend_from_slice(&self.output[skip * 2..(skip + take) * 2]);
            self.frames_out += take as u64;
        }
        self.input.drain(..used);
        Ok(())
    }
}
