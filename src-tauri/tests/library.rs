use asthamusicplayer_lib::database::Database;
use asthamusicplayer_lib::database::repositories::{library, playlists};
use asthamusicplayer_lib::library::m3u;
use asthamusicplayer_lib::library::scanner::{ScanSummary, scan};
use asthamusicplayer_lib::library::text::{normalize, repair_shift_jis};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use tempfile::TempDir;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

struct Rig {
    dir: TempDir,
    db: Database,
    music: PathBuf,
    art: PathBuf,
    folder: library::Folder,
}

impl Rig {
    async fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let music = dir.path().join("音楽");
        std::fs::create_dir(&music).unwrap();
        let db = Database::open(&dir.path().join("library.db"))
            .await
            .unwrap();
        let folder = library::add_folder(db.pool(), &music).await.unwrap();
        let art = dir.path().join("artwork");
        Self {
            dir,
            db,
            music,
            art,
            folder,
        }
    }

    fn add(&self, fixture_name: &str, as_name: &str) -> PathBuf {
        let target = self.music.join(as_name);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(fixture(fixture_name), &target).unwrap();
        target
    }

    async fn scan(&self) -> ScanSummary {
        scan(
            self.db.pool(),
            &self.folder,
            &self.art,
            &AtomicBool::new(false),
            &|_, _| {},
        )
        .await
        .unwrap()
    }

    async fn tracks(&self) -> Vec<library::Track> {
        library::tracks(self.db.pool()).await.unwrap()
    }
}

#[tokio::test]
async fn indexes_every_format_with_its_japanese_tags() {
    let rig = Rig::new().await;
    for ext in ["mp3", "flac", "ogg", "m4a", "wav", "aac"] {
        rig.add(&format!("tone.{ext}"), &format!("アルバム/曲-{ext}.{ext}"));
    }
    std::fs::write(rig.music.join("notes.txt"), "not music").unwrap();

    let summary = rig.scan().await;
    assert_eq!((summary.added, summary.failed.len()), (6, 0));
    let tracks = rig.tracks().await;
    assert_eq!(tracks.len(), 6);
    for track in tracks
        .iter()
        .filter(|t| !matches!(t.codec.as_str(), "WAV" | "AAC"))
    {
        assert_eq!(track.title, "残酷な天使のテーゼ ﾃｽﾄ", "{}", track.file_name);
        assert_eq!(track.artist.as_deref(), Some("宇多田ヒカル"));
        assert_eq!(track.album.as_deref(), Some("初恋"));
        assert_eq!(track.track_number, Some(3));
        assert_eq!(track.year, Some(2018), "{}", track.file_name);
        assert!(track.duration_ms.is_some_and(|d| (950..=1100).contains(&d)));
        assert!(!track.missing);
    }
}

#[tokio::test]
async fn an_untagged_file_is_listed_by_its_name() {
    let rig = Rig::new().await;
    rig.add("untagged.wav", "君の記憶.wav");
    rig.scan().await;
    let track = rig.tracks().await.remove(0);
    assert_eq!(
        (track.title.as_str(), track.codec.as_str()),
        ("君の記憶", "WAV")
    );
    assert_eq!(track.artist, None);
    assert_eq!(track.sample_rate_hz, Some(22_050));
}

#[tokio::test]
async fn rescanning_only_touches_what_changed() {
    let rig = Rig::new().await;
    let keep = rig.add("tone.flac", "keep.flac");
    let change = rig.add("tone.mp3", "change.mp3");
    rig.scan().await;
    library::set_favorite(rig.db.pool(), rig.tracks().await[0].id, true)
        .await
        .unwrap();

    let again = rig.scan().await;
    assert_eq!((again.added, again.updated, again.unchanged), (0, 0, 2));

    std::fs::copy(fixture("tone.wav"), &change).unwrap();
    std::fs::remove_file(&keep).unwrap();
    let third = rig.scan().await;
    assert_eq!((third.updated, third.missing), (1, 1));
    let tracks = rig.tracks().await;
    assert_eq!(tracks.iter().filter(|t| t.missing).count(), 1);
    assert_eq!(tracks.iter().filter(|t| t.favorite).count(), 1);

    rig.add("tone.flac", "keep.flac");
    rig.scan().await;
    assert!(rig.tracks().await.iter().all(|t| !t.missing));
}

#[tokio::test]
async fn an_unplugged_folder_does_not_mark_everything_missing() {
    let rig = Rig::new().await;
    rig.add("tone.flac", "a.flac");
    rig.scan().await;
    std::fs::rename(&rig.music, rig.dir.path().join("elsewhere")).unwrap();
    let summary = rig.scan().await;
    assert!(summary.unavailable);
    assert!(!rig.tracks().await[0].missing);
}

