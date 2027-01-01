use crate::database::repositories::library;
use crate::errors::AppError;
use crate::library::m3u;
use crate::playback::queue::QueueItem;
use sqlx::SqlitePool;
use std::path::Path;

#[derive(Debug, serde::Serialize)]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub artist: Option<String>,
    pub duration_ms: Option<i64>,
    /// Set while the file is also in the library.
    pub track_id: Option<i64>,
    pub missing: bool,
}

struct NewEntry {
    path: String,
    title: String,
    artist: Option<String>,
    duration_ms: Option<i64>,
}

fn valid_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 200 {
        return Err(AppError::InvalidInput(
            "A playlist name needs 1 to 200 characters.".into(),
        ));
    }
    Ok(name)
}

pub async fn all(pool: &SqlitePool) -> Result<Vec<Playlist>, AppError> {
    let rows: Vec<(i64, String, i64)> = sqlx::query_as(
        "SELECT p.id, p.name, COUNT(e.id) FROM playlists p
         LEFT JOIN playlist_entries e ON e.playlist_id = p.id
         GROUP BY p.id ORDER BY p.id",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, name, count)| Playlist { id, name, count })
        .collect())
}

pub async fn create(pool: &SqlitePool, name: &str) -> Result<i64, AppError> {
    Ok(sqlx::query("INSERT INTO playlists (name) VALUES (?)")
        .bind(valid_name(name)?)
        .execute(pool)
        .await?
        .last_insert_rowid())
}

pub async fn rename(pool: &SqlitePool, id: i64, name: &str) -> Result<(), AppError> {
    sqlx::query("UPDATE playlists SET name = ? WHERE id = ?")
        .bind(valid_name(name)?)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn delete(pool: &SqlitePool, id: i64) -> Result<(), AppError> {
    sqlx::query("DELETE FROM playlists WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn entries(pool: &SqlitePool, playlist: i64) -> Result<Vec<PlaylistEntry>, AppError> {
    type Row = (
        i64,
        String,
        String,
        Option<String>,
        Option<i64>,
        Option<i64>,
    );
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT e.id, e.path, e.title, e.artist, e.duration_ms, t.id
         FROM playlist_entries e LEFT JOIN tracks t ON t.path = e.path
         WHERE e.playlist_id = ? ORDER BY e.position",
    )
    .bind(playlist)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, path, title, artist, duration_ms, track_id)| PlaylistEntry {
                id,
                missing: !Path::new(&path).is_file(),
                path,
                title,
                artist,
                duration_ms,
                track_id,
            },
        )
        .collect())
}

async fn push(pool: &SqlitePool, playlist: i64, entries: Vec<NewEntry>) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let mut position: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(position) + 1, 0) FROM playlist_entries WHERE playlist_id = ?",
    )
    .bind(playlist)
    .fetch_one(&mut *tx)
    .await?;
    for entry in entries {
        sqlx::query(
            "INSERT INTO playlist_entries
                 (playlist_id, position, path, title, artist, duration_ms)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(playlist)
        .bind(position)
        .bind(entry.path)
        .bind(entry.title)
        .bind(entry.artist)
        .bind(entry.duration_ms)
        .execute(&mut *tx)
        .await?;
        position += 1;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn add_tracks(pool: &SqlitePool, playlist: i64, ids: &[i64]) -> Result<(), AppError> {
    let items = library::queue_items(pool, ids).await?;
    add_items(pool, playlist, items).await
}

pub async fn add_items(
    pool: &SqlitePool,
    playlist: i64,
    items: Vec<QueueItem>,
) -> Result<(), AppError> {
    let entries = items
        .into_iter()
        .map(|item| NewEntry {
            path: item.path,
            title: item.title,
            artist: item.artist,
            duration_ms: item.duration_ms.and_then(|d| i64::try_from(d).ok()),
        })
        .collect();
    push(pool, playlist, entries).await
}

pub async fn remove_entry(pool: &SqlitePool, playlist: i64, entry: i64) -> Result<(), AppError> {
    sqlx::query("DELETE FROM playlist_entries WHERE id = ? AND playlist_id = ?")
        .bind(entry)
        .bind(playlist)
        .execute(pool)
        .await?;
    Ok(())
}

/// Moves the entry at row `from` to row `to`.
pub async fn move_entry(
    pool: &SqlitePool,
    playlist: i64,
    from: usize,
    to: usize,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    let mut ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM playlist_entries WHERE playlist_id = ? ORDER BY position",
    )
    .bind(playlist)
    .fetch_all(&mut *tx)
    .await?;
    if from >= ids.len() || to >= ids.len() {
        return Ok(());
    }
    let moved = ids.remove(from);
    ids.insert(to, moved);
    for (position, id) in ids.into_iter().enumerate() {
        sqlx::query("UPDATE playlist_entries SET position = ? WHERE id = ?")
            .bind(position as i64)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Creates a playlist from an M3U file and returns its id.
pub async fn import(pool: &SqlitePool, file: &Path) -> Result<i64, AppError> {
    let unreadable = || AppError::InvalidInput("That playlist file could not be read.".into());
    let size = std::fs::metadata(file).map_err(|_| unreadable())?.len();
    if size > 10 * 1024 * 1024 {
        return Err(AppError::InvalidInput(
            "That file is too large to be a playlist.".into(),
        ));
    }
    let bytes = std::fs::read(file).map_err(|_| unreadable())?;
    let base = file.parent().ok_or_else(unreadable)?;
    let parsed = m3u::parse(&bytes, base);
    if parsed.is_empty() {
        return Err(AppError::InvalidInput(
            "No local music files are listed in that playlist.".into(),
        ));
    }
    let name = file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Imported playlist");
    let name: String = name.chars().take(200).collect();
    let playlist = create(pool, &name).await?;
    let entries = parsed
        .into_iter()
        .map(|entry| NewEntry {
            title: entry.title.unwrap_or_else(|| {
                Path::new(&entry.path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&entry.path)
                    .to_string()
            }),
            path: entry.path,
            artist: None,
            duration_ms: entry.duration_ms,
        })
        .collect();
    push(pool, playlist, entries).await?;
    Ok(playlist)
}

pub async fn export(pool: &SqlitePool, playlist: i64, file: &Path) -> Result<(), AppError> {
    let entries: Vec<m3u::Entry> = entries(pool, playlist)
        .await?
        .into_iter()
        .map(|e| m3u::Entry {
            title: Some(match e.artist {
                Some(artist) => format!("{artist} - {}", e.title),
                None => e.title,
            }),
            path: e.path,
            duration_ms: e.duration_ms,
        })
        .collect();
    let base = file.parent().unwrap_or(Path::new(""));
    std::fs::write(file, m3u::write(&entries, base))
        .map_err(|_| AppError::InvalidInput("The playlist could not be saved there.".into()))
}
