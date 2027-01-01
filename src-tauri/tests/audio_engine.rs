//! Drives the engine exactly as a sound card would, without one.

use asthamusicplayer_lib::audio::engine::{Engine, Renderer};
use asthamusicplayer_lib::audio::eq::EqSettings;
use std::path::PathBuf;

const RATE: u32 = 48_000;
/// One callback: 10 ms.
const BLOCK: usize = 480;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

struct Rig {
    engine: Engine,
    renderer: Renderer,
}

impl Rig {
    fn new() -> Self {
        let mut engine = Engine::new();
        let renderer = engine.connect(RATE).unwrap();
        Self { engine, renderer }
    }

    fn playing(name: &str) -> Self {
        let mut rig = Self::new();
        rig.engine.load(&fixture(name)).unwrap();
        rig.engine.play();
        rig
    }

    /// Returns the stereo output of `ms` milliseconds of playback.
    fn run(&mut self, ms: usize) -> Vec<f32> {
        let mut all = Vec::new();
        for _ in 0..ms / 10 {
            self.engine.pump().unwrap();
            let mut block = vec![9.0_f32; BLOCK * 2];
            self.renderer.render(&mut block, 2);
            all.extend(block);
        }
        all
    }
}

fn peak(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0, |p, s| p.max(s.abs()))
}

fn audible_ms(samples: &[f32]) -> usize {
    samples.chunks(BLOCK * 2).filter(|b| peak(b) > 0.01).count() * 10
}

fn near(actual: u64, expected: u64) {
    assert!(
        actual.abs_diff(expected) <= 30,
        "{actual} is not near {expected}"
    );
}

#[test]
fn a_loaded_track_is_silent_until_play() {
    let mut rig = Rig::new();
    rig.engine.load(&fixture("tone.wav")).unwrap();
    assert_eq!(peak(&rig.run(200)), 0.0);
    assert_eq!(rig.engine.position_ms(), 0);
    assert!(!rig.engine.is_playing());
}

#[test]
fn playing_produces_sound_and_advances_the_position() {
    let mut rig = Rig::playing("tone.wav");
    let out = rig.run(500);
    assert!((0.08..0.2).contains(&peak(&out)));
    near(rig.engine.position_ms(), 500);
    near(rig.engine.duration_ms().unwrap(), 1000);
    assert!(!rig.engine.finished());
}

#[test]
fn a_track_plays_in_full_and_then_finishes() {
    for name in ["tone.wav", "tone.mp3", "tone.ogg", "mono-22k.wav"] {
        let mut rig = Rig::playing(name);
        let out = rig.run(1300);
        let ms = audible_ms(&out);
        assert!((980..=1090).contains(&ms), "{name}: {ms}");
        assert!(rig.engine.finished(), "{name}");
        assert_eq!(rig.engine.underruns(), 0, "{name}");
    }
}

#[test]
fn pause_holds_the_position_and_resume_continues() {
    let mut rig = Rig::playing("tone.wav");
    rig.run(300);
    rig.engine.pause();
    rig.run(20);
    let held = rig.engine.position_ms();
    assert_eq!(peak(&rig.run(300)), 0.0);
    assert_eq!(rig.engine.position_ms(), held);
    rig.engine.play();
    assert!(peak(&rig.run(100)) > 0.08);
    near(rig.engine.position_ms(), held + 100);
}

#[test]
fn seeking_moves_the_position_and_drops_buffered_audio() {
    let mut rig = Rig::playing("tone.wav");
    rig.run(100);
    rig.engine.seek(800).unwrap();
    assert_eq!(rig.engine.position_ms(), 800);
    let out = rig.run(500);
    let ms = audible_ms(&out);
    assert!((180..=230).contains(&ms), "{ms}");
    assert!(rig.engine.finished());
}

#[test]
fn seeking_back_after_the_end_plays_again() {
    let mut rig = Rig::playing("tone.wav");
    rig.run(1300);
    rig.engine.seek(0).unwrap();
    assert!(!rig.engine.finished());
    assert!(audible_ms(&rig.run(300)) >= 280);
}

#[test]
fn volume_and_mute_change_the_level_but_not_the_timing() {
    let mut rig = Rig::playing("tone.wav");
    rig.run(50);
    let full = peak(&rig.run(100));
    rig.engine.set_volume(0.5);
    rig.run(50);
    // The slider is squared so that it feels even to the ear.
    assert!((peak(&rig.run(100)) - full * 0.25).abs() < 0.005);
    rig.engine.set_muted(true);
    rig.run(50);
    assert_eq!(peak(&rig.run(100)), 0.0);
    near(rig.engine.position_ms(), 450);
    rig.engine.set_muted(false);
    assert!(peak(&rig.run(100)) > 0.0);
}

#[test]
fn the_equaliser_changes_the_output() {
    let mut rig = Rig::playing("tone.wav");
    rig.run(50);
    let flat = peak(&rig.run(100));
    rig.engine.set_eq(EqSettings {
        enabled: true,
        preamp_db: -12.0,
        ..EqSettings::default()
    });
    rig.run(400);
    let cut = peak(&rig.run(100));
    assert!(cut < flat * 0.3, "{flat} {cut}");
}

#[test]
fn stop_unloads_and_silences() {
    let mut rig = Rig::playing("tone.wav");
    rig.run(100);
    rig.engine.stop();
    rig.run(20);
    assert_eq!(peak(&rig.run(100)), 0.0);
    assert_eq!(
        (rig.engine.position_ms(), rig.engine.is_loaded()),
        (0, false)
    );
    assert!(!rig.engine.finished());
}

#[test]
fn a_new_output_device_resumes_at_the_same_place() {
    let mut rig = Rig::playing("tone.wav");
    rig.run(400);
    rig.renderer = rig.engine.connect(44_100).unwrap();
    near(rig.engine.position_ms(), 400);
    assert!(peak(&rig.run(100)) > 0.08);
}

#[test]
fn a_file_that_cannot_be_opened_leaves_nothing_loaded() {
    let mut rig = Rig::playing("tone.wav");
    assert!(rig.engine.load(&fixture("missing.mp3")).is_err());
    assert!(!rig.engine.is_loaded());
    rig.run(20);
    assert_eq!(peak(&rig.run(100)), 0.0);
}

#[test]
fn renders_to_mono_and_surround_devices() {
    for channels in [1_usize, 6] {
        let mut rig = Rig::playing("tone.wav");
        rig.engine.pump().unwrap();
        let mut block = vec![9.0_f32; BLOCK * channels];
        rig.renderer.render(&mut block, channels);
        assert!(peak(&block) > 0.08, "{channels}");
        if channels == 6 {
            assert!(block.chunks(6).all(|f| f[2..] == [0.0; 4]));
        }
    }
}

#[test]
fn audio_buffered_while_paused_is_not_lost_when_the_device_changes() {
    let mut rig = Rig::new();
    rig.engine.load(&fixture("tone.wav")).unwrap();
    rig.run(100); // paused: the buffer fills but nothing is heard
    rig.renderer = rig.engine.connect(RATE).unwrap();
    rig.engine.play();
    let ms = audible_ms(&rig.run(1300));
    assert!((980..=1090).contains(&ms), "{ms}");
}
