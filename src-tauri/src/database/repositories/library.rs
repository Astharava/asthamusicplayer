use crate::errors::AppError;
use sqlx::SqlitePool;

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStats {
    pub track_count: i64,
    pub total_duration_ms: i64,
}

pub async fn stats(pool: &SqlitePool) -> Result<LibraryStats, AppError> {
    let (track_count, total_duration_ms) =
        sqlx::query_as("SELECT COUNT(*), COALESCE(SUM(duration_ms), 0) FROM tracks")
            .fetch_one(pool)
            .await?;
    Ok(LibraryStats {
        track_count,
        total_duration_ms,
    })
}
