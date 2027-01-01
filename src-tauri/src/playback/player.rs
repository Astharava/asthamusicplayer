//! Joins the queue to the audio engine. [`Player`] is synchronous and owns
//! everything; [`super::service`] runs it on its own thread.

use super::queue::{Queue, QueueEntry, QueueItem, RepeatMode};
use crate::audio::decoder::AudioError;
use crate::audio::engine::Engine;
use crate::audio::eq::EqSettings;
use crate::audio::output::OutputBackend;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// "Previous" restarts the track instead once this far into it.
const RESTART_AFTER_MS: u64 = 3000;

#[derive(Debug)]
pub enum Command {
    /// Replaces the queue and plays from `start`.
    PlayItems {
        items: Vec<QueueItem>,
        start: usize,
    },
    Append(Vec<QueueItem>),
    PlayNext(Vec<QueueItem>),
    PlayEntry(u64),
    RemoveEntry(u64),
    MoveEntry {
        from: usize,
        to: usize,
    },
    ClearQueue,
    Toggle,
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    Seek(u64),
    SetVolume(f32),
    SetMuted(bool),
    SetShuffle(bool),
    SetRepeat(RepeatMode),
    SetEq(EqSettings),
    /// Changes nothing; used to read the state.
    Refresh,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerError {
    /// Increases with each new problem, so a message is shown once.
    pub id: u64,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub status: Status,
    pub current: Option<QueueEntry>,
    pub position_ms: u64,
    pub duration_ms: Option<u64>,
    pub volume: f32,
    pub muted: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub queue_version: u64,
    pub error: Option<PlayerError>,
}

/// What survives closing the application.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Session {
    pub items: Vec<QueueItem>,
    pub current: Option<usize>,
    pub position_ms: u64,
    pub volume: Option<f32>,
    pub muted: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub eq: EqSettings,
}

pub struct Player<O: OutputBackend> {
    engine: Engine,
    output: O,
    connected: bool,
    queue: Queue,
    /// Entry and position to continue from, restored from a previous run.
    resume: Option<(u64, u64)>,
    eq: EqSettings,
    error: Option<PlayerError>,
    errors: u64,
    started: Vec<QueueItem>,
}

impl<O: OutputBackend> Player<O> {
    pub fn new(output: O) -> Self {
        Self {
            engine: Engine::new(),
            output,
            connected: false,
            queue: Queue::default(),
            resume: None,
            eq: EqSettings::default(),
            error: None,
            errors: 0,
            started: Vec::new(),
        }
    }

    pub fn queue(&self) -> &[QueueEntry] {
        self.queue.entries()
    }

    pub fn is_playing(&self) -> bool {
        self.engine.is_playing()
    }

    pub fn eq(&self) -> EqSettings {
        self.eq
    }

    /// Tracks that began playing since the last call, for the history.
    pub fn take_started(&mut self) -> Vec<QueueItem> {
        std::mem::take(&mut self.started)
    }

    pub fn handle(&mut self, command: Command) {
        match command {
            Command::PlayItems { items, start } => {
                self.engine.stop();
                self.resume = None;
                self.queue.replace(items, start);
                self.start_current();
            }
            Command::Append(items) => self.queue.append(items),
            Command::PlayNext(items) => self.queue.play_next(items),
            Command::PlayEntry(id) => {
                if self.queue.jump(id) {
                    self.resume = None;
                    self.start_current();
                }
            }
            Command::RemoveEntry(id) => self.remove(id),
            Command::MoveEntry { from, to } => self.queue.move_entry(from, to),
            Command::ClearQueue => {
                self.engine.stop();
                self.resume = None;
                self.queue.clear();
            }
            Command::Toggle if self.engine.is_playing() => self.engine.pause(),
            Command::Toggle | Command::Play => self.play(),
            Command::Pause => self.engine.pause(),
            Command::Stop => {
                self.engine.stop();
                self.resume = None;
            }
            Command::Next => {
                if self.queue.advance(false) {
                    self.resume = None;
                    self.start_current();
                }
            }
            Command::Previous => self.previous(),
            Command::Seek(ms) => {
                if let Err(error) = self.engine.seek(ms) {
                    self.report("Could not seek in this file.", &error);
                }
            }
            Command::SetVolume(volume) => self.engine.set_volume(volume),
            Command::SetMuted(muted) => self.engine.set_muted(muted),
            Command::SetShuffle(shuffle) => self.queue.set_shuffle(shuffle),
            Command::SetRepeat(repeat) => self.queue.set_repeat(repeat),
            Command::SetEq(settings) => {
                self.eq = settings.clamped();
                self.engine.set_eq(self.eq);
            }
            Command::Refresh => {}
        }
    }

