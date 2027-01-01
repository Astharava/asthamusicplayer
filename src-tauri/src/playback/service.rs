//! Runs the [`Player`] on its own thread, so that audio keeps flowing whatever
//! the interface is doing.

use super::player::{Command, Player, Session, Snapshot};
use super::queue::{QueueEntry, QueueItem};
use crate::audio::eq::EqSettings;
use crate::audio::output::OutputBackend;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::time::Duration;

const BUSY_TICK: Duration = Duration::from_millis(10);
const IDLE_TICK: Duration = Duration::from_millis(200);

enum Request {
    Command(Command, SyncSender<Snapshot>),
    Queue(SyncSender<Vec<QueueEntry>>),
    Session(SyncSender<Session>),
    Restore(Box<Session>, SyncSender<Snapshot>),
    Eq(SyncSender<EqSettings>),
}

#[derive(Clone)]
pub struct PlayerHandle {
    requests: Sender<Request>,
}

impl PlayerHandle {
    /// `on_started` runs on the player thread each time a track begins.
    pub fn spawn<O, F>(output: F, on_started: impl Fn(QueueItem) + Send + 'static) -> Self
    where
        O: OutputBackend,
        F: FnOnce() -> O + Send + 'static,
    {
        let (requests, inbox) = channel();
        std::thread::Builder::new()
            .name("player".into())
            // The device is created here because some hosts tie it to a thread.
            .spawn(move || run(Player::new(output()), &inbox, on_started))
            .expect("failed to start the player thread");
        Self { requests }
    }

    pub fn send(&self, command: Command) -> Option<Snapshot> {
        self.ask(|reply| Request::Command(command, reply))
    }

    pub fn queue(&self) -> Option<Vec<QueueEntry>> {
        self.ask(Request::Queue)
    }

    pub fn session(&self) -> Option<Session> {
        self.ask(Request::Session)
    }

    pub fn restore(&self, session: Session) -> Option<Snapshot> {
        self.ask(|reply| Request::Restore(Box::new(session), reply))
    }

    pub fn eq(&self) -> Option<EqSettings> {
        self.ask(Request::Eq)
    }

    /// `None` only if the player thread has died.
    fn ask<T>(&self, request: impl FnOnce(SyncSender<T>) -> Request) -> Option<T> {
        let (reply, answer) = sync_channel(1);
        self.requests.send(request(reply)).ok()?;
        answer.recv().ok()
    }
}

fn run<O: OutputBackend>(
    mut player: Player<O>,
    inbox: &Receiver<Request>,
    on_started: impl Fn(QueueItem),
) {
    loop {
        let wait = if player.is_playing() {
            BUSY_TICK
        } else {
            IDLE_TICK
        };
        match inbox.recv_timeout(wait) {
            Ok(request) => answer(&mut player, request),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        player.tick();
        player.take_started().into_iter().for_each(&on_started);
    }
}

fn answer<O: OutputBackend>(player: &mut Player<O>, request: Request) {
    // A caller that has gone away is not an error.
    match request {
        Request::Command(command, reply) => {
            player.handle(command);
            // Fill the buffer before reporting, so that sound starts at once.
            player.tick();
            let _ = reply.send(player.snapshot());
        }
        Request::Queue(reply) => {
            let _ = reply.send(player.queue().to_vec());
        }
        Request::Session(reply) => {
            let _ = reply.send(player.session());
        }
        Request::Restore(session, reply) => {
            player.restore(*session);
            let _ = reply.send(player.snapshot());
        }
        Request::Eq(reply) => {
            let _ = reply.send(player.eq());
        }
    }
}
