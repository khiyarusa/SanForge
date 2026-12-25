//! Development/headless HTTP bridge to the same Rust core that Tauri embeds.
//! Serves the built frontend (dist/) and a small JSON API on 127.0.0.1:4815.
//! Stage 01: transaction/undo/redo/state endpoints backed by CommandBus.

use sanforge_core::{sanforge_health, CommandBus, Ir, Transaction};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Request, Response, Server};

fn json_header() -> Header {
    Header::from_bytes("Content-Type", "application/json; charset=utf-8").unwrap()
}

fn respond_json(request: Request, status: u16, body: String) {
    let resp = Response::from_string(body)
        .with_header(json_header())
        .with_status_code(status);
    let _ = request.respond(resp);
}

fn state_json(bus: &CommandBus) -> String {
    serde_json::to_string(&bus.snapshot()).unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
}

fn read_body(request: &mut Request) -> String {
    let mut body = String::new();
    let _ = request.as_reader().read_to_string(&mut body);
    body
}

fn main() {
    let port: u16 = std::env::var("SANFORGE_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4815);
    let dist: PathBuf = std::env::var("SANFORGE_DIST")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("dist"));
    let bus = Arc::new(Mutex::new(CommandBus::new(Ir::new("پروژهٔ بدون نام"))));
    let server = Server::http(("127.0.0.1", port)).expect("bind 127.0.0.1");
    println!(
        "sanforge-server http://127.0.0.1:{port} dist={}",
        dist.display()
    );

    for mut request in server.incoming_requests() {
        let url = request.url().split('?').next().unwrap_or("/").to_string();
        let method = request.method().clone();

        if method == Method::Get && url == "/api/health" {
            respond_json(request, 200, sanforge_health().to_string());
            continue;
        }
        if method == Method::Get && url == "/api/state" {
            let bus = bus.lock().unwrap();
            respond_json(request, 200, state_json(&bus));
            continue;
        }
        if method == Method::Post && url == "/api/transaction" {
            let body = read_body(&mut request);
            match serde_json::from_str::<Transaction>(&body) {
                Err(e) => respond_json(
                    request,
                    400,
                    serde_json::json!({"ok": false, "error": format!("بدنهٔ درخواست خراب است: {e}")})
                        .to_string(),
                ),
                Ok(tx) => {
                    let mut bus = bus.lock().unwrap();
                    match bus.execute(tx) {
                        Ok(changes) => {
                            let out = serde_json::json!({
                                "ok": true,
                                "changes": changes,
                                "state": bus.snapshot(),
                            });
                            respond_json(request, 200, out.to_string());
                        }
                        Err(issues) => {
                            let out = serde_json::json!({"ok": false, "issues": issues});
                            respond_json(request, 422, out.to_string());
                        }
                    }
                }
            }
            continue;
        }
        if method == Method::Post && (url == "/api/undo" || url == "/api/redo") {
            let mut bus = bus.lock().unwrap();
            let result = if url == "/api/undo" {
                bus.undo()
            } else {
                bus.redo()
            };
            match result {
                Ok(Some(changes)) => {
                    let out = serde_json::json!({
                        "ok": true,
                        "changes": changes,
                        "state": bus.snapshot(),
                    });
                    respond_json(request, 200, out.to_string());
                }
                Ok(None) => {
                    let out = serde_json::json!({
                        "ok": false,
                        "error": "چیزی برای برگشت نیست.",
                        "state": bus.snapshot(),
                    });
                    respond_json(request, 200, out.to_string());
                }
                Err(issues) => {
                    let out = serde_json::json!({"ok": false, "issues": issues});
                    respond_json(request, 422, out.to_string());
                }
            }
            continue;
        }
        if method == Method::Post {
            respond_json(
                request,
                404,
                serde_json::json!({"ok": false, "error": "not found"}).to_string(),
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
