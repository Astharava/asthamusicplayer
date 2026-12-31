use crate::AppState;
use crate::errors::AppError;
use tauri::{AppHandle, Runtime, State};

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    name: String,
    version: String,
    platform: &'static str,
    data_dir: String,
    log_dir: String,
    /// None when the database could not be opened.
    schema_version: Option<i64>,
}

#[tauri::command]
pub async fn app_info<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<AppInfo, AppError> {
    let schema_version = match state.database() {
        Ok(database) => Some(database.schema_version().await?),
        Err(_) => None,
    };
    let package = app.package_info();
    Ok(AppInfo {
        name: package.name.clone(),
        version: package.version.to_string(),
        platform: std::env::consts::OS,
        // Shown to the user only; never used to open files.
        data_dir: state.data_dir.display().to_string(),
        log_dir: state.log_dir.display().to_string(),
        schema_version,
    })
}

#[tauri::command]
pub fn exit_app<R: Runtime>(app: AppHandle<R>) {
    app.exit(0);
}
