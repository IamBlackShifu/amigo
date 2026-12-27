fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "prepare_chat",
        "run_chat",
        "prepare_chat_v2",
        "run_chat_v2",
        "cancel_chat",
        "set_offline",
        "save_api_key",
        "delete_api_key",
        "memory_request",
        "import_file",
        "list_files",
        "open_file",
        "search_file",
        "delete_file",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("Tauri build configuration failed");
}