#[tokio::test]
async fn a_cancelled_scan_stops_and_marks_nothing_missing() {
    let rig = Rig::new().await;
    let a = rig.add("tone.flac", "a.flac");
    rig.scan().await;
    std::fs::remove_file(a).unwrap();
    let summary = scan(
        rig.db.pool(),
        &rig.folder,
        &rig.art,
        &AtomicBool::new(true),
        &|_, _| {},
    )
    .await
    .unwrap();
    assert!(summary.cancelled);
    assert!(!rig.tracks().await[0].missing);
}

#[tokio::test]
async fn folder_artwork_is_cached_as_a_small_thumbnail() {
    let rig = Rig::new().await;
    rig.add("tone.flac", "album/a.flac");
    image::RgbImage::from_pixel(1200, 900, image::Rgb([200, 30, 30]))
        .save(rig.music.join("album/Folder.JPG"))
        .unwrap();
    rig.scan().await;
    let key = rig.tracks().await.remove(0).artwork_key.unwrap();
    let thumbnail = image::open(rig.art.join(key)).unwrap();
    assert_eq!((thumbnail.width(), thumbnail.height()), (400, 300));
}

#[tokio::test]
async fn a_broken_picture_is_ignored() {
    let rig = Rig::new().await;
    rig.add("tone.flac", "a.flac");
    std::fs::write(rig.music.join("cover.jpg"), b"not a picture").unwrap();
    rig.scan().await;
    assert_eq!(rig.tracks().await[0].artwork_key, None);
}

#[tokio::test]
async fn search_text_ignores_width_case_and_kana_type() {
    let rig = Rig::new().await;
    rig.add("tone.flac", "ＡＢＣ.flac");
    rig.scan().await;
    let search = rig.tracks().await.remove(0).search;
    for query in ["てすと", "テスト", "ﾃｽﾄ", "abc", "宇多田"] {
        assert!(search.contains(&normalize(query)), "{query}: {search}");
    }
}

#[test]
fn shift_jis_tags_read_as_latin_1_are_recovered() {
    // "残酷な天使" and "テスト" as Shift-JIS bytes read one byte per character.
    for text in ["残酷な天使", "テスト", "宇多田ヒカル - 初恋"] {
        let (bytes, _, _) = encoding_rs::SHIFT_JIS.encode(text);
        let garbled: String = bytes.iter().map(|&b| char::from(b)).collect();
        assert_eq!(repair_shift_jis(&garbled), text);
    }
    for fine in [
        "Beyoncé",
        "Mötley Crüe",
        "Sigur Rós – Ágætis byrjun",
        "Ænima",
        "£¥§",
        "君の記憶",
        "",
    ] {
        assert_eq!(repair_shift_jis(fine), fine);
    }
}

#[tokio::test]
async fn folders_cannot_overlap_and_removing_one_keeps_the_files() {
    let rig = Rig::new().await;
    let file = rig.add("tone.flac", "sub/a.flac");
    rig.scan().await;
    for overlapping in [&rig.music, &rig.music.join("sub"), &rig.dir.path().into()] {
        assert!(
            library::add_folder(rig.db.pool(), overlapping)
                .await
                .is_err()
        );
    }
    assert!(library::add_folder(rig.db.pool(), &file).await.is_err());
    library::remove_folder(rig.db.pool(), rig.folder.id)
        .await
        .unwrap();
    assert!(rig.tracks().await.is_empty());
    assert!(file.is_file());
}

#[tokio::test]
async fn playlists_keep_order_and_survive_missing_files() {
    let rig = Rig::new().await;
    let a = rig.add("tone.flac", "あ.flac");
    rig.add("tone.mp3", "い.mp3");
    rig.scan().await;
    let ids: Vec<i64> = rig.tracks().await.iter().map(|t| t.id).collect();
    let pool = rig.db.pool();

    let list = playlists::create(pool, "  お気に入り  ").await.unwrap();
    assert!(playlists::create(pool, "   ").await.is_err());
    playlists::add_tracks(pool, list, &ids).await.unwrap();
    playlists::add_tracks(pool, list, &ids[..1]).await.unwrap();
    let paths = async || -> Vec<String> {
        playlists::entries(pool, list)
            .await
            .unwrap()
            .into_iter()
            .map(|e| e.path)
            .collect()
    };
    let initial = paths().await;
    assert_eq!(initial.len(), 3);

    playlists::move_entry(pool, list, 2, 0).await.unwrap();
    assert_eq!(
        paths().await,
        [&initial[2], &initial[0], &initial[1]].map(Clone::clone)
    );
    let first = playlists::entries(pool, list).await.unwrap()[0].id;
    playlists::remove_entry(pool, list, first).await.unwrap();
    assert_eq!(paths().await, initial[..2]);

    std::fs::remove_file(&a).unwrap();
    library::remove_folder(pool, rig.folder.id).await.unwrap();
    let entries = playlists::entries(pool, list).await.unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries.iter().filter(|e| e.missing).count(), 1);

    playlists::rename(pool, list, "新しい名前").await.unwrap();
    let all = playlists::all(pool).await.unwrap();
    assert_eq!((all[0].name.as_str(), all[0].count), ("新しい名前", 2));
    playlists::delete(pool, list).await.unwrap();
    assert!(playlists::all(pool).await.unwrap().is_empty());
}

