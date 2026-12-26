//! Tauri 2 desktop shell boundary. All project state and endpoints live in the
//! shared `sanforge-server` / `sanforge-core` Rust crates; the desktop window
//! loads the built Svelte UI and talks to the embedded local HTTP bridge.

use std::path::PathBuf;
use tauri::{WebviewUrl, WebviewWindowBuilder};

/// Finds the built frontend directory for headless/static serving. Tauri's
/// window itself serves the embedded `frontendDist`; this path is only used by
/// the `--headless-serve` smoke mode and the local server fallback.
pub fn resolve_dist() -> PathBuf {
    if let Ok(v) = std::env::var("SANFORGE_DIST") {
        if !v.trim().is_empty() {
            return PathBuf::from(v);
        }
    }
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("dist"));
            candidates.push(dir.join("resources").join("dist"));
            candidates.push(dir.join("..").join("dist"));
            candidates.push(dir.join("..").join("..").join("dist"));
            candidates.push(dir.join("..").join("..").join("..").join("dist"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("dist"));
        candidates.push(cwd.join("..").join("dist"));
    }
    candidates
        .into_iter()
        .find(|p| p.is_dir())
        .unwrap_or_else(|| PathBuf::from("dist"))
}

#[tauri::command]
fn health() -> serde_json::Value {
    sanforge_core::health()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![health])
        .setup(|app| {
            let dist = resolve_dist();
            let requested: u16 = std::env::var("SANFORGE_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0);
            let (port, _server) = sanforge_server::spawn_server(dist, requested)
                .map_err(|e| std::io::Error::other(e.to_string()))?;
            let init = format!(
                "window.__SANFORGE_API_BASE__ = 'http://127.0.0.1:{port}'; window.__SANFORGE_DESKTOP__ = true;"
            );
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("SanForge")
                .inner_size(1440.0, 900.0)
                .min_inner_size(1024.0, 640.0)
                .initialization_script(&init)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running SanForge");
}
