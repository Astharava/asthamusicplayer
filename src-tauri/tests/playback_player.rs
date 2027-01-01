use asthamusicplayer_lib::audio::decoder::AudioError;
use asthamusicplayer_lib::audio::engine::Renderer;
use asthamusicplayer_lib::audio::output::{MakeRenderer, OutputBackend};
use asthamusicplayer_lib::playback::player::{Command, Player, Session, Status};
use asthamusicplayer_lib::playback::queue::{QueueItem, RepeatMode};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// A sound card the test advances by hand.
#[derive(Clone, Default)]
struct FakeCard {
    renderer: Arc<Mutex<Option<Renderer>>>,
    lost: Arc<AtomicBool>,
    absent: Arc<AtomicBool>,
}

impl OutputBackend for FakeCard {
    fn open(&mut self, make: &mut MakeRenderer<'_>) -> Result<(), AudioError> {
        if self.absent.load(Ordering::Relaxed) {
            return Err(AudioError::NoDevice("unplugged".into()));
        }
        *self.renderer.lock().unwrap() = Some(make(48_000)?);
        self.lost.store(false, Ordering::Relaxed);
        Ok(())
    }

    fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }
}

struct Rig {
    player: Player<FakeCard>,
    card: FakeCard,
}

impl Rig {
    fn new() -> Self {
        let card = FakeCard::default();
        Self {
            player: Player::new(card.clone()),
            card,
        }
    }

    fn run(&mut self, ms: usize) {
        for _ in 0..ms / 10 {
            self.player.tick();
            if let Some(renderer) = self.card.renderer.lock().unwrap().as_mut() {
                renderer.render(&mut [0.0_f32; 960], 2);
            }
        }
        self.player.tick();
    }

    fn send(&mut self, command: Command) {
        self.player.handle(command);
    }

    fn play(&mut self, names: &[&str]) {
        self.send(Command::PlayItems {
            items: items(names),
            start: 0,
        });
    }

    fn title(&self) -> String {
        self.player
            .snapshot()
            .current
            .map_or_else(|| "-".into(), |e| e.item.title)
    }

    fn status(&self) -> Status {
        self.player.snapshot().status
    }

    fn position(&self) -> u64 {
        self.player.snapshot().position_ms
    }
}

fn fixture(name: &str) -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
        .to_str()
        .unwrap()
        .to_string()
}

fn items(names: &[&str]) -> Vec<QueueItem> {
    names
        .iter()
        .map(|n| QueueItem {
            path: fixture(n),
            title: (*n).to_string(),
            ..QueueItem::default()
        })
        .collect()
}

#[test]
fn starts_stopped_with_nothing_queued() {
    let mut rig = Rig::new();
    rig.send(Command::Toggle);
    assert_eq!((rig.status(), rig.title().as_str()), (Status::Stopped, "-"));
    assert!(rig.card.renderer.lock().unwrap().is_none(), "device unused");
}

#[test]
fn plays_through_the_queue_and_stops_at_the_end() {
    let mut rig = Rig::new();
    rig.play(&["tone.wav", "tone.flac"]);
    assert_eq!(
        (rig.status(), rig.title().as_str()),
        (Status::Playing, "tone.wav")
    );
    rig.run(1200);
    assert_eq!(rig.title(), "tone.flac");
    rig.run(1500);
    assert_eq!(rig.status(), Status::Stopped);
    // Play afterwards starts the last track again.
    rig.send(Command::Play);
    assert_eq!(
        (rig.status(), rig.title().as_str()),
        (Status::Playing, "tone.flac")
    );
}

#[test]
fn toggle_pauses_and_resumes() {
    let mut rig = Rig::new();
    rig.play(&["tone.wav"]);
    rig.run(200);
    rig.send(Command::Toggle);
    rig.run(20);
    let held = rig.position();
    rig.run(200);
    assert_eq!((rig.status(), rig.position()), (Status::Paused, held));
    rig.send(Command::Toggle);
    assert_eq!(rig.status(), Status::Playing);
}

#[test]
fn previous_goes_back_early_in_a_track_and_restarts_later_on() {
    let mut rig = Rig::new();
    rig.play(&["tone.flac", "long.wav"]);
    rig.send(Command::Next);
    rig.run(100);
    rig.send(Command::Previous);
    assert_eq!(rig.title(), "tone.flac");

    rig.send(Command::Next);
    rig.send(Command::Seek(3500));
    rig.run(100);
    rig.send(Command::Previous);
    assert_eq!(rig.title(), "long.wav");
    assert!(rig.position() < 200, "{}", rig.position());
}

