fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "prepare_chat",
        "run_chat",
        "cancel_chat",
        "set_offline",
        "save_api_key",
        "delete_api_key",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("Tauri build configuration failed");
}
