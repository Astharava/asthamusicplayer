pub mod app;
pub mod diagnostics;
pub mod library;
pub mod player;
pub mod playlists;
pub mod settings;

use crate::errors::AppError;
use std::path::PathBuf;
use tauri_plugin_dialog::FilePath;

/// Runs a blocking native dialog away from the async runtime.
async fn dialog<T: Send + 'static>(
    show: impl FnOnce() -> T + Send + 'static,
) -> Result<T, AppError> {
    tauri::async_runtime::spawn_blocking(show)
        .await
        .map_err(|error| AppError::InvalidInput(format!("The file dialog failed: {error}")))
}

fn local_path(chosen: FilePath) -> Result<PathBuf, AppError> {
    chosen
        .into_path()
        .map_err(|_| AppError::InvalidInput("Only files on this computer can be used.".into()))
}
