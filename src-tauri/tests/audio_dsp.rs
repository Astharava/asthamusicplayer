use asthamusicplayer_lib::audio::eq::{BANDS_HZ, EqSettings, Equalizer};
use asthamusicplayer_lib::audio::resample::Resampler;
use std::f32::consts::TAU;

const RATE: u32 = 48_000;

fn tone(hz: f32, rate: u32, frames: usize, amplitude: f32) -> Vec<f32> {
    (0..frames)
        .flat_map(|i| {
            let s = (TAU * hz * i as f32 / rate as f32).sin() * amplitude;
            [s, s]
        })
        .collect()
}

/// Level of the left channel in dB relative to `amplitude`, ignoring the start.
fn gain_db(samples: &[f32], amplitude: f32) -> f32 {
    let left: Vec<f32> = samples.iter().step_by(2).copied().collect();
    let tail = &left[left.len() / 2..];
    let rms = (tail.iter().map(|s| s * s).sum::<f32>() / tail.len() as f32).sqrt();
    20.0 * (rms / (amplitude / 2.0_f32.sqrt())).log10()
}

fn settings(band_hz: f32, db: f32) -> EqSettings {
    let mut s = EqSettings {
        enabled: true,
        ..EqSettings::default()
    };
    let band = BANDS_HZ.iter().position(|&f| f == band_hz).unwrap();
    s.gains_db[band] = db;
    s
}

fn run(settings: EqSettings, hz: f32, amplitude: f32) -> Vec<f32> {
    let mut eq = Equalizer::new(RATE);
    eq.set(settings);
    let mut samples = tone(hz, RATE, RATE as usize, amplitude);
    for block in samples.chunks_mut(960) {
        eq.process(block);
    }
    samples
}

#[test]
fn a_disabled_equaliser_leaves_samples_untouched() {
    let mut s = settings(1000.0, 12.0);
    s.enabled = false;
    s.preamp_db = -6.0;
    assert_eq!(run(s, 1000.0, 0.5), tone(1000.0, RATE, RATE as usize, 0.5));
}

#[test]
fn a_band_boosts_and_cuts_its_own_frequency() {
    for db in [12.0, -12.0] {
        let measured = gain_db(&run(settings(1000.0, db), 1000.0, 0.1), 0.1);
        assert!((measured - db).abs() < 1.0, "{db}: {measured}");
    }
}

#[test]
fn a_band_leaves_distant_frequencies_alone() {
    let measured = gain_db(&run(settings(62.0, 12.0), 4000.0, 0.1), 0.1);
    assert!(measured.abs() < 0.5, "{measured}");
}

#[test]
fn the_preamp_changes_the_overall_level() {
    let mut s = EqSettings {
        enabled: true,
        ..EqSettings::default()
    };
    s.preamp_db = -6.0;
    let measured = gain_db(&run(s, 440.0, 0.5), 0.5);
    assert!((measured + 6.0).abs() < 0.2, "{measured}");
}

#[test]
fn boosting_a_loud_signal_never_exceeds_full_scale() {
    let mut s = settings(1000.0, 12.0);
    s.preamp_db = 12.0;
    let out = run(s, 1000.0, 1.0);
    assert!(out.iter().all(|s| s.abs() <= 1.0));
}

#[test]
fn a_change_of_setting_is_ramped_rather_than_jumped() {
    let mut eq = Equalizer::new(RATE);
    eq.set(EqSettings {
        enabled: true,
        ..EqSettings::default()
    });
    let mut s = EqSettings {
        enabled: true,
        ..EqSettings::default()
    };
    let mut first = vec![0.25; 960];
    eq.process(&mut first);
    s.preamp_db = -12.0;
    eq.set(s);
    let mut second = vec![0.25; 960];
    eq.process(&mut second);
    // Neighbouring samples never differ by an audible step.
    assert!((second[0] - 0.25).abs() < 0.01);
    assert!(second.windows(3).all(|w| (w[2] - w[0]).abs() < 0.01));
}

#[test]
fn out_of_range_values_are_clamped() {
    let mut s = EqSettings {
        preamp_db: 99.0,
        ..EqSettings::default()
    };
    s.gains_db[0] = -99.0;
    s.gains_db[1] = f32::NAN;
    let s = s.clamped();
    assert_eq!(
        (s.preamp_db, s.gains_db[0], s.gains_db[1]),
        (12.0, -12.0, 0.0)
    );
}

#[test]
fn resampling_keeps_the_length_and_pitch() {
    for (from, to) in [(44_100, 48_000), (22_050, 48_000), (96_000, 48_000)] {
        let mut resampler = Resampler::new(from, to).unwrap();
        let input = tone(440.0, from, from as usize, 0.5);
        let mut out = Vec::new();
        for block in input.chunks(2 * 1152) {
            resampler.process(block, &mut out).unwrap();
        }
        resampler.finish(&mut out).unwrap();

        let frames = out.len() / 2;
        assert!(frames.abs_diff(to as usize) <= 2, "{from}->{to}: {frames}");
        let left: Vec<f32> = out.iter().step_by(2).copied().collect();
        let crossings = left
            .windows(2)
            .filter(|w| w[0] <= 0.0 && w[1] > 0.0)
            .count();
        assert!(
            (438..=442).contains(&crossings),
            "{from}->{to}: {crossings}"
        );
        assert!(gain_db(&out, 0.5).abs() < 0.2, "{from}->{to}");
    }
}