    /// Keeps audio flowing. Call every few milliseconds.
    pub fn tick(&mut self) {
        if self.connected && self.output.lost() {
            self.connected = false;
            if !self.connect() {
                self.engine.pause();
            }
        }
        if let Err(error) = self.engine.pump() {
            let title = self.current_title();
            self.report(&format!("“{title}” is damaged part way through."), &error);
        }
        if self.engine.is_playing() && self.engine.finished() {
            if self.queue.advance(true) {
                self.start_current();
            } else {
                self.engine.stop();
            }
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        let current = self.queue.current().cloned();
        let status = if !self.engine.is_loaded() {
            Status::Stopped
        } else if self.engine.is_playing() {
            Status::Playing
        } else {
            Status::Paused
        };
        let resume_ms = match (self.resume, &current) {
            (Some((id, ms)), Some(entry)) if id == entry.id && !self.engine.is_loaded() => Some(ms),
            _ => None,
        };
        Snapshot {
            status,
            position_ms: resume_ms.unwrap_or_else(|| self.engine.position_ms()),
            duration_ms: self
                .engine
                .duration_ms()
                .or_else(|| current.as_ref().and_then(|e| e.item.duration_ms)),
            current,
            volume: self.engine.volume(),
            muted: self.engine.muted(),
            shuffle: self.queue.shuffle(),
            repeat: self.queue.repeat(),
            queue_version: self.queue.version(),
            error: self.error.clone(),
        }
    }

    pub fn session(&self) -> Session {
        let snapshot = self.snapshot();
        Session {
            items: self
                .queue
                .entries()
                .iter()
                .map(|e| e.item.clone())
                .collect(),
            current: self.queue.current_index(),
            position_ms: snapshot.position_ms,
            volume: Some(snapshot.volume),
            muted: snapshot.muted,
            shuffle: snapshot.shuffle,
            repeat: snapshot.repeat,
            eq: self.eq,
        }
    }

    /// Reloads a saved session without making a sound.
    pub fn restore(&mut self, session: Session) {
        self.engine.stop();
        if let Some(volume) = session.volume {
            self.engine.set_volume(volume);
        }
        self.engine.set_muted(session.muted);
        self.handle(Command::SetEq(session.eq));
        self.queue.set_repeat(session.repeat);
        self.queue.set_shuffle(false);
        self.queue
            .replace(session.items, session.current.unwrap_or(0));
        self.queue.set_shuffle(session.shuffle);
        self.resume = self
            .queue
            .current()
            .map(|entry| (entry.id, session.position_ms));
    }

    fn play(&mut self) {
        if self.engine.is_loaded() {
            if self.connect() {
                self.engine.play();
            }
        } else {
            if self.queue.current().is_none() {
                self.queue.advance(false);
            }
            self.start_current();
        }
    }

    fn previous(&mut self) {
        if self.engine.is_loaded() && self.engine.position_ms() > RESTART_AFTER_MS {
            self.handle(Command::Seek(0));
        } else if self.queue.back() {
            self.resume = None;
            self.start_current();
        }
    }

    fn remove(&mut self, id: u64) {
        let was_loaded = self.engine.is_loaded();
        let was_playing = self.engine.is_playing();
        if !self.queue.remove(id) {
            return;
        }
        self.engine.stop();
        self.resume = None;
        if was_loaded && was_playing {
            self.start_current();
        }
    }

    fn connect(&mut self) -> bool {
        if self.connected && !self.output.lost() {
            return true;
        }
        let engine = &mut self.engine;
        match self.output.open(&mut |rate| engine.connect(rate)) {
            Ok(()) => {
                self.connected = true;
                true
            }
            Err(error) => {
                self.connected = false;
                self.report("No audio output device is available.", &error);
                false
            }
        }
    }

    /// Loads and plays the current entry, moving past any that cannot be opened.
    fn start_current(&mut self) {
        // Each entry is tried at most once, so a queue of bad files ends.
        for _ in 0..self.queue.len() {
            let Some(entry) = self.queue.current().cloned() else {
                break;
            };
            if !self.connect() {
                break;
            }
            match self.engine.load(Path::new(&entry.item.path)) {
                Ok(()) => {
                    if let Some((id, ms)) = self.resume.take()
                        && id == entry.id
                        && let Err(error) = self.engine.seek(ms)
                    {
                        self.report("Could not return to the saved position.", &error);
                    }
                    self.engine.play();
                    self.started.push(entry.item);
                    return;
                }
                Err(error) => {
                    let name = file_name(&entry.item.path);
                    self.report(&format!("Skipped “{name}”. {error}"), &error);
                    if !self.queue.advance(false) {
                        break;
                    }
                }
            }
        }
        self.engine.stop();
    }

    fn current_title(&self) -> String {
        self.queue
            .current()
            .map_or_else(String::new, |e| e.item.title.clone())
    }

    fn report(&mut self, message: &str, error: &AudioError) {
        tracing::warn!(detail = error.detail(), "{message}");
        self.errors += 1;
        self.error = Some(PlayerError {
            id: self.errors,
            message: message.to_string(),
        });
    }
}

fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned())
}
