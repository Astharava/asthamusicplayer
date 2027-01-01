//! Brings the database up to date with one music folder.

use super::{artwork, metadata};
use crate::database::repositories::library::{self, Folder, NewTrack, Stamp};
use crate::errors::AppError;
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;
use walkdir::WalkDir;

/// Files written to the database in one transaction.
const BATCH: usize = 100;
/// Unreadable files named in the result.
const MAX_REPORTED: usize = 50;

#[derive(Debug, Default, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanSummary {
    pub added: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub missing: usize,
    /// Files that could not be indexed, with the reason.
    pub failed: Vec<String>,
    pub cancelled: bool,
    /// The folder itself could not be read, for example an unplugged drive.
    pub unavailable: bool,
}

struct Found {
    path: PathBuf,
    text: String,
    stamp: Stamp,
}

struct Walked {
    files: Vec<Found>,
    failed: Vec<String>,
    /// Part of the tree could not be listed, so absence proves nothing.
    incomplete: bool,
}

pub async fn scan(
    pool: &SqlitePool,
    folder: &Folder,
    art_dir: &Path,
    cancel: &AtomicBool,
    progress: &(dyn Fn(usize, usize) + Send + Sync),
) -> Result<ScanSummary, AppError> {
    let mut summary = ScanSummary::default();
    let root = PathBuf::from(&folder.path);
    if std::fs::read_dir(&root).is_err() {
        summary.unavailable = true;
        return Ok(summary);
    }
    let walked = blocking(move || walk(&root)).await?;
    summary.failed = walked.failed;

    let mut known: HashMap<String, Stamp> = library::stamps(pool, folder.id).await?;
    let mut changed = Vec::new();
    let mut present = Vec::new();
    for found in walked.files {
        match known.remove(&found.text) {
            Some(stamp) if stamp.same_file(&found.stamp) => {
                summary.unchanged += 1;
                present.push(found.text);
            }
            previous => changed.push((found, previous.is_some())),
        }
    }

    let total = changed.len();
    progress(0, total);
    let mut done = 0;
    let mut changed = changed.into_iter().peekable();
    while changed.peek().is_some() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let batch: Vec<(Found, bool)> = changed.by_ref().take(BATCH).collect();
        done += batch.len();
        let art = art_dir.to_path_buf();
        let read = blocking(move || read_batch(batch, &art)).await?;
        for (_, existed) in &read.tracks {
            if *existed {
                summary.updated += 1;
            } else {
                summary.added += 1;
            }
        }
        let tracks: Vec<NewTrack> = read.tracks.into_iter().map(|(t, _)| t).collect();
        library::upsert(pool, folder.id, &tracks).await?;
        summary.failed.extend(read.failed);
        progress(done, total);
    }

    summary.cancelled = cancel.load(Ordering::Relaxed);
    library::set_missing(pool, &present, false).await?;
    if !summary.cancelled && !walked.incomplete {
        let gone: Vec<String> = known.into_keys().collect();
        summary.missing = gone.len();
        library::set_missing(pool, &gone, true).await?;
    }
    library::remove_orphans(pool).await?;
    summary.failed.truncate(MAX_REPORTED);
    Ok(summary)
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| AppError::Database(format!("scan task failed: {error}")))
}

fn walk(root: &Path) -> Walked {
    let mut walked = Walked {
        files: Vec::new(),
        failed: Vec::new(),
        incomplete: false,
    };
    // Links are not followed, which also rules out loops.
    for entry in WalkDir::new(root).sort_by_file_name() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                walked.incomplete = true;
                walked.failed.push(error.to_string());
                continue;
            }
        };
        if !entry.file_type().is_file() || !metadata::is_supported(entry.path()) {
            continue;
        }
        let path = entry.into_path();
        // A name that is not valid Unicode cannot be stored without loss.
        let Some(text) = path.to_str().map(str::to_string) else {
            walked
                .failed
                .push(format!("{}: the name is not valid Unicode", path.display()));
            continue;
        };
        let Ok(info) = std::fs::metadata(&path) else {
            walked.incomplete = true;
            walked.failed.push(format!("{text}: cannot be read"));
            continue;
        };
        let modified = info
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_millis() as i64);
        walked.files.push(Found {
            path,
            text,
            stamp: Stamp {
                size: info.len() as i64,
                modified,
            },
        });
    }
    walked
}

struct Batch {
    tracks: Vec<(NewTrack, bool)>,
    failed: Vec<String>,
}

fn read_batch(batch: Vec<(Found, bool)>, art_dir: &Path) -> Batch {
    let mut result = Batch {
        tracks: Vec::new(),
        failed: Vec::new(),
    };
    // Tracks of an album share a folder; look for its cover once.
    let mut covers: HashMap<PathBuf, Option<String>> = HashMap::new();
    for (found, existed) in batch {
        let metadata = match metadata::read(&found.path) {
            Ok(metadata) => metadata,
            Err(error) => {
                // Still listed under its name; playing it will say why if the
                // audio is damaged too.
                result.failed.push(format!("{}: {error}", found.text));
                metadata::Metadata::default()
            }
        };
        let embedded = metadata
            .picture
            .as_deref()
            .and_then(|p| artwork::store(art_dir, p));
        let artwork_key = embedded.or_else(|| {
            let directory = found.path.parent()?.to_path_buf();
            covers
                .entry(directory)
                .or_insert_with_key(|dir| {
                    let file = artwork::beside(dir)?;
                    artwork::store(art_dir, &artwork::read_limited(&file)?)
                })
                .clone()
        });
        result.tracks.push((
            NewTrack {
                codec: metadata::codec_name(&found.path),
                file_name: found
                    .path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string(),
                path: found.text,
                stamp: found.stamp,
                artwork_key,
                metadata,
            },
            existed,
        ));
    }
    result
}
