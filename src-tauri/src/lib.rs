//! Tauri 2 shell boundary. All project state lives in `sanforge-core`; the
//! shell only exposes typed IPC commands to the frontend.

#[tauri::command]
fn health() -> serde_json::Value {
    sanforge_core::health()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![health])
        .run(tauri::generate_context!())
        .expect("error while running SanForge");
}
