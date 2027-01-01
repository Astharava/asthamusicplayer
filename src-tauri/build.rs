const COMMANDS: &[&str] = &[
    "app_info",
    "exit_app",
    "get_settings",
    "library_stats",
    "set_setting",
    "unicode_roundtrip",
];

fn main() {
    // The Windows manifest is embedded by `embed_windows_manifest` instead, so
    // that test executables get it too. Without it they fail to start on
    // Windows with STATUS_ENTRYPOINT_NOT_FOUND.
    let attributes = tauri_build::Attributes::new()
        .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS))
        .windows_attributes(tauri_build::WindowsAttributes::new_without_app_manifest());
    tauri_build::try_build(attributes).expect("failed to run tauri-build");
    embed_windows_manifest();
}

fn embed_windows_manifest() {
    let target = |key: &str| std::env::var(key).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") != "windows" || target("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }
    let manifest =
        std::path::Path::new(&target("CARGO_MANIFEST_DIR")).join("windows-app-manifest.xml");
    println!("cargo:rerun-if-changed={}", manifest.display());
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
}
