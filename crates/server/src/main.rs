//! Development/headless HTTP bridge to the same Rust core that Tauri embeds.
//! Serves the built frontend (dist/) and a small JSON API on 127.0.0.1:4815.

use std::path::PathBuf;
use tiny_http::{Header, Method, Response, Server};

fn main() {
    let port: u16 = std::env::var("SANFORGE_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4815);
    let dist: PathBuf = std::env::var("SANFORGE_DIST")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("dist"));
    let server = Server::http(("127.0.0.1", port)).expect("bind 127.0.0.1");
    println!(
        "sanforge-server http://127.0.0.1:{port} dist={}",
        dist.display()
    );

    for mut request in server.incoming_requests() {
        let url = request.url().split('?').next().unwrap_or("/").to_string();
        if url == "/api/health" {
            let body = sanforge_core::health().to_string();
            let header = Header::from_bytes("Content-Type", "application/json").unwrap();
            let _ = request.respond(Response::from_string(body).with_header(header));
            continue;
        }
        if request.method() == &Method::Post {
            let mut body = String::new();
            let _ = request.as_reader().read_to_string(&mut body);
            let json =
                serde_json::json!({ "ok": false, "error": "not implemented yet" }).to_string();
            let header = Header::from_bytes("Content-Type", "application/json").unwrap();
            let _ = request.respond(
                Response::from_string(json)
                    .with_header(header)
                    .with_status_code(404),
            );
            continue;
        }
        // Static files from dist/
        let rel = if url == "/" { "/index.html" } else { &url };
        let path = dist.join(rel.trim_start_matches('/'));
        let path = if path.is_file() {
            path
        } else {
            dist.join("index.html")
        };
        match std::fs::read(&path) {
            Ok(bytes) => {
                let mime = match path.extension().and_then(|e| e.to_str()) {
                    Some("html") => "text/html; charset=utf-8",
                    Some("js") => "text/javascript; charset=utf-8",
                    Some("css") => "text/css; charset=utf-8",
                    Some("json") => "application/json",
                    Some("woff2") => "font/woff2",
                    Some("png") => "image/png",
                    Some("svg") => "image/svg+xml",
                    _ => "application/octet-stream",
                };
                let header = Header::from_bytes("Content-Type", mime).unwrap();
                let resp = Response::from_data(bytes).with_header(header);
                let _ = request.respond(resp);
            }
            Err(_) => {
                let _ = request.respond(Response::from_string("not found").with_status_code(404));
            }
        }
    }
}
