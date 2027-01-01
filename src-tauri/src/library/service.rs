//! Runs scans one at a time in the background and reports how they are going.

use super::scanner::{self, ScanSummary};
use super::watcher::{self, FolderWatcher};
use crate::database::repositories::library;
use sqlx::SqlitePool;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Debug, Default, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanStatus {
    pub running: bool,
    pub folder: Option<String>,
    pub done: usize,
    pub total: usize,
    /// Result of the last finished run.
    pub last: Option<ScanReport>,
    /// Increases whenever the library changes.
    pub revision: u64,
}

#[derive(Debug, Default, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub added: usize,
    pub updated: usize,
    pub missing: usize,
    pub failed: Vec<String>,
    pub unavailable: Vec<String>,
    pub cancelled: bool,
    /// Set when the database could not be written.
    pub error: Option<String>,
}

impl ScanReport {
    fn add(&mut self, folder: &str, summary: ScanSummary) {
        self.added += summary.added;
        self.updated += summary.updated;
        self.missing += summary.missing;
        self.failed.extend(summary.failed);
        self.cancelled |= summary.cancelled;
        if summary.unavailable {
            self.unavailable.push(folder.to_string());
        }
    }
}

#[derive(Clone)]
pub struct Scanner {
    inner: Arc<Inner>,
}

struct Inner {
    pool: SqlitePool,
    art_dir: PathBuf,
    status: Mutex<ScanStatus>,
    one_at_a_time: tokio::sync::Mutex<()>,
    cancel: AtomicBool,
    watcher: Mutex<Option<FolderWatcher>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Scanner {
    pub fn new(pool: SqlitePool, art_dir: PathBuf) -> Self {
        Self {
            inner: Arc::new(Inner {
                pool,
                art_dir,
                status: Mutex::new(ScanStatus::default()),
                one_at_a_time: tokio::sync::Mutex::new(()),
                cancel: AtomicBool::new(false),
                watcher: Mutex::new(None),
            }),
        }
    }

    pub fn status(&self) -> ScanStatus {
        lock(&self.inner.status).clone()
    }

    pub fn cancel(&self) {
        self.inner.cancel.store(true, Ordering::Relaxed);
    }

    /// Marks the library as changed, so the interface reloads it.
    pub fn touch(&self) {
        lock(&self.inner.status).revision += 1;
    }

    /// Scans the given folders, or all of them, after any scan already running.
    pub async fn scan(&self, only: Option<Vec<i64>>) {
        let inner = &self.inner;
        let _turn = inner.one_at_a_time.lock().await;
        inner.cancel.store(false, Ordering::Relaxed);
        let mut report = ScanReport::default();
        lock(&inner.status).running = true;

        match library::folders(&inner.pool).await {
            Ok(folders) => {
                for folder in folders {
                    if only.as_ref().is_some_and(|ids| !ids.contains(&folder.id)) {
                        continue;
                    }
                    if inner.cancel.load(Ordering::Relaxed) {
                        report.cancelled = true;
                        break;
                    }
                    lock(&inner.status).folder = Some(folder.path.clone());
                    let progress = |done, total| {
                        let mut status = lock(&inner.status);
                        status.done = done;
                        status.total = total;
                        // Show tracks as they arrive.
                        if done > 0 {
                            status.revision += 1;
                        }
                    };
                    match scanner::scan(
                        &inner.pool,
                        &folder,
                        &inner.art_dir,
                        &inner.cancel,
                        &progress,
                    )
                    .await
                    {
                        Ok(summary) => report.add(&folder.path, summary),
                        Err(error) => {
                            tracing::error!(%error, folder = folder.path, "scan failed");
                            report.error = Some("The library could not be updated.".into());
                        }
                    }
                }
            }
            Err(error) => {
                tracing::error!(%error, "scan failed");
                report.error = Some("The library could not be read.".into());
            }
        }

        let mut status = lock(&inner.status);
        status.running = false;
        status.folder = None;
        status.done = 0;
        status.total = 0;
        status.last = Some(report);
        status.revision += 1;
    }

    /// Watches the current folders, replacing any earlier watch.
    pub async fn watch(&self) {
        let folders = match library::folders(&self.inner.pool).await {
            Ok(folders) => folders,
            Err(error) => {
                tracing::error!(%error, "cannot watch folders");
                return;
            }
        };
        let ids: Vec<(i64, PathBuf)> = folders
            .iter()
            .map(|f| (f.id, PathBuf::from(&f.path)))
            .collect();
        let paths = ids.iter().map(|(_, path)| path.clone()).collect();
        let runtime = tokio::runtime::Handle::current();
        // Held weakly so the watch thread does not keep the scanner alive.
        let weak = Arc::downgrade(&self.inner);
        let result = watcher::watch(paths, move |changed| {
            let Some(inner) = weak.upgrade() else { return };
            let only: Vec<i64> = ids
                .iter()
                .filter(|(_, path)| changed.contains(path))
                .map(|(id, _)| *id)
                .collect();
            let scanner = Scanner { inner };
            runtime.spawn(async move { scanner.scan(Some(only)).await });
        });
        match result {
            Ok(watcher) => *lock(&self.inner.watcher) = Some(watcher),
            Err(error) => tracing::warn!(%error, "folder monitoring is unavailable"),
        }
    }
}
