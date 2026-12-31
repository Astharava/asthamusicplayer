use crate::errors::AppError;
use sqlx::SqlitePool;

const MAX_SAMPLES: usize = 100;
const MAX_SAMPLE_BYTES: usize = 4096;

/// Writes strings to a temporary SQLite table and reads them back, so the UI can
/// show whether text survives the whole stack. Leaves nothing behind.
pub async fn unicode_roundtrip(
    pool: &SqlitePool,
    samples: &[String],
) -> Result<Vec<String>, AppError> {
    if samples.len() > MAX_SAMPLES || samples.iter().any(|s| s.len() > MAX_SAMPLE_BYTES) {
        return Err(AppError::InvalidInput(
            "Too much text for the text check.".into(),
        ));
    }
    let mut tx = pool.begin().await?;
    sqlx::query(
        "CREATE TEMP TABLE unicode_check (position INTEGER PRIMARY KEY, text TEXT NOT NULL)",
    )
    .execute(&mut *tx)
    .await?;
    for (position, text) in (0_i64..).zip(samples) {
        sqlx::query("INSERT INTO temp.unicode_check (position, text) VALUES (?, ?)")
            .bind(position)
            .bind(text.as_str())
            .execute(&mut *tx)
            .await?;
    }
    let stored = sqlx::query_scalar("SELECT text FROM temp.unicode_check ORDER BY position")
        .fetch_all(&mut *tx)
        .await?;
    // Rolling back also drops the temporary table.
    tx.rollback().await?;
    Ok(stored)
}
