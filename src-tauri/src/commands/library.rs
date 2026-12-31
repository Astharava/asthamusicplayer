use crate::AppState;
use crate::database::repositories::library::{self, LibraryStats};
use crate::errors::AppError;
use tauri::State;

#[tauri::command]
pub async fn library_stats(state: State<'_, AppState>) -> Result<LibraryStats, AppError> {
    library::stats(state.database()?.pool()).await
}
