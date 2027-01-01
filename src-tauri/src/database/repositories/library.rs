use crate::errors::AppError;
use crate::library::metadata::Metadata;
use crate::library::text::normalize;
use crate::playback::queue::QueueItem;
use sqlx::{Row, SqlitePool};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStats {
    pub track_count: i64,
    pub total_duration_ms: i64,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub id: i64,
    pub path: String,
    pub track_count: i64,
}

/// What identifies an unchanged file without reading it.
#[derive(Debug, Clone, Copy)]
pub struct Stamp {
    pub size: i64,
    pub modified: i64,
}

impl Stamp {
    pub fn same_file(&self, other: &Self) -> bool {
        self.size == other.size && self.modified == other.modified
    }
}

#[derive(Debug)]
pub struct NewTrack {
    pub path: String,
    pub file_name: String,
    pub codec: String,
    pub stamp: Stamp,
    pub artwork_key: Option<String>,
    pub metadata: Metadata,
}

/// A library row as the interface shows it.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: i64,
    pub path: String,
    pub file_name: String,
    /// The tag, or the file name when there is none.
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub year: Option<i64>,
    pub track_number: Option<i64>,
    pub disc_number: Option<i64>,
    pub duration_ms: Option<i64>,
    pub codec: String,
    pub bitrate_kbps: Option<i64>,
    pub sample_rate_hz: Option<i64>,
    pub channels: Option<i64>,
    pub file_size: i64,
    pub added_at: i64,
    pub missing: bool,
    pub favorite: bool,
    pub artwork_key: Option<String>,
    /// Normalised text to match searches against.
    pub search: String,
}

const SELECT_TRACKS: &str = "
    SELECT t.id, t.path, t.file_name, t.title, ar.name AS artist, al.title AS album,
           aa.name AS album_artist, t.genre, t.year, t.track_number, t.disc_number,
           t.duration_ms, t.codec, t.bitrate_kbps, t.sample_rate_hz, t.channels,
           t.file_size, t.added_at, t.missing, t.favorite, t.artwork_key
    FROM tracks t
    LEFT JOIN artists ar ON ar.id = t.artist_id
    LEFT JOIN albums al ON al.id = t.album_id
    LEFT JOIN artists aa ON aa.id = al.album_artist_id";

fn stem(file_name: &str) -> String {
    Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(file_name)
        .to_string()
}

fn track(row: &sqlx::sqlite::SqliteRow) -> Result<Track, sqlx::Error> {
    let file_name: String = row.try_get("file_name")?;
    let title: Option<String> = row.try_get("title")?;
    let mut track = Track {
        id: row.try_get("id")?,
        path: row.try_get("path")?,
        title: title.unwrap_or_else(|| stem(&file_name)),
        file_name,
        artist: row.try_get("artist")?,
        album: row.try_get("album")?,
        album_artist: row.try_get("album_artist")?,
        genre: row.try_get("genre")?,
        year: row.try_get("year")?,
        track_number: row.try_get("track_number")?,
        disc_number: row.try_get("disc_number")?,
        duration_ms: row.try_get("duration_ms")?,
        codec: row
            .try_get::<Option<String>, _>("codec")?
            .unwrap_or_default(),
        bitrate_kbps: row.try_get("bitrate_kbps")?,
        sample_rate_hz: row.try_get("sample_rate_hz")?,
        channels: row.try_get("channels")?,
        file_size: row
            .try_get::<Option<i64>, _>("file_size")?
            .unwrap_or_default(),
        added_at: row.try_get("added_at")?,
        missing: row.try_get("missing")?,
        favorite: row.try_get("favorite")?,
        artwork_key: row.try_get("artwork_key")?,
        search: String::new(),
    };
    let fields = [
        Some(track.title.as_str()),
        track.artist.as_deref(),
        track.album.as_deref(),
        track.album_artist.as_deref(),
        Some(track.file_name.as_str()),
    ];
    // Separated so that a query cannot match across two fields.
    track.search = normalize(&fields.into_iter().flatten().collect::<Vec<_>>().join("\n"));
    Ok(track)
}

pub async fn tracks(pool: &SqlitePool) -> Result<Vec<Track>, AppError> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "{SELECT_TRACKS} ORDER BY t.path"
    )))
    .fetch_all(pool)
    .await?;
    Ok(rows.iter().map(track).collect::<Result<_, _>>()?)
}

