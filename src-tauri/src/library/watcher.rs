//! Notices changes in the music folders.

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::Duration;

/// A copy in progress produces a stream of events; act once it has settled.
const QUIET: Duration = Duration::from_secs(3);

/// Watching stops when this is dropped.
pub struct FolderWatcher {
    _watcher: RecommendedWatcher,
}

/// Calls `on_change` with the folders that changed, after things settle.
pub fn watch(
    folders: Vec<PathBuf>,
    on_change: impl Fn(Vec<PathBuf>) + Send + 'static,
) -> notify::Result<FolderWatcher> {
    let (events, inbox) = channel();
    let mut watcher = RecommendedWatcher::new(events, Config::default())?;
    for folder in &folders {
        // One unreadable folder must not stop the others being watched.
        if let Err(error) = watcher.watch(folder, RecursiveMode::Recursive) {
            tracing::warn!(folder = %folder.display(), %error, "cannot watch folder");
        }
    }
    std::thread::Builder::new()
        .name("folder-watch".into())
        .spawn(move || collect(&folders, &inbox, &on_change))
        .map_err(notify::Error::io)?;
    Ok(FolderWatcher { _watcher: watcher })
}

fn collect(
    folders: &[PathBuf],
    inbox: &Receiver<notify::Result<Event>>,
    on_change: &impl Fn(Vec<PathBuf>),
) {
    let mut changed: Vec<PathBuf> = Vec::new();
    loop {
        let event = if changed.is_empty() {
            inbox.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            inbox.recv_timeout(QUIET)
        };
        match event {
            Ok(Ok(event)) => {
                // Reading a file is not a change.
                if matches!(event.kind, EventKind::Access(_)) {
                    continue;
                }
                for path in &event.paths {
                    if let Some(folder) = containing(folders, path)
                        && !changed.contains(folder)
                    {
                        changed.push(folder.clone());
                    }
                }
            }
            Ok(Err(error)) => tracing::warn!(%error, "folder watch"),
            Err(RecvTimeoutError::Timeout) => on_change(std::mem::take(&mut changed)),
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

fn containing<'a>(folders: &'a [PathBuf], path: &Path) -> Option<&'a PathBuf> {
    folders.iter().find(|f| path.starts_with(f))
}
