use crate::AppState;
use crate::database::repositories::diagnostics;
use crate::errors::AppError;
use tauri::State;

#[tauri::command]
pub async fn unicode_roundtrip(
    state: State<'_, AppState>,
    samples: Vec<String>,
) -> Result<Vec<String>, AppError> {
    diagnostics::unicode_roundtrip(state.database()?.pool(), &samples).await
}