#[test]
fn a_missing_file_is_reported_and_skipped() {
    let mut rig = Rig::new();
    rig.play(&["gone.mp3", "tone.wav"]);
    assert_eq!(
        (rig.status(), rig.title().as_str()),
        (Status::Playing, "tone.wav")
    );
    let error = rig.player.snapshot().error.unwrap();
    assert!(error.message.contains("gone.mp3"), "{}", error.message);
}

#[test]
fn a_queue_of_only_missing_files_stops_instead_of_looping() {
    let mut rig = Rig::new();
    rig.send(Command::SetRepeat(RepeatMode::All));
    rig.play(&["gone.mp3", "also-gone.mp3"]);
    assert_eq!(rig.status(), Status::Stopped);
    assert!(rig.player.snapshot().error.is_some());
}

#[test]
fn a_machine_with_no_sound_device_gets_an_explanation() {
    let mut rig = Rig::new();
    rig.card.absent.store(true, Ordering::Relaxed);
    rig.play(&["tone.wav"]);
    assert_eq!(rig.status(), Status::Stopped);
    let message = rig.player.snapshot().error.unwrap().message;
    assert!(message.contains("audio output device"), "{message}");
    rig.card.absent.store(false, Ordering::Relaxed);
    rig.send(Command::Play);
    assert_eq!(rig.status(), Status::Playing);
}

#[test]
fn playback_moves_to_a_new_device_when_one_is_lost() {
    let mut rig = Rig::new();
    rig.play(&["tone.wav"]);
    rig.run(300);
    rig.card.lost.store(true, Ordering::Relaxed);
    rig.run(100);
    assert_eq!(rig.status(), Status::Playing);
    assert!((350..=450).contains(&rig.position()), "{}", rig.position());
}

#[test]
fn losing_the_only_device_pauses() {
    let mut rig = Rig::new();
    rig.play(&["tone.wav"]);
    rig.run(300);
    rig.card.absent.store(true, Ordering::Relaxed);
    rig.card.lost.store(true, Ordering::Relaxed);
    rig.player.tick();
    assert_eq!(rig.status(), Status::Paused);
    assert!(rig.player.snapshot().error.is_some());
}

#[test]
fn removing_the_playing_track_moves_to_the_next() {
    let mut rig = Rig::new();
    rig.play(&["tone.wav", "tone.flac"]);
    let id = rig.player.snapshot().current.unwrap().id;
    rig.send(Command::RemoveEntry(id));
    assert_eq!(
        (rig.status(), rig.title().as_str()),
        (Status::Playing, "tone.flac")
    );
    rig.send(Command::ClearQueue);
    assert_eq!((rig.status(), rig.title().as_str()), (Status::Stopped, "-"));
}

#[test]
fn a_saved_session_comes_back_paused_and_resumes_in_place() {
    let mut first = Rig::new();
    first.send(Command::SetVolume(0.4));
    first.send(Command::SetShuffle(true));
    first.send(Command::SetRepeat(RepeatMode::All));
    first.play(&["tone.wav", "tone.flac"]);
    first.run(400);
    let saved = first.player.session();
    let json = serde_json::to_string(&saved).unwrap();

    let mut second = Rig::new();
    second
        .player
        .restore(serde_json::from_str::<Session>(&json).unwrap());
    let snapshot = second.player.snapshot();
    assert_eq!(snapshot.status, Status::Stopped);
    assert!((350..=450).contains(&snapshot.position_ms));
    assert_eq!(
        (snapshot.volume, snapshot.shuffle, snapshot.repeat),
        (0.4, true, RepeatMode::All)
    );
    second.send(Command::Play);
    assert_eq!(second.title(), "tone.wav");
    assert!(
        (350..=450).contains(&second.position()),
        "{}",
        second.position()
    );
}

#[test]
fn reports_each_track_that_starts() {
    let mut rig = Rig::new();
    rig.play(&["tone.wav", "tone.flac"]);
    rig.run(1200);
    let started: Vec<String> = rig
        .player
        .take_started()
        .into_iter()
        .map(|i| i.title)
        .collect();
    assert_eq!(started, ["tone.wav", "tone.flac"]);
}
