use asthamusicplayer_lib::database::Database;
use asthamusicplayer_lib::database::repositories::{diagnostics, library, settings};
use asthamusicplayer_lib::errors::AppError;
use tempfile::TempDir;

const JAPANESE: &[&str] = &[
    "アトラスサウンドチーム",
    "ペルソナ３ リロード オリジナル・サウンドトラック",
    "君の記憶",
    "ペルソナ3 Reload - Memories of You",
    "ﾒﾓﾘｰｽﾞ ｵﾌﾞ ﾕｰ",
    "「ＡＳＴＨＡ」！？（１２３）",
    "か\u{3099}き\u{3099}く\u{3099}",
];

async fn open() -> (TempDir, Database) {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::open(&dir.path().join("library.db"))
        .await
        .unwrap();
    (dir, db)
}

async fn insert_folder(db: &Database) -> i64 {
    sqlx::query("INSERT INTO music_folders (path) VALUES ('/music/音楽')")
        .execute(db.pool())
        .await
        .unwrap()
        .last_insert_rowid()
}

async fn insert_track(db: &Database, folder: i64, path: &str, ms: i64) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO tracks (folder_id, path, file_name, file_name_search, duration_ms)
         VALUES (?, ?, 'a', 'a', ?)",
    )
    .bind(folder)
    .bind(path)
    .bind(ms)
    .execute(db.pool())
    .await
    .map(|_| ())
}

#[tokio::test]
async fn creates_the_schema_inside_a_japanese_directory() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("音楽ライブラリ").join("library.db");
    let db = Database::open(&path).await.unwrap();
    assert!(path.is_file());
    assert_eq!(db.schema_version().await.unwrap(), 2);
}

#[tokio::test]
async fn reopening_keeps_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("library.db");
    let first = Database::open(&path).await.unwrap();
    settings::set(first.pool(), "appearance.accent", "#10b981")
        .await
        .unwrap();
    first.pool().close().await;

    let second = Database::open(&path).await.unwrap();
    let all = settings::get_all(second.pool()).await.unwrap();
    assert_eq!(all["appearance.accent"], "#10b981");
    assert_eq!(second.schema_version().await.unwrap(), 2);
}

#[tokio::test]
async fn enforces_foreign_keys() {
    let (_dir, db) = open().await;
    assert!(insert_track(&db, 999, "/x.flac", 1).await.is_err());
}

#[tokio::test]
async fn rejects_a_duplicate_track_path() {
    let (_dir, db) = open().await;
    let folder = insert_folder(&db).await;
    insert_track(&db, folder, "/music/曲.flac", 1)
        .await
        .unwrap();
    assert!(
        insert_track(&db, folder, "/music/曲.flac", 1)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn stores_japanese_text_byte_for_byte() {
    let (_dir, db) = open().await;
    for name in JAPANESE {
        sqlx::query("INSERT INTO artists (name, name_search) VALUES (?, 'x')")
            .bind(*name)
            .execute(db.pool())
            .await
            .unwrap();
    }
    let stored: Vec<(Vec<u8>,)> =
        sqlx::query_as("SELECT CAST(name AS BLOB) FROM artists ORDER BY id")
            .fetch_all(db.pool())
            .await
            .unwrap();
    let expected: Vec<&[u8]> = JAPANESE.iter().map(|s| s.as_bytes()).collect();
    assert_eq!(
        stored.iter().map(|r| r.0.as_slice()).collect::<Vec<_>>(),
        expected
    );
}

#[tokio::test]
async fn library_stats_reflect_indexed_tracks() {
    let (_dir, db) = open().await;
    let empty = library::stats(db.pool()).await.unwrap();
    assert_eq!((empty.track_count, empty.total_duration_ms), (0, 0));

    let folder = insert_folder(&db).await;
    insert_track(&db, folder, "/a", 1000).await.unwrap();
    insert_track(&db, folder, "/b", 2500).await.unwrap();
    let two = library::stats(db.pool()).await.unwrap();
    assert_eq!((two.track_count, two.total_duration_ms), (2, 3500));
}

#[tokio::test]
async fn a_setting_can_be_overwritten() {
    let (_dir, db) = open().await;
    settings::set(db.pool(), "layout.queueVisible", "false")
        .await
        .unwrap();
    settings::set(db.pool(), "layout.queueVisible", "true")
        .await
        .unwrap();
    let all = settings::get_all(db.pool()).await.unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all["layout.queueVisible"], "true");
}

#[tokio::test]
async fn invalid_settings_are_rejected_and_not_stored() {
    let (_dir, db) = open().await;
    for (key, value) in [
        ("appearance.accent", "red"),
        ("appearance.accent", "#12345"),
        ("appearance.accent", "#gggggg"),
        ("appearance.accent", "#ああ"),
        ("layout.queueVisible", "yes"),
        ("unknown.key", "true"),
    ] {
        let result = settings::set(db.pool(), key, value).await;
        assert!(
            matches!(result, Err(AppError::InvalidInput(_))),
            "{key}={value}"
        );
    }
    assert!(settings::get_all(db.pool()).await.unwrap().is_empty());
}

#[tokio::test]
async fn unicode_round_trip_is_exact_and_repeatable() {
    let (_dir, db) = open().await;
    let samples: Vec<String> = JAPANESE.iter().map(ToString::to_string).collect();
    for _ in 0..2 {
        assert_eq!(
            diagnostics::unicode_roundtrip(db.pool(), &samples)
                .await
                .unwrap(),
            samples
        );
    }
}

#[tokio::test]
async fn unicode_round_trip_limits_its_input() {
    let (_dir, db) = open().await;
    for samples in [vec![String::new(); 101], vec!["あ".repeat(2000)]] {
        let result = diagnostics::unicode_roundtrip(db.pool(), &samples).await;
        assert!(matches!(result, Err(AppError::InvalidInput(_))));
    }
}

#[tokio::test]
async fn an_unusable_database_path_is_an_error_not_a_panic() {
    let dir = tempfile::tempdir().unwrap();
    let result = Database::open(dir.path()).await;
    assert!(matches!(result, Err(AppError::Database(_))));
}
