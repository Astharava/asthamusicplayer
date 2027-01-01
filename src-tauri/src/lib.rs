pub mod audio;
pub mod commands;
pub mod database;
pub mod errors;
pub mod library;
mod logging;
pub mod playback;

use audio::output::CpalOutput;
use database::Database;
use database::repositories::{library as tracks, settings};
use errors::AppError;
use library::service::Scanner;
use playback::player::{Command, Session, Snapshot};
use playback::service::PlayerHandle;
use std::path::{Path, PathBuf};
use tauri::Manager;

const SESSION_KEY: &str = "playback.session";

/// Shared backend state. A database failure is kept, not fatal, so the window
/// still opens and can explain what is wrong.
pub struct AppState {
    database: Result<Database, AppError>,
    scanner: Option<Scanner>,
    pub player: PlayerHandle,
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
        let scanner = database
            .as_ref()
            .ok()
            .map(|db| Scanner::new(db.pool().clone(), data_dir.join("artwork")));

        let history = database.as_ref().ok().map(|db| db.pool().clone());
        let runtime = tokio::runtime::Handle::current();
        let player = PlayerHandle::spawn(CpalOutput::default, move |item| {
            if let Some(pool) = history.clone() {
                runtime.spawn(async move {
                    if let Err(error) = tracks::record_play(&pool, &item.path).await {
                        tracing::warn!(%error, "could not record play history");
                    }
                });
            }
        });

        let state = Self {
            database,
            scanner,
            player,
            data_dir,
            log_dir,
        };
        state.restore_session().await;
        state
    }

    pub fn database(&self) -> Result<&Database, AppError> {
        self.database.as_ref().map_err(Clone::clone)
    }

    pub fn scanner(&self) -> Result<&Scanner, AppError> {
        self.database()?;
        self.scanner.as_ref().ok_or(AppError::Player)
    }

    pub fn player_send(&self, command: Command) -> Result<Snapshot, AppError> {
        self.player.send(command).ok_or(AppError::Player)
    }

    /// Adds a music folder and scans it before returning.
    pub async fn add_folder(&self, path: &Path) -> Result<tracks::Folder, AppError> {
        let folder = tracks::add_folder(self.database()?.pool(), path).await?;
        let scanner = self.scanner()?;
        scanner.scan(Some(vec![folder.id])).await;
        scanner.watch().await;
        Ok(folder)
    }

    async fn restore_session(&self) {
        let Ok(database) = self.database() else {
            return;
        };
        let saved = match settings::read(database.pool(), SESSION_KEY).await {
            Ok(saved) => saved,
            Err(error) => {
                tracing::warn!(%error, "could not read the saved session");
                return;
            }
        };
        match saved.as_deref().map(serde_json::from_str::<Session>) {
            Some(Ok(session)) => {
                self.player.restore(session);
            }
            Some(Err(error)) => tracing::warn!(%error, "ignoring a damaged saved session"),
            None => {}
        }
    }

    /// Stores the queue, position and sound settings for next time.
    pub async fn save_session(&self) {
        let (Ok(database), Some(session)) = (self.database(), self.player.session()) else {
            return;
        };
        let Ok(json) = serde_json::to_string(&session) else {
            return;
        };
        if let Err(error) = settings::store(database.pool(), SESSION_KEY, &json).await {
            tracing::warn!(%error, "could not save the session");
        }
    }
}

/// Installs the command handlers. Shared by the application and the IPC tests.
pub fn register<R: tauri::Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
            commands::app::exit_app,
            commands::diagnostics::unicode_roundtrip,
            commands::library::add_music_folder,
            commands::library::cancel_scan,
            commands::library::get_artwork,
            commands::library::library_stats,
            commands::library::list_folders,
            commands::library::list_tracks,
            commands::library::recently_played,
            commands::library::remove_music_folder,
            commands::library::rescan_library,
            commands::library::scan_status,
            commands::library::set_favorite,
            commands::player::open_files,
            commands::player::player_command,
            commands::player::player_eq,
            commands::player::player_queue,
            commands::player::player_state,
            commands::playlists::add_to_playlist,
            commands::playlists::create_playlist,
            commands::playlists::delete_playlist,
            commands::playlists::export_playlist,
            commands::playlists::import_playlist,
            commands::playlists::list_playlists,
            commands::playlists::move_in_playlist,
            commands::playlists::play_playlist,
            commands::playlists::playlist_entries,
            commands::playlists::remove_from_playlist,
            commands::playlists::rename_playlist,
            commands::playlists::save_queue_as_playlist,
            commands::settings::get_settings,
            commands::settings::set_setting,
        ])
}

/// How often the queue and position are saved while running.
const SAVE_EVERY: std::time::Duration = std::time::Duration::from_secs(10);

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

            // Catch up with changes made while closed, then keep watching.
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let state = handle.state::<AppState>();
                if let Ok(scanner) = state.scanner() {
                    scanner.watch().await;
                    scanner.scan(None).await;
                }
                loop {
                    tokio::time::sleep(SAVE_EVERY).await;
                    state.save_session().await;
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { .. } => {
                let state = window.state::<AppState>();
                tauri::async_runtime::block_on(state.save_session());
            }
            tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) => {
                let handle = window.app_handle().clone();
                let paths = paths.clone();
                tauri::async_runtime::spawn(async move {
                    commands::player::accept_dropped(&handle.state::<AppState>(), paths).await;
                });
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("failed to start AsthaMusicPlayer")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::ExitRequested { .. }) {
                let state = app.state::<AppState>();
                tauri::async_runtime::block_on(state.save_session());
            }
        });
}
