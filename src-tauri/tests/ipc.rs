//! Drives the real commands through Tauri's IPC layer, including the
//! permission check against capabilities/default.json. Only the webview is fake.

use asthamusicplayer_lib::playback::player::Command;
use asthamusicplayer_lib::{AppState, register};
use serde_json::{Value, json};
use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
use tauri::webview::InvokeRequest;
use tauri::{Manager, WebviewWindow, WebviewWindowBuilder};

struct Harness {
    app: tauri::App<MockRuntime>,
    dir: tempfile::TempDir,
}

impl Harness {
    async fn new(break_database: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("データ");
        if break_database {
            // A directory where the database file should be.
            std::fs::create_dir_all(data.join("library.db")).unwrap();
        }
        let state = AppState::open(data, dir.path().join("logs")).await;
        let app = register(mock_builder())
            .build(tauri::generate_context!())
            .unwrap();
        app.manage(state);
        Self { app, dir }
    }

    fn window(&self, label: &str) -> WebviewWindow<MockRuntime> {
        self.app.get_webview_window(label).unwrap_or_else(|| {
            WebviewWindowBuilder::new(&self.app, label, Default::default())
                .build()
                .unwrap()
        })
    }

    fn invoke_from(&self, label: &str, cmd: &str, args: Value) -> Result<Value, Value> {
        let url = if cfg!(windows) {
            "http://tauri.localhost"
        } else {
            "tauri://localhost"
        };
        let request = InvokeRequest {
            cmd: cmd.into(),
            callback: tauri::ipc::CallbackFn(0),
            error: tauri::ipc::CallbackFn(1),
            url: if tauri::is_dev() {
                "http://localhost:1420"
            } else {
                url
            }
            .parse()
            .unwrap(),
            body: tauri::ipc::InvokeBody::Json(args),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.to_string(),
        };
        get_ipc_response(&self.window(label), request).map(|body| body.deserialize().unwrap())
    }

