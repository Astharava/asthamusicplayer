use asthamusicplayer_lib::audio::decoder::AudioFile;
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Reads to the end and returns stereo frames.
fn read_all(file: &mut AudioFile) -> Vec<f32> {
    let mut samples = Vec::new();
    while file.read(&mut samples).unwrap() {}
    samples
}

#[test]
fn every_advertised_format_decodes_to_an_audible_tone() {
    for name in [
        "tone.wav",
        "tone.flac",
        "tone.mp3",
        "tone.ogg",
        "tone.aac",
        "tone.m4a",
    ] {
        let mut file = AudioFile::open(&fixture(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(file.sample_rate(), 44_100, "{name}");
        let samples = read_all(&mut file);
        let frames = samples.len() / 2;
        // Lossy encoders may add up to a couple of blocks of padding.
        assert!((43_000..=48_000).contains(&frames), "{name}: {frames}");
        let peak = samples.iter().fold(0.0_f32, |p, s| p.max(s.abs()));
        assert!((0.08..0.2).contains(&peak), "{name}: peak {peak}");
    }
}

#[test]
fn mono_is_delivered_as_stereo_at_the_file_rate() {
    let mut file = AudioFile::open(&fixture("mono-22k.wav")).unwrap();
    assert_eq!((file.sample_rate(), file.channels()), (22_050, 1));
    let samples = read_all(&mut file);
    assert_eq!(samples.len(), 22_050 * 2);
    assert!(samples.chunks(2).all(|f| f[0] == f[1]));
}

#[test]
fn reports_the_duration() {
    for name in ["tone.wav", "tone.flac", "tone.m4a"] {
        let file = AudioFile::open(&fixture(name)).unwrap();
        let ms = file.duration_ms().unwrap_or_else(|| panic!("{name}"));
        assert!((950..=1100).contains(&ms), "{name}: {ms}");
    }
}

#[test]
fn seeking_skips_to_the_requested_time() {
    for name in ["tone.wav", "tone.flac", "tone.mp3", "tone.ogg", "tone.m4a"] {
        let mut file = AudioFile::open(&fixture(name)).unwrap();
        file.seek(500).unwrap();
        let frames = read_all(&mut file).len() / 2;
        assert!((20_000..=26_000).contains(&frames), "{name}: {frames}");
    }
}

#[test]
fn seeking_past_the_end_leaves_nothing_to_read() {
    let mut file = AudioFile::open(&fixture("tone.wav")).unwrap();
    file.seek(60_000).unwrap();
    assert!(read_all(&mut file).len() / 2 < 100);
}

#[test]
fn opens_a_file_with_a_japanese_name() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("音楽　ﾃｽﾄ・残酷な天使.flac");
    std::fs::copy(fixture("tone.flac"), &path).unwrap();
    assert!(AudioFile::open(&path).is_ok());
}

#[test]
fn missing_and_unreadable_files_are_errors() {
    let dir = tempfile::tempdir().unwrap();
    assert!(AudioFile::open(&dir.path().join("nope.mp3")).is_err());
    let junk = dir.path().join("junk.mp3");
    std::fs::write(&junk, b"this is not audio at all").unwrap();
    assert!(AudioFile::open(&junk).is_err());
}
