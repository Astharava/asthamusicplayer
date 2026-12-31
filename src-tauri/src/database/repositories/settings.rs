use crate::errors::AppError;
use sqlx::SqlitePool;
use std::collections::BTreeMap;

pub async fn get_all(pool: &SqlitePool) -> Result<BTreeMap<String, String>, AppError> {
    let rows: Vec<(String, String)> = sqlx::query_as("SELECT key, value FROM settings")
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().collect())
}

pub async fn set(pool: &SqlitePool, key: &str, value: &str) -> Result<(), AppError> {
    validate(key, value)?;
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
        _ => Some("Unknown setting."),
    };
    problem.map_or(Ok(()), |message| {
        Err(AppError::InvalidInput(message.into()))
    })
}
