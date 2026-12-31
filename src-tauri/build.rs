/// Every command the frontend may call. Each gets an `allow-*` permission that
/// capabilities/default.json must grant explicitly.
const COMMANDS: &[&str] = &[
    "app_info",
    "exit_app",
    "get_settings",
    "library_stats",
    "set_setting",
    "unicode_roundtrip",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    .expect("failed to run tauri-build");
}