/// Queue items for the given tracks, in the order asked for. Unknown ids are
/// left out.
pub async fn queue_items(pool: &SqlitePool, ids: &[i64]) -> Result<Vec<QueueItem>, AppError> {
    let query = format!("{SELECT_TRACKS} WHERE t.id = ?");
    let mut items = Vec::with_capacity(ids.len());
    let mut connection = pool.acquire().await?;
    for id in ids {
        let row = sqlx::query(sqlx::AssertSqlSafe(query.as_str()))
            .bind(id)
            .fetch_optional(&mut *connection)
            .await?;
        if let Some(row) = row {
            let track = track(&row)?;
            items.push(QueueItem {
                track_id: Some(track.id),
                path: track.path,
                title: track.title,
                artist: track.artist,
                album: track.album,
                duration_ms: track.duration_ms.and_then(|d| u64::try_from(d).ok()),
            });
        }
    }
    Ok(items)
}

pub async fn set_favorite(pool: &SqlitePool, id: i64, favorite: bool) -> Result<(), AppError> {
    sqlx::query("UPDATE tracks SET favorite = ? WHERE id = ?")
        .bind(favorite)
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn folders(pool: &SqlitePool) -> Result<Vec<Folder>, AppError> {
    let rows: Vec<(i64, String, i64)> = sqlx::query_as(
        "SELECT f.id, f.path, COUNT(t.id) FROM music_folders f
         LEFT JOIN tracks t ON t.folder_id = f.id AND t.missing = 0
         GROUP BY f.id ORDER BY f.path",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, path, track_count)| Folder {
            id,
            path,
            track_count,
        })
        .collect())
}

pub async fn add_folder(pool: &SqlitePool, path: &Path) -> Result<Folder, AppError> {
    let refuse = |message: &str| Err(AppError::InvalidInput(message.into()));
    let Some(text) = path.to_str() else {
        return refuse("That folder's name is not valid Unicode, so it cannot be stored.");
    };
    if !path.is_absolute() || !path.is_dir() {
        return refuse("That folder does not exist.");
    }
    for folder in folders(pool).await? {
        let other = Path::new(&folder.path);
        if path.starts_with(other) || other.starts_with(path) {
            return refuse(
                "That folder overlaps one already in the library. Remove the other one first.",
            );
        }
    }
    let id = sqlx::query("INSERT INTO music_folders (path) VALUES (?)")
        .bind(text)
        .execute(pool)
        .await?
        .last_insert_rowid();
    Ok(Folder {
        id,
        path: text.to_string(),
        track_count: 0,
    })
}

/// Forgets a folder and its tracks. The files are not touched.
pub async fn remove_folder(pool: &SqlitePool, id: i64) -> Result<(), AppError> {
    sqlx::query("DELETE FROM music_folders WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    remove_orphans(pool).await
}

pub async fn stamps(pool: &SqlitePool, folder: i64) -> Result<HashMap<String, Stamp>, AppError> {
    let rows: Vec<(String, Option<i64>, Option<i64>)> =
        sqlx::query_as("SELECT path, file_size, modified_at FROM tracks WHERE folder_id = ?")
            .bind(folder)
            .fetch_all(pool)
            .await?;
    Ok(rows
        .into_iter()
        .map(|(path, size, modified)| {
            let stamp = Stamp {
                size: size.unwrap_or(-1),
                modified: modified.unwrap_or(-1),
            };
            (path, stamp)
        })
        .collect())
}

pub async fn upsert(pool: &SqlitePool, folder: i64, tracks: &[NewTrack]) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    for new in tracks {
        let m = &new.metadata;
        let artist = match &m.artist {
            Some(name) => Some(artist_id(&mut tx, name).await?),
            None => None,
        };
        let album = match &m.album {
            Some(title) => {
                let album_artist = match m.album_artist.as_ref().or(m.artist.as_ref()) {
                    Some(name) => Some(artist_id(&mut tx, name).await?),
                    None => None,
                };
                sqlx::query(
                    "INSERT OR IGNORE INTO albums (title, title_search, album_artist_id)
                     VALUES (?, ?, ?)",
                )
                .bind(title)
                .bind(normalize(title))
                .bind(album_artist)
                .execute(&mut *tx)
                .await?;
                Some(
                    sqlx::query_scalar::<_, i64>(
                        "SELECT id FROM albums
                         WHERE title = ? AND ifnull(album_artist_id, 0) = ifnull(?, 0)",
                    )
                    .bind(title)
                    .bind(album_artist)
                    .fetch_one(&mut *tx)
                    .await?,
                )
            }
            None => None,
        };
        sqlx::query(
            "INSERT INTO tracks (folder_id, path, file_name, file_name_search, title,
                 title_search, artist_id, album_id, genre, year, track_number, disc_number,
                 duration_ms, codec, bitrate_kbps, sample_rate_hz, channels, file_size,
                 modified_at, artwork_key, added_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, unixepoch())
             ON CONFLICT (path) DO UPDATE SET
                 folder_id = excluded.folder_id, title = excluded.title,
                 title_search = excluded.title_search, artist_id = excluded.artist_id,
                 album_id = excluded.album_id, genre = excluded.genre, year = excluded.year,
                 track_number = excluded.track_number, disc_number = excluded.disc_number,
                 duration_ms = excluded.duration_ms, codec = excluded.codec,
                 bitrate_kbps = excluded.bitrate_kbps,
                 sample_rate_hz = excluded.sample_rate_hz, channels = excluded.channels,
                 file_size = excluded.file_size, modified_at = excluded.modified_at,
                 artwork_key = excluded.artwork_key, missing = 0",
        )
        .bind(folder)
        .bind(&new.path)
        .bind(&new.file_name)
        .bind(normalize(&new.file_name))
        .bind(&m.title)
        .bind(m.title.as_deref().map(normalize))
        .bind(artist)
        .bind(album)
        .bind(&m.genre)
        .bind(m.year)
        .bind(m.track_number)
        .bind(m.disc_number)
        .bind(m.duration_ms)
        .bind(&new.codec)
        .bind(m.bitrate_kbps)
        .bind(m.sample_rate_hz)
        .bind(m.channels)
        .bind(new.stamp.size)
        .bind(new.stamp.modified)
        .bind(&new.artwork_key)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(())
}

