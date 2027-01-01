pub mod audio;
pub mod commands;
pub mod database;
pub mod errors;
mod logging;
pub mod playback;

use database::Database;
use errors::AppError;
use std::path::PathBuf;
use tauri::Manager;

/// Shared backend state. A database failure is kept, not fatal, so the window
/// still opens and can explain what is wrong.
pub struct AppState {
    database: Result<Database, AppError>,
    pub data_dir: PathBuf,
    pub log_dir: PathBuf,
}

impl AppState {
    pub async fn open(data_dir: PathBuf, log_dir: PathBuf) -> Self {
        let database = Database::open(&data_dir.join("library.db")).await;
        match &database {
            Ok(_) => tracing::info!("database ready"),
            Err(error) => tracing::error!(%error, "could not open the database"),
        }
        Self {
            database,
            data_dir,
            log_dir,
        }
    }

    pub fn database(&self) -> Result<&Database, AppError> {
        self.database.as_ref().map_err(Clone::clone)
    }
}

/// Installs the command handlers. Shared by the application and the IPC tests.
pub fn register<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.invoke_handler(tauri::generate_handler![
        commands::app::app_info,
        commands::app::exit_app,
        commands::diagnostics::unicode_roundtrip,
        commands::library::library_stats,
        commands::settings::get_settings,
        commands::settings::set_setting,
    ])
}

pub fn run() {
    register(tauri::Builder::default())
        .setup(|app| {
            // Both live outside the installation directory, so they survive upgrades.
            let data_dir = app.path().app_data_dir()?;
            let log_dir = app.path().app_log_dir()?;
            app.manage(logging::init(&log_dir));
            app.manage(tauri::async_runtime::block_on(AppState::open(
                data_dir, log_dir,
            )));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to start AsthaMusicPlayer");
}
