//! Ten-band peaking equaliser with preamp. Works on interleaved stereo.

use serde::{Deserialize, Serialize};

pub const BANDS_HZ: [f32; 10] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];
pub const LIMIT_DB: f32 = 12.0;

/// About one octave per band.
const Q: f64 = 1.41;
/// Coefficients are refreshed once per this many frames while gains move.
const CONTROL_FRAMES: usize = 64;
/// Largest change of a band gain between two refreshes.
const STEP_DB: f32 = 0.25;
/// Per-frame smoothing of the preamp (about 20 ms at 48 kHz).
const PREAMP_SMOOTHING: f32 = 0.001;
/// Samples above this are rounded off so that boosts cannot clip harshly.
const KNEE: f32 = 0.9;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EqSettings {
    pub enabled: bool,
    pub preamp_db: f32,
    pub gains_db: [f32; 10],
}

impl EqSettings {
    pub fn clamped(mut self) -> Self {
        let clamp = |v: f32| {
            if v.is_finite() {
                v.clamp(-LIMIT_DB, LIMIT_DB)
            } else {
                0.0
            }
        };
        self.preamp_db = clamp(self.preamp_db);
        self.gains_db = self.gains_db.map(clamp);
        self
    }
}

#[derive(Debug, Clone, Copy)]
struct Coefficients {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl Coefficients {
    const FLAT: Self = Self {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };

    /// Peaking filter from the Audio EQ Cookbook.
    fn peaking(rate: u32, hz: f32, db: f32) -> Self {
        let hz = f64::from(hz);
        // A band at or near Nyquist cannot be realised.
        if db == 0.0 || hz >= f64::from(rate) * 0.45 {
            return Self::FLAT;
        }
        let a = 10.0_f64.powf(f64::from(db) / 40.0);
        let w = std::f64::consts::TAU * hz / f64::from(rate);
        let alpha = w.sin() / (2.0 * Q);
        let a0 = 1.0 + alpha / a;
        Self {
            b0: (1.0 + alpha * a) / a0,
            b1: -2.0 * w.cos() / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: -2.0 * w.cos() / a0,
            a2: (1.0 - alpha / a) / a0,
        }
    }
}

pub struct Equalizer {
    rate: u32,
    target: EqSettings,
    gains_db: [f32; 10],
    preamp: f32,
    coefficients: [Coefficients; 10],
    state: [[[f64; 2]; 2]; 10],
}

impl Equalizer {
    pub fn new(rate: u32) -> Self {
        Self {
            rate,
            target: EqSettings::default(),
            gains_db: [0.0; 10],
            preamp: 1.0,
            coefficients: [Coefficients::FLAT; 10],
            state: [[[0.0; 2]; 2]; 10],
        }
    }

    pub fn set(&mut self, settings: EqSettings) {
        self.target = settings.clamped();
    }

    /// Forgets filter history, for use at a discontinuity such as a seek.
    pub fn reset(&mut self) {
        self.state = [[[0.0; 2]; 2]; 10];
    }

    fn target_preamp(&self) -> f32 {
        if self.target.enabled {
            10.0_f32.powf(self.target.preamp_db / 20.0)
        } else {
            1.0
        }
    }

    fn target_gain(&self, band: usize) -> f32 {
        if self.target.enabled {
            self.target.gains_db[band]
        } else {
            0.0
        }
    }

    fn is_bypassed(&self) -> bool {
        !self.target.enabled && self.preamp == 1.0 && self.gains_db == [0.0; 10]
    }

    fn step_gains(&mut self) {
        for band in 0..BANDS_HZ.len() {
            let delta = self.target_gain(band) - self.gains_db[band];
            if delta == 0.0 {
                continue;
            }
            self.gains_db[band] += delta.clamp(-STEP_DB, STEP_DB);
            self.coefficients[band] =
                Coefficients::peaking(self.rate, BANDS_HZ[band], self.gains_db[band]);
        }
    }

    /// Processes interleaved stereo in place.
    pub fn process(&mut self, samples: &mut [f32]) {
        if self.is_bypassed() {
            return;
        }
        let preamp_target = self.target_preamp();
        for block in samples.chunks_mut(CONTROL_FRAMES * 2) {
            self.step_gains();
            for frame in block.chunks_exact_mut(2) {
                self.preamp += (preamp_target - self.preamp) * PREAMP_SMOOTHING;
                if (preamp_target - self.preamp).abs() < 1e-5 {
                    self.preamp = preamp_target;
                }
                for (channel, sample) in frame.iter_mut().enumerate() {
                    let mut x = f64::from(*sample * self.preamp);
                    for (c, state) in self.coefficients.iter().zip(&mut self.state) {
                        let z = &mut state[channel];
                        let y = c.b0 * x + z[0];
                        z[0] = c.b1 * x - c.a1 * y + z[1];
                        z[1] = c.b2 * x - c.a2 * y;
                        x = y;
                    }
                    *sample = soft_limit(x as f32);
                }
            }
        }
    }
}

fn soft_limit(x: f32) -> f32 {
    let level = x.abs();
    if level <= KNEE {
        return x;
    }
    let headroom = 1.0 - KNEE;
    x.signum() * (KNEE + headroom * ((level - KNEE) / headroom).tanh())
}