async fn artist_id(
    connection: &mut sqlx::SqliteConnection,
    name: &str,
) -> Result<i64, sqlx::Error> {
    sqlx::query("INSERT OR IGNORE INTO artists (name, name_search) VALUES (?, ?)")
        .bind(name)
        .bind(normalize(name))
        .execute(&mut *connection)
        .await?;
    sqlx::query_scalar("SELECT id FROM artists WHERE name = ?")
        .bind(name)
        .fetch_one(connection)
        .await
}

pub async fn set_missing(
    pool: &SqlitePool,
    paths: &[String],
    missing: bool,
) -> Result<(), AppError> {
    let mut tx = pool.begin().await?;
    for path in paths {
        sqlx::query("UPDATE tracks SET missing = ? WHERE path = ?")
            .bind(missing)
            .bind(path)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

/// Drops albums and artists no track refers to any more.
pub async fn remove_orphans(pool: &SqlitePool) -> Result<(), AppError> {
    sqlx::query(
        "DELETE FROM albums WHERE id NOT IN
             (SELECT album_id FROM tracks WHERE album_id IS NOT NULL)",
    )
    .execute(pool)
    .await?;
    sqlx::query(
        "DELETE FROM artists WHERE id NOT IN
             (SELECT artist_id FROM tracks WHERE artist_id IS NOT NULL)
         AND id NOT IN
             (SELECT album_artist_id FROM albums WHERE album_artist_id IS NOT NULL)",
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn stats(pool: &SqlitePool) -> Result<LibraryStats, AppError> {
    let (track_count, total_duration_ms) = sqlx::query_as(
        "SELECT COUNT(*), COALESCE(SUM(duration_ms), 0) FROM tracks WHERE missing = 0",
    )
    .fetch_one(pool)
    .await?;
    Ok(LibraryStats {
        track_count,
        total_duration_ms,
    })
}

pub async fn record_play(pool: &SqlitePool, path: &str) -> Result<(), AppError> {
    sqlx::query("INSERT INTO play_history (path) VALUES (?)")
        .bind(path)
        .execute(pool)
        .await?;
    // Enough for "recently played" without growing for ever.
    sqlx::query("DELETE FROM play_history WHERE id <= (SELECT MAX(id) FROM play_history) - 2000")
        .execute(pool)
        .await?;
    Ok(())
}

/// Ids of library tracks, most recently played first.
pub async fn recently_played(pool: &SqlitePool, limit: i64) -> Result<Vec<i64>, AppError> {
    Ok(sqlx::query_scalar(
        "SELECT t.id FROM play_history h JOIN tracks t ON t.path = h.path
         GROUP BY t.id ORDER BY MAX(h.id) DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await?)
}