    fn invoke(&self, cmd: &str, args: Value) -> Result<Value, Value> {
        self.invoke_from("main", cmd, args)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn japanese_text_survives_ipc_and_sqlite() {
    let h = Harness::new(false).await;
    let samples = json!(["君の記憶", "ﾒﾓﾘｰｽﾞ", "か\u{3099}", "ペルソナ３ リロード"]);
    let result = h.invoke("unicode_roundtrip", json!({ "samples": samples }));
    assert_eq!(result, Ok(samples));
}

#[tokio::test(flavor = "multi_thread")]
async fn settings_round_trip_over_ipc() {
    let h = Harness::new(false).await;
    h.invoke(
        "set_setting",
        json!({ "key": "appearance.accent", "value": "#ec4899" }),
    )
    .unwrap();
    assert_eq!(
        h.invoke("get_settings", json!({})),
        Ok(json!({ "appearance.accent": "#ec4899" }))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn errors_are_structured_and_hide_internals() {
    let h = Harness::new(false).await;
    let error = h
        .invoke(
            "set_setting",
            json!({ "key": "appearance.accent", "value": "nope" }),
        )
        .unwrap_err();
    assert_eq!(error["code"], "invalid_input");
    assert_eq!(
        error["message"],
        "The accent colour must look like #8b5cf6."
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn app_info_and_stats_describe_a_fresh_library() {
    let h = Harness::new(false).await;
    let info = h.invoke("app_info", json!({})).unwrap();
    assert_eq!(info["name"], "AsthaMusicPlayer");
    assert_eq!(info["schemaVersion"], 2);
    assert!(info["dataDir"].as_str().unwrap().ends_with("データ"));
    assert_eq!(
        h.invoke("library_stats", json!({})),
        Ok(json!({ "trackCount": 0, "totalDurationMs": 0 }))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_broken_database_is_reported_without_crashing() {
    let h = Harness::new(true).await;
    let error = h.invoke("get_settings", json!({})).unwrap_err();
    assert_eq!(error["code"], "database");
    assert!(!error["message"].as_str().unwrap().contains("sqlite"));
    assert_eq!(
        h.invoke("app_info", json!({})).unwrap()["schemaVersion"],
        Value::Null
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn other_windows_are_not_allowed_to_call_commands() {
    let h = Harness::new(false).await;
    assert!(
        h.invoke_from("intruder", "get_settings", json!({}))
            .is_err()
    );
}

fn fixture(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_folder_can_be_scanned_listed_and_turned_into_a_playlist() {
    let h = Harness::new(false).await;
    let music = h.dir.path().join("音楽");
    std::fs::create_dir(&music).unwrap();
    std::fs::copy(fixture("tone.flac"), music.join("曲.flac")).unwrap();

    let state = h.app.state::<AppState>();
    state.add_folder(&music).await.unwrap();

    let tracks = h.invoke("list_tracks", json!({})).unwrap();
    assert_eq!(tracks[0]["title"], "残酷な天使のテーゼ ﾃｽﾄ");
    assert_eq!(tracks[0]["fileName"], "曲.flac");
    let key = tracks[0]["artworkKey"].clone();
    assert_eq!(key, Value::Null);
    assert_eq!(
        h.invoke("list_folders", json!({})).unwrap()[0]["trackCount"],
        1
    );
    assert_eq!(
        h.invoke("scan_status", json!({})).unwrap()["running"],
        false
    );

    let id = h
        .invoke("create_playlist", json!({ "name": "お気に入り" }))
        .unwrap();
    let ids = json!([tracks[0]["id"]]);
    h.invoke(
        "add_to_playlist",
        json!({ "playlistId": id, "trackIds": ids }),
    )
    .unwrap();
    let entries = h
        .invoke("playlist_entries", json!({ "playlistId": id }))
        .unwrap();
    assert_eq!(entries[0]["missing"], false);
    assert_eq!(
        h.invoke("list_playlists", json!({})).unwrap()[0]["count"],
        1
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn player_commands_work_without_touching_the_sound_card() {
    let h = Harness::new(false).await;
    let state = h.invoke("player_state", json!({})).unwrap();
    assert_eq!(state["status"], "stopped");
    for request in [
        json!({ "type": "setVolume", "volume": 0.25 }),
        json!({ "type": "setRepeat", "repeat": "all" }),
        json!({ "type": "setShuffle", "shuffle": true }),
        json!({ "type": "playTracks", "ids": [999], "start": 0 }),
        json!({ "type": "seek", "ms": 1000 }),
    ] {
        h.invoke("player_command", json!({ "request": request }))
            .unwrap();
    }
    let state = h.invoke("player_state", json!({})).unwrap();
    assert_eq!(state["volume"], 0.25);
    assert_eq!(state["repeat"], "all");
    assert_eq!(state["shuffle"], true);
    assert_eq!(state["status"], "stopped");
    assert_eq!(h.invoke("player_queue", json!({})).unwrap(), json!([]));
}

#[tokio::test(flavor = "multi_thread")]
async fn volume_and_equaliser_survive_a_restart_and_stay_out_of_settings() {
    let dir = tempfile::tempdir().unwrap();
    let open = || AppState::open(dir.path().join("data"), dir.path().join("logs"));
    let first = open().await;
    let eq = asthamusicplayer_lib::audio::eq::EqSettings {
        enabled: true,
        preamp_db: -3.0,
        ..Default::default()
    };
    first.player_send(Command::SetVolume(0.5)).unwrap();
    first.player_send(Command::SetEq(eq)).unwrap();
    first.save_session().await;
    drop(first);

    let app = register(mock_builder())
        .build(tauri::generate_context!())
        .unwrap();
    app.manage(open().await);
    let h = Harness { app, dir };
    assert_eq!(h.invoke("player_state", json!({})).unwrap()["volume"], 0.5);
    assert_eq!(
        h.invoke("player_eq", json!({})).unwrap()["preampDb"],
        json!(-3.0)
    );
    assert_eq!(h.invoke("get_settings", json!({})), Ok(json!({})));
}

#[tokio::test(flavor = "multi_thread")]
async fn artwork_keys_cannot_name_other_files() {
    let h = Harness::new(false).await;
    for key in ["../library.db", "/etc/passwd", "0000000000000000.png", ""] {
        assert!(
            h.invoke("get_artwork", json!({ "key": key })).is_err(),
            "{key}"
        );
    }
}
