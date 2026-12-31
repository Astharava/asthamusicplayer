use crate::AppState;
use crate::database::repositories::settings;
use crate::errors::AppError;
use std::collections::BTreeMap;
use tauri::State;

#[tauri::command]
pub async fn get_settings(
    state: State<'_, AppState>,
) -> Result<BTreeMap<String, String>, AppError> {
    settings::get_all(state.database()?.pool()).await
}

#[tauri::command]
pub async fn set_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<(), AppError> {
    settings::set(state.database()?.pool(), &key, &value).await
}
