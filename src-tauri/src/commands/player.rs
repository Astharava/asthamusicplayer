use super::{dialog, local_path};
use crate::AppState;
use crate::audio::eq::EqSettings;
use crate::database::repositories::{library, playlists};
use crate::errors::AppError;
use crate::library::metadata;
use crate::playback::player::{Command, Snapshot};
use crate::playback::queue::{QueueEntry, QueueItem, RepeatMode};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Runtime, State};
use tauri_plugin_dialog::DialogExt;

/// What the interface may ask of the player. Tracks are named by library id,
/// so the webview never supplies a file path.
#[derive(Debug, serde::Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PlayerRequest {
    PlayTracks { ids: Vec<i64>, start: usize },
    AppendTracks { ids: Vec<i64> },
    PlayNextTracks { ids: Vec<i64> },
    PlayEntry { id: u64 },
    RemoveEntry { id: u64 },
    MoveEntry { from: usize, to: usize },
    ClearQueue,
    Toggle,
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    Seek { ms: u64 },
    SetVolume { volume: f32 },
    SetMuted { muted: bool },
    SetShuffle { shuffle: bool },
    SetRepeat { repeat: RepeatMode },
    SetEq { settings: EqSettings },
}

#[tauri::command]
pub async fn player_command(
    state: State<'_, AppState>,
    request: PlayerRequest,
) -> Result<Snapshot, AppError> {
    let items = async |ids: &[i64]| library::queue_items(state.database()?.pool(), ids).await;
    let command = match request {
        PlayerRequest::PlayTracks { ids, start } => {
            // Keep the chosen track selected even if some ids have gone.
            let wanted = ids.get(start).copied();
            let items = items(&ids).await?;
            let start = items.iter().position(|i| i.track_id == wanted).unwrap_or(0);
            if items.is_empty() {
                Command::Refresh
            } else {
                Command::PlayItems { items, start }
            }
        }
        PlayerRequest::AppendTracks { ids } => Command::Append(items(&ids).await?),
        PlayerRequest::PlayNextTracks { ids } => Command::PlayNext(items(&ids).await?),
        PlayerRequest::PlayEntry { id } => Command::PlayEntry(id),
        PlayerRequest::RemoveEntry { id } => Command::RemoveEntry(id),
        PlayerRequest::MoveEntry { from, to } => Command::MoveEntry { from, to },
        PlayerRequest::ClearQueue => Command::ClearQueue,
        PlayerRequest::Toggle => Command::Toggle,
        PlayerRequest::Play => Command::Play,
        PlayerRequest::Pause => Command::Pause,
        PlayerRequest::Stop => Command::Stop,
        PlayerRequest::Next => Command::Next,
        PlayerRequest::Previous => Command::Previous,
        PlayerRequest::Seek { ms } => Command::Seek(ms),
        PlayerRequest::SetVolume { volume } => Command::SetVolume(volume),
        PlayerRequest::SetMuted { muted } => Command::SetMuted(muted),
        PlayerRequest::SetShuffle { shuffle } => Command::SetShuffle(shuffle),
        PlayerRequest::SetRepeat { repeat } => Command::SetRepeat(repeat),
        PlayerRequest::SetEq { settings } => Command::SetEq(settings),
    };
    state.player_send(command)
}

#[tauri::command]
pub async fn player_state(state: State<'_, AppState>) -> Result<Snapshot, AppError> {
    state.player_send(Command::Refresh)
}

#[tauri::command]
pub async fn player_queue(state: State<'_, AppState>) -> Result<Vec<QueueEntry>, AppError> {
    state.player.queue().ok_or(AppError::Player)
}

#[tauri::command]
pub async fn player_eq(state: State<'_, AppState>) -> Result<EqSettings, AppError> {
    state.player.eq().ok_or(AppError::Player)
}

/// A queue item for a file chosen directly, which need not be in the library.
fn item_for(path: &Path) -> Option<QueueItem> {
    let text = path.to_str()?;
    let tags = metadata::read(path).unwrap_or_default();
    let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or(text);
    Some(QueueItem {
        track_id: None,
        path: text.to_string(),
        title: tags.title.unwrap_or_else(|| name.to_string()),
        artist: tags.artist,
        album: tags.album,
        duration_ms: tags.duration_ms.and_then(|d| u64::try_from(d).ok()),
    })
}

/// Asks for audio files and plays them.
#[tauri::command]
pub async fn open_files<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<Snapshot, AppError> {
    let chosen = dialog(move || {
        app.dialog()
            .file()
            .set_title("Open music files")
            .add_filter("Music", &metadata::EXTENSIONS)
            .blocking_pick_files()
    })
    .await?;
    let items: Vec<QueueItem> = chosen
        .unwrap_or_default()
        .into_iter()
        .map(local_path)
        .collect::<Result<Vec<_>, _>>()?
        .iter()
        .filter_map(|p| item_for(p))
        .collect();
    if items.is_empty() {
        return state.player_send(Command::Refresh);
    }
    state.player_send(Command::PlayItems { items, start: 0 })
}

/// Files and folders dragged onto the window: folders join the library,
/// playlists are imported and music files are played.
pub async fn accept_dropped(state: &AppState, paths: Vec<PathBuf>) {
    let mut items = Vec::new();
    for path in paths {
        if path.is_dir() {
            if let Err(error) = state.add_folder(&path).await {
                tracing::warn!(%error, "dropped folder not added");
            }
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("m3u") || e.eq_ignore_ascii_case("m3u8"))
        {
            let imported = match state.database() {
                Ok(db) => playlists::import(db.pool(), &path).await.map(|_| ()),
                Err(error) => Err(error),
            };
            match imported {
                Ok(()) => {
                    if let Ok(scanner) = state.scanner() {
                        scanner.touch();
                    }
                }
                Err(error) => tracing::warn!(%error, "dropped playlist not imported"),
            }
        } else if metadata::is_supported(&path) {
            items.extend(item_for(&path));
        }
    }
    if !items.is_empty()
        && let Err(error) = state.player_send(Command::PlayItems { items, start: 0 })
    {
        tracing::warn!(%error, "dropped files not played");
    }
}
