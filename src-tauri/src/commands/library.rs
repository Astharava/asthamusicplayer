use super::{dialog, local_path};
use crate::AppState;
use crate::database::repositories::library::{self, Folder, LibraryStats, Track};
use crate::errors::AppError;
use crate::library::service::ScanStatus;
use base64::Engine as _;
use tauri::{AppHandle, Runtime, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn library_stats(state: State<'_, AppState>) -> Result<LibraryStats, AppError> {
    library::stats(state.database()?.pool()).await
}

#[tauri::command]
pub async fn list_tracks(state: State<'_, AppState>) -> Result<Vec<Track>, AppError> {
    library::tracks(state.database()?.pool()).await
}

#[tauri::command]
pub async fn list_folders(state: State<'_, AppState>) -> Result<Vec<Folder>, AppError> {
    library::folders(state.database()?.pool()).await
}

/// Asks for a folder and adds it. `None` if the dialog was dismissed. The scan
/// continues in the background.
#[tauri::command]
pub async fn add_music_folder<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<Option<Folder>, AppError> {
    state.database()?;
    let chosen = dialog(move || {
        app.dialog()
            .file()
            .set_title("Choose a music folder")
            .blocking_pick_folder()
    })
    .await?;
    let Some(chosen) = chosen else {
        return Ok(None);
    };
    let folder = library::add_folder(state.database()?.pool(), &local_path(chosen)?).await?;
    let scanner = state.scanner()?.clone();
    let id = folder.id;
    tauri::async_runtime::spawn(async move {
        scanner.watch().await;
        scanner.scan(Some(vec![id])).await;
    });
    Ok(Some(folder))
}

#[tauri::command]
pub async fn remove_music_folder(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    library::remove_folder(state.database()?.pool(), id).await?;
    let scanner = state.scanner()?;
    scanner.watch().await;
    scanner.touch();
    Ok(())
}

#[tauri::command]
pub async fn rescan_library(state: State<'_, AppState>) -> Result<(), AppError> {
    let scanner = state.scanner()?.clone();
    tauri::async_runtime::spawn(async move { scanner.scan(None).await });
    Ok(())
}

#[tauri::command]
pub async fn cancel_scan(state: State<'_, AppState>) -> Result<(), AppError> {
    state.scanner()?.cancel();
    Ok(())
}

#[tauri::command]
pub async fn scan_status(state: State<'_, AppState>) -> Result<ScanStatus, AppError> {
    Ok(state.scanner()?.status())
}

#[tauri::command]
pub async fn set_favorite(
    state: State<'_, AppState>,
    id: i64,
    favorite: bool,
) -> Result<(), AppError> {
    library::set_favorite(state.database()?.pool(), id, favorite).await?;
    state.scanner()?.touch();
    Ok(())
}

#[tauri::command]
pub async fn recently_played(state: State<'_, AppState>) -> Result<Vec<i64>, AppError> {
    library::recently_played(state.database()?.pool(), 20).await
}

/// A cached thumbnail as a `data:` URL.
#[tauri::command]
pub async fn get_artwork(state: State<'_, AppState>, key: String) -> Result<String, AppError> {
    let missing = || AppError::InvalidInput("There is no such picture.".into());
    // Only names the cache itself produces, so no other file can be reached.
    let valid = key
        .strip_suffix(".jpg")
        .is_some_and(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()));
    if !valid {
        return Err(missing());
    }
    let path = state.data_dir.join("artwork").join(key);
    let bytes = std::fs::read(path).map_err(|_| missing())?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:image/jpeg;base64,{encoded}"))
}
