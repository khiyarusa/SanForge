#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--headless-serve") {
        let mut port = 4815u16;
        let mut i = 1;
        while i < args.len() {
            if args[i] == "--port" {
                if let Some(v) = args.get(i + 1).and_then(|v| v.parse().ok()) {
                    port = v;
                }
                i += 1;
            }
            i += 1;
        }
        let dist = sanforge_app_lib::resolve_dist();
        if let Err(e) = sanforge_server::run_blocking(dist, port) {
            eprintln!("sanforge desktop headless serve failed: {e}");
            std::process::exit(1);
        }
        return;
    }
    sanforge_app_lib::run();
}
