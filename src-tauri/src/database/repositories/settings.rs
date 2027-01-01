use crate::errors::AppError;
use sqlx::SqlitePool;
use std::collections::BTreeMap;

/// The settings the interface may read. State the backend keeps for itself
/// (under `playback.`) is left out.
pub async fn get_all(pool: &SqlitePool) -> Result<BTreeMap<String, String>, AppError> {
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT key, value FROM settings WHERE key NOT LIKE 'playback.%'")
            .fetch_all(pool)
            .await?;
    Ok(rows.into_iter().collect())
}

pub async fn set(pool: &SqlitePool, key: &str, value: &str) -> Result<(), AppError> {
    validate(key, value)?;
    store(pool, key, value).await
}

/// Reads one value, including the backend's own.
pub async fn read(pool: &SqlitePool, key: &str) -> Result<Option<String>, AppError> {
    Ok(
        sqlx::query_scalar("SELECT value FROM settings WHERE key = ?")
            .bind(key)
            .fetch_optional(pool)
            .await?,
    )
}

/// Writes without validation, for values the backend produces itself.
pub async fn store(pool: &SqlitePool, key: &str, value: &str) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO settings (key, value) VALUES (?, ?)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
    )
    .bind(key)
    .bind(value)
    .execute(pool)
    .await?;
    Ok(())
}

/// Only known keys with well-formed values are stored.
fn validate(key: &str, value: &str) -> Result<(), AppError> {
    let problem = match key {
        "appearance.accent" => {
            let ok = value.len() == 7
                && value.starts_with('#')
                && value.bytes().skip(1).all(|b| b.is_ascii_hexdigit());
            (!ok).then_some("The accent colour must look like #8b5cf6.")
        }
        "layout.sidebarCollapsed" | "layout.queueVisible" => (!matches!(value, "true" | "false"))
            .then_some("That layout setting must be true or false."),
        "layout.queueWidth" => (!value.parse::<u32>().is_ok_and(|w| (180..=600).contains(&w)))
            .then_some("The queue width must be between 180 and 600."),
        "table.columns" => (value.len() > 2000).then_some("That column layout is too long."),
        _ => Some("Unknown setting."),
    };
    problem.map_or(Ok(()), |message| {
        Err(AppError::InvalidInput(message.into()))
    })
}