/// The same path written with this system's separator.
fn native(path: &str) -> String {
    path.replace('/', std::path::MAIN_SEPARATOR_STR)
}

#[test]
fn m3u_files_round_trip_japanese_relative_and_absolute_paths() {
    let base = Path::new("/music/lists");
    let entries = [
        m3u::Entry {
            path: native("/music/lists/アニメ/残酷な天使.mp3"),
            title: Some("残酷な天使のテーゼ".into()),
            duration_ms: Some(242_000),
        },
        m3u::Entry {
            path: native("/other/b.flac"),
            title: None,
            duration_ms: None,
        },
    ];
    let text = m3u::write(&entries, base);
    assert!(text.starts_with("#EXTM3U\n"));
    let relative = format!("\n{}\n", native("アニメ/残酷な天使.mp3"));
    assert!(text.contains(&relative), "{text}");
    assert!(text.contains(&format!("\n{}\n", native("/other/b.flac"))));
    assert_eq!(m3u::parse(text.as_bytes(), base), entries);
}

#[test]
fn reads_playlists_written_by_japanese_windows_programs() {
    let (shift_jis, _, _) = encoding_rs::SHIFT_JIS.encode("#EXTM3U\r\n曲\\テスト.mp3\r\n");
    let parsed = m3u::parse(&shift_jis, Path::new("/m"));
    assert_eq!(parsed[0].path, native("/m/曲/テスト.mp3"));
    let with_bom = "\u{feff}#EXTM3U\n#EXTINF:-1,x\nfile:///tmp/a%20b/%E6%9B%B2.mp3\n";
    let parsed = m3u::parse(with_bom.as_bytes(), Path::new("/m"));
    assert_eq!(parsed[0].path, native("/tmp/a b/曲.mp3"));
    assert_eq!(parsed[0].duration_ms, None);
    assert!(m3u::parse(b"http://example.com/stream\n", Path::new("/m")).is_empty());
}

#[cfg(windows)]
#[test]
fn m3u_handles_windows_drive_letters() {
    let base = Path::new(r"C:\Music\lists");
    let entry = |path: &str| m3u::Entry {
        path: path.into(),
        title: None,
        duration_ms: None,
    };
    let entries = [
        entry(r"C:\Music\lists\アニメ\曲.mp3"),
        entry(r"D:\other\b.flac"),
    ];
    let text = m3u::write(&entries, base);
    assert_eq!(text, "#EXTM3U\nアニメ\\曲.mp3\nD:\\other\\b.flac\n");
    assert_eq!(m3u::parse(text.as_bytes(), base), entries);

    let parsed = m3u::parse(
        "file:///C:/Music/%E6%9B%B2.mp3\n../x.mp3\n".as_bytes(),
        base,
    );
    assert_eq!(parsed[0].path, r"C:\Music\曲.mp3");
    assert_eq!(parsed[1].path, r"C:\Music\x.mp3");
}

#[tokio::test]
async fn upgrading_a_version_1_database_keeps_data_and_leaves_a_backup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("library.db");
    {
        // Build the database exactly as version 0.1.0 left it.
        let options = sqlx::sqlite::SqliteConnectOptions::new()
            .filename(&path)
            .create_if_missing(true);
        let pool = sqlx::SqlitePool::connect_with(options).await.unwrap();
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.migrations = migrator
            .migrations
            .iter()
            .filter(|m| m.version == 1)
            .cloned()
            .collect();
        migrator.run(&pool).await.unwrap();
        sqlx::query("INSERT INTO settings VALUES ('appearance.accent', '#10b981')")
            .execute(&pool)
            .await
            .unwrap();
        pool.close().await;
    }

    let db = Database::open(&path).await.unwrap();
    assert_eq!(db.schema_version().await.unwrap(), 2);
    let value: String = sqlx::query_scalar("SELECT value FROM settings")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(value, "#10b981");
    assert!(dir.path().join("library.backup-v1.db").is_file());
}
