//! The sound card, through CPAL.

use super::decoder::AudioError;
use super::engine::Renderer;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{ErrorKind, SampleFormat};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Makes the renderer for a device running at the given rate.
pub type MakeRenderer<'a> = dyn FnMut(u32) -> Result<Renderer, AudioError> + 'a;

pub trait OutputBackend {
    /// Opens the default device and starts feeding it from the renderer.
    fn open(&mut self, make: &mut MakeRenderer<'_>) -> Result<(), AudioError>;

    /// The device opened last has stopped working.
    fn lost(&self) -> bool;
}

#[derive(Default)]
pub struct CpalOutput {
    stream: Option<cpal::Stream>,
    lost: Arc<AtomicBool>,
}

fn no_device(error: impl std::fmt::Display) -> AudioError {
    AudioError::NoDevice(error.to_string())
}

impl OutputBackend for CpalOutput {
    fn open(&mut self, make: &mut MakeRenderer<'_>) -> Result<(), AudioError> {
        // Release the old device before asking for a new one.
        self.stream = None;
        self.lost = Arc::new(AtomicBool::new(false));

        let device = cpal::default_host()
            .default_output_device()
            .ok_or_else(|| no_device("no default output device"))?;
        let supported = device.default_output_config().map_err(no_device)?;
        let format = supported.sample_format();
        let config = supported.config();
        let renderer = make(config.sample_rate)?;

        macro_rules! stream {
            ($sample:ty) => {{
                let mut renderer = renderer;
                let channels = usize::from(config.channels);
                let lost = self.lost.clone();
                device.build_output_stream(
                    config,
                    move |data: &mut [$sample], _: &cpal::OutputCallbackInfo| {
                        renderer.render(data, channels)
                    },
                    move |error: cpal::Error| match error.kind() {
                        ErrorKind::DeviceNotAvailable | ErrorKind::StreamInvalidated => {
                            lost.store(true, Ordering::Relaxed);
                        }
                        _ => tracing::warn!(%error, "audio stream"),
                    },
                    None,
                )
            }};
        }
        let stream = match format {
            SampleFormat::F32 => stream!(f32),
            SampleFormat::F64 => stream!(f64),
            SampleFormat::I16 => stream!(i16),
            SampleFormat::I24 => stream!(cpal::I24),
            SampleFormat::I32 => stream!(i32),
            SampleFormat::U16 => stream!(u16),
            SampleFormat::U8 => stream!(u8),
            other => return Err(no_device(format!("unsupported sample format {other}"))),
        }
        .map_err(no_device)?;
        stream.play().map_err(no_device)?;
        self.stream = Some(stream);
        Ok(())
    }

    fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }
}
