//! Development/headless HTTP bridge binary. The reusable server lives in
//! `sanforge_server::run_blocking` / `spawn_server` so the Tauri desktop shell
//! embeds the exact same Rust core and endpoints.

use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut port: u16 = std::env::var("SANFORGE_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4815);
    let mut dist: PathBuf = std::env::var("SANFORGE_DIST")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("dist"));
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                if let Some(v) = args.get(i + 1).and_then(|v| v.parse().ok()) {
                    port = v;
                }
                i += 1;
            }
            "--dist" => {
                if let Some(v) = args.get(i + 1) {
                    dist = PathBuf::from(v);
                }
                i += 1;
            }
            _ => {}
        }
        i += 1;
    }
    if let Err(e) = sanforge_server::run_blocking(dist, port) {
        eprintln!("sanforge-server failed to start: {e}");
        std::process::exit(1);
    }
}
