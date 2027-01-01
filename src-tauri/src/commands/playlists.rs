use super::{dialog, local_path};
use crate::AppState;
use crate::database::repositories::playlists::{self, Playlist, PlaylistEntry};
use crate::errors::AppError;
use crate::playback::player::{Command, Snapshot};
use crate::playback::queue::QueueItem;
use tauri::{AppHandle, Runtime, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn list_playlists(state: State<'_, AppState>) -> Result<Vec<Playlist>, AppError> {
    playlists::all(state.database()?.pool()).await
}

#[tauri::command]
pub async fn create_playlist(state: State<'_, AppState>, name: String) -> Result<i64, AppError> {
    playlists::create(state.database()?.pool(), &name).await
}

#[tauri::command]
pub async fn rename_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    name: String,
) -> Result<(), AppError> {
    playlists::rename(state.database()?.pool(), playlist_id, &name).await
}

#[tauri::command]
pub async fn delete_playlist(state: State<'_, AppState>, playlist_id: i64) -> Result<(), AppError> {
    playlists::delete(state.database()?.pool(), playlist_id).await
}

#[tauri::command]
pub async fn playlist_entries(
    state: State<'_, AppState>,
    playlist_id: i64,
) -> Result<Vec<PlaylistEntry>, AppError> {
    playlists::entries(state.database()?.pool(), playlist_id).await
}

#[tauri::command]
pub async fn add_to_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    track_ids: Vec<i64>,
) -> Result<(), AppError> {
    playlists::add_tracks(state.database()?.pool(), playlist_id, &track_ids).await
}

#[tauri::command]
pub async fn save_queue_as_playlist(
    state: State<'_, AppState>,
    name: String,
) -> Result<i64, AppError> {
    let pool = state.database()?.pool();
    let queue = state.player.queue().ok_or(AppError::Player)?;
    let id = playlists::create(pool, &name).await?;
    playlists::add_items(pool, id, queue.into_iter().map(|e| e.item).collect()).await?;
    Ok(id)
}

#[tauri::command]
pub async fn remove_from_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    entry_id: i64,
) -> Result<(), AppError> {
    playlists::remove_entry(state.database()?.pool(), playlist_id, entry_id).await
}

#[tauri::command]
pub async fn move_in_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    from: usize,
    to: usize,
) -> Result<(), AppError> {
    playlists::move_entry(state.database()?.pool(), playlist_id, from, to).await
}

#[tauri::command]
pub async fn play_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    start: usize,
) -> Result<Snapshot, AppError> {
    let items: Vec<QueueItem> = playlists::entries(state.database()?.pool(), playlist_id)
        .await?
        .into_iter()
        .map(|e| QueueItem {
            track_id: e.track_id,
            path: e.path,
            title: e.title,
            artist: e.artist,
            album: None,
            duration_ms: e.duration_ms.and_then(|d| u64::try_from(d).ok()),
        })
        .collect();
    if items.is_empty() {
        return state.player_send(Command::Refresh);
    }
    state.player_send(Command::PlayItems { items, start })
}

/// `None` if the dialog was dismissed.
#[tauri::command]
pub async fn import_playlist<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<Option<i64>, AppError> {
    let pool = state.database()?.pool();
    let chosen = dialog(move || {
        app.dialog()
            .file()
            .set_title("Import a playlist")
            .add_filter("Playlists", &["m3u", "m3u8"])
            .blocking_pick_file()
    })
    .await?;
    match chosen {
        Some(file) => Ok(Some(playlists::import(pool, &local_path(file)?).await?)),
        None => Ok(None),
    }
}

/// Returns whether a file was written.
#[tauri::command]
pub async fn export_playlist<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    playlist_id: i64,
    name: String,
) -> Result<bool, AppError> {
    let pool = state.database()?.pool();
    // The suggested file name must not contain characters Windows refuses.
    let safe: String = name
        .chars()
        .map(|c| {
            if r#"<>:"/\|?*"#.contains(c) || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let chosen = dialog(move || {
        app.dialog()
            .file()
            .set_title("Export the playlist")
            .set_file_name(format!("{safe}.m3u8"))
            .add_filter("Playlists", &["m3u8", "m3u"])
            .blocking_save_file()
    })
    .await?;
    match chosen {
        Some(file) => {
            playlists::export(pool, playlist_id, &local_path(file)?).await?;
            Ok(true)
        }
        None => Ok(false),
    }
}
