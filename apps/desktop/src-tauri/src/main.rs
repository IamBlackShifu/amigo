#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // G0 deliberately registers no commands, plugins, sidecars or tool effects.
    assert_eq!(sentinel_policy::POLICY_REVISION, 1);
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("desktop runtime failed");
}
