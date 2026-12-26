//! Development/headless HTTP bridge to the same Rust core that Tauri embeds.
//! Serves the built frontend (dist/) and a JSON API on 127.0.0.1:4815.

use sanforge_core::boot::boot_test;
use sanforge_core::codegen::{self, ExportOptions};
use sanforge_core::helpers::{self, AlignMode, Axis};
use sanforge_core::mapdata::{self, Catalog};
use sanforge_core::realgta::{self, TextureLoadError};
use sanforge_core::realmap;
use sanforge_core::{sanforge_health, CommandBus, Ir, Target, Transaction};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Request, Response, Server};
use uuid::Uuid;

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

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                    out.push(h * 16 + l);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn texture_cache_dir() -> PathBuf {
    if let Ok(value) = std::env::var("SANFORGE_TEXTURE_CACHE") {
        if !value.trim().is_empty() {
            return PathBuf::from(value);
        }
    }
    if let Ok(value) = std::env::var("XDG_CACHE_HOME") {
        if !value.trim().is_empty() {
            return PathBuf::from(value).join("sanforge/textures");
        }
    }
    if let Ok(value) = std::env::var("HOME") {
        if !value.trim().is_empty() {
            return PathBuf::from(value).join(".cache/sanforge/textures");
        }
    }
    if let Ok(value) = std::env::var("LOCALAPPDATA") {
        if !value.trim().is_empty() {
            return PathBuf::from(value).join("SanForge/texture-cache");
        }
    }
    std::env::temp_dir().join("sanforge-textures")
}

fn texture_header(name: &str, value: String) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).unwrap()
}

fn query_param(raw_url: &str, key: &str) -> Option<String> {
    let (_, query) = raw_url.split_once('?')?;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if percent_decode(k) == key {
            return Some(percent_decode(v));
        }
    }
    None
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
    let catalog = Arc::new(Mutex::new(Catalog::open().expect("open catalog")));
    let server = Server::http(("127.0.0.1", port)).expect("bind 127.0.0.1");
    println!(
        "sanforge-server http://127.0.0.1:{port} dist={}",
        dist.display()
    );

    for mut request in server.incoming_requests() {
        let raw_url = request.url().to_string();
        let url = raw_url.split('?').next().unwrap_or("/").to_string();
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
        if method == Method::Get && url == "/api/map/height" {
            let x = query_param(&raw_url, "x").and_then(|v| v.parse::<f32>().ok());
            let y = query_param(&raw_url, "y").and_then(|v| v.parse::<f32>().ok());
            let out = match (x, y) {
                (Some(x), Some(y)) => match mapdata::height_at(x, y) {
                    Some(z) => serde_json::json!({"ok": true, "x": x, "y": y, "z": z}),
                    None => serde_json::json!({"ok": false, "error": "مختصات بیرون نقشه‌ست."}),
                },
                _ => serde_json::json!({"ok": false, "error": "x و y لازمه."}),
            };
            let status = if out["ok"] == true { 200 } else { 400 };
            respond_json(request, status, out.to_string());
            continue;
        }
        if method == Method::Get && url == "/api/templates" {
            let list: Vec<serde_json::Value> = sanforge_core::templates::catalog()
                .into_iter()
                .map(|t| {
                    serde_json::json!({
                        "id": t.id,
                        "name_fa": t.name_fa,
                        "category_fa": t.category_fa,
                        "description_fa": t.description_fa,
                        "steps_fa": t.steps_fa,
                    })
                })
                .collect();
            respond_json(
                request,
                200,
                serde_json::json!({"ok": true, "templates": list}).to_string(),
            );
            continue;
        }
        if method == Method::Post && url == "/api/templates/apply" {
            let body = read_body(&mut request);
            let parsed = serde_json::from_str::<serde_json::Value>(&body).unwrap_or_default();
            let id = parsed
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if id.is_empty() {
                respond_json(
                    request,
                    400,
                    serde_json::json!({"ok": false, "error": "شناسهٔ قالب لازمه."}).to_string(),
                );
                continue;
            }
            let mut bus = bus.lock().unwrap();
            match sanforge_core::templates::apply_template(bus.ir(), id) {
                Ok(commands) => {
                    if commands.is_empty() {
                        let out = serde_json::json!({"ok": true, "state": bus.snapshot(), "applied": false});
                        respond_json(request, 200, out.to_string());
                        continue;
                    }
                    let name = sanforge_core::templates::catalog()
                        .into_iter()
                        .find(|t| t.id == id)
                        .map(|t| t.name_fa)
                        .unwrap_or(id);
                    match bus.execute(Transaction::human(format!("اعمال قالب «{name}»"), commands))
                    {
                        Ok(changes) => {
                            let out = serde_json::json!({
                                "ok": true,
                                "applied": true,
                                "changes": changes,
                                "state": bus.snapshot(),
                            });
                            respond_json(request, 200, out.to_string());
                        }
                        Err(issues) => {
                            respond_json(
                                request,
                                422,
                                serde_json::json!({"ok": false, "issues": issues}).to_string(),
                            );
                        }
                    }
                }
                Err(issues) => {
                    respond_json(
                        request,
                        422,
                        serde_json::json!({"ok": false, "issues": issues}).to_string(),
                    );
                }
            }
            continue;
        }
        if method == Method::Post
            && (url == "/api/logic/parse"
                || url == "/api/logic/render"
                || url == "/api/logic/blocks")
        {
            let body = read_body(&mut request);
            let parsed = serde_json::from_str::<serde_json::Value>(&body).unwrap_or_default();
            if url == "/api/logic/parse" {
                let sentence = parsed
                    .get("sentence")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let id = parsed
                    .get("id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok())
                    .unwrap_or_else(Uuid::new_v4);
                let name = parsed
                    .get("name_fa")
                    .and_then(|v| v.as_str())
                    .unwrap_or("قانون فارسی");
                match sanforge_core::logic::parse_sentence(sentence, id, name, true) {
                    Ok(rule) => {
                        let blocks = sanforge_core::logic::rule_to_blocks(&rule);
                        let out = serde_json::json!({
                            "ok": true,
                            "rule": rule,
                            "blocks": blocks,
                            "sentence": sanforge_core::logic::render_sentence(&rule),
                        });
                        respond_json(request, 200, out.to_string());
                    }
                    Err(e) => {
                        respond_json(
                            request,
                            422,
                            serde_json::json!({"ok": false, "error": e}).to_string(),
                        );
                    }
                }
            } else if url == "/api/logic/render" {
                let rule: sanforge_core::systems::LogicRule =
                    match serde_json::from_value(parsed.get("rule").cloned().unwrap_or_default()) {
                        Ok(r) => r,
                        Err(e) => {
                            respond_json(
                                request,
                                400,
                                serde_json::json!({"ok": false, "error": e.to_string()})
                                    .to_string(),
                            );
                            continue;
                        }
                    };
                let out = serde_json::json!({
                    "ok": true,
                    "sentence": sanforge_core::logic::render_sentence(&rule),
                    "blocks": sanforge_core::logic::rule_to_blocks(&rule),
                });
                respond_json(request, 200, out.to_string());
            } else {
                let base: sanforge_core::systems::LogicRule =
                    serde_json::from_value(parsed.get("base").cloned().unwrap_or_default())
                        .unwrap_or_default();
                let blocks: Vec<sanforge_core::systems::LogicBlock> =
                    serde_json::from_value(parsed.get("blocks").cloned().unwrap_or_default())
                        .unwrap_or_default();
                match sanforge_core::logic::blocks_to_rule(&blocks, &base) {
                    Ok(rule) => {
                        let out = serde_json::json!({
                            "ok": true,
                            "rule": rule,
                            "sentence": sanforge_core::logic::render_sentence(&rule),
                        });
                        respond_json(request, 200, out.to_string());
                    }
                    Err(e) => {
                        respond_json(
                            request,
                            422,
                            serde_json::json!({"ok": false, "error": e}).to_string(),
                        );
                    }
                }
            }
            continue;
        }
        if method == Method::Get && url == "/api/codegen/preview" {
            let target = match query_param(&raw_url, "target").as_deref() {
                Some("classic") => Target::Classic,
                _ => Target::OpenMp,
            };
            let bus = bus.lock().unwrap();
            match codegen::generate(bus.ir(), &ExportOptions::with_target(target)) {
                Ok(pkg) => {
                    let main = pkg
                        .files
                        .iter()
                        .find(|f| f.path.ends_with(".pwn"))
                        .map(|f| f.content.clone())
                        .unwrap_or_default();
                    let out = serde_json::json!({
                        "ok": true,
                        "target": if target == Target::OpenMp { "openmp" } else { "classic" },
                        "gamemode": pkg.gamemode_slug,
                        "content": main,
                    });
                    respond_json(request, 200, out.to_string());
                }
                Err(issues) => {
                    respond_json(
                        request,
                        200,
                        serde_json::json!({"ok": false, "issues": issues}).to_string(),
                    );
                }
            }
            continue;
        }
        if method == Method::Get && url == "/api/validation" {
            let bus = bus.lock().unwrap();
            let issues = bus.ir().validate();
            let out = serde_json::json!({"ok": issues.is_empty(), "issues": issues});
            respond_json(request, 200, out.to_string());
            continue;
        }
        if method == Method::Get && url == "/api/economy/simulate" {
            let players = query_param(&raw_url, "players")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(10)
                .clamp(1, 1000);
            let bus = bus.lock().unwrap();
            let sim = bus
                .ir()
                .systems
                .economy
                .simulate(&bus.ir().systems, players);
            respond_json(
                request,
                200,
                serde_json::to_string(&sim).unwrap_or_else(|_| "{}".into()),
            );
            continue;
        }
        if method == Method::Get && url == "/api/catalog/counts" {
            let cat = catalog.lock().unwrap();
            match cat.counts() {
                Ok(c) => respond_json(request, 200, serde_json::to_string(&c).unwrap()),
                Err(e) => respond_json(request, 500, serde_json::json!({"error": e}).to_string()),
            }
            continue;
        }
        if method == Method::Get && url == "/api/catalog/search" {
            let q = query_param(&raw_url, "q").unwrap_or_default();
            let kind = query_param(&raw_url, "kind").unwrap_or_default();
            let limit = query_param(&raw_url, "limit")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(24);
            let cat = catalog.lock().unwrap();
            match cat.search(&q, &kind, limit) {
                Ok(hits) => respond_json(
                    request,
                    200,
                    serde_json::to_string(&hits).unwrap_or_else(|_| "[]".into()),
                ),
                Err(e) => respond_json(request, 500, serde_json::json!({"error": e}).to_string()),
            }
            continue;
        }
        if method == Method::Get && url == "/api/catalog/categories" {
            let cat = catalog.lock().unwrap();
            match cat.categories_json() {
                Ok(body) => respond_json(request, 200, body),
                Err(e) => respond_json(request, 500, serde_json::json!({"error": e}).to_string()),
            }
            continue;
        }
        if method == Method::Get && url == "/api/helpers/spacing" {
            let min = query_param(&raw_url, "min")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(2.0);
            let ids: Vec<Uuid> = query_param(&raw_url, "ids")
                .unwrap_or_default()
                .split(',')
                .filter_map(|s| Uuid::parse_str(s.trim()).ok())
                .collect();
            let bus = bus.lock().unwrap();
            let warnings = if ids.is_empty() {
                let all: Vec<Uuid> = bus.ir().nodes.keys().copied().collect();
                helpers::spacing_warnings(bus.ir(), &all, min)
            } else {
                helpers::spacing_warnings(bus.ir(), &ids, min)
            };
            let out = serde_json::json!({"ok": true, "warnings": warnings});
            respond_json(request, 200, out.to_string());
            continue;
        }
        if method == Method::Post
            && (url == "/api/helpers/array"
                || url == "/api/helpers/align"
                || url == "/api/helpers/distribute")
        {
            let body = read_body(&mut request);
            let parsed = match serde_json::from_str::<serde_json::Value>(&body) {
                Ok(v) => v,
                Err(e) => {
                    respond_json(
                        request,
                        400,
                        serde_json::json!({"ok": false, "error": format!("بدنهٔ درخواست خراب است: {e}")})
                            .to_string(),
                    );
                    continue;
                }
            };
            let mut bus = bus.lock().unwrap();
            let result: Result<Vec<sanforge_core::Command>, Vec<sanforge_core::Issue>> =
                if url == "/api/helpers/array" {
                    let source = parsed
                        .get("source")
                        .and_then(|v| v.as_str())
                        .and_then(|s| Uuid::parse_str(s).ok());
                    let count = parsed
                        .get("count")
                        .and_then(|v| v.as_u64())
                        .map(|v| v.clamp(1, 64) as usize)
                        .unwrap_or(4);
                    let off = parsed.get("offset");
                    let offset = sanforge_core::Vec3::new(
                        off.and_then(|o| o.get("x"))
                            .and_then(|v| v.as_f64())
                            .unwrap_or(5.0) as f32,
                        off.and_then(|o| o.get("y"))
                            .and_then(|v| v.as_f64())
                            .unwrap_or(0.0) as f32,
                        off.and_then(|o| o.get("z"))
                            .and_then(|v| v.as_f64())
                            .unwrap_or(0.0) as f32,
                    );
                    match source {
                        Some(source) => {
                            let ids: Vec<Uuid> = (0..count).map(|_| Uuid::new_v4()).collect();
                            helpers::array_commands(bus.ir(), source, count, offset, &ids)
                        }
                        None => Err(vec![sanforge_core::Issue::new(
                            "source_required",
                            "برای ساخت ردیف اول یک آیتم رو انتخاب کن.",
                        )]),
                    }
                } else {
                    let ids: Vec<Uuid> = parsed
                        .get("ids")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_str().and_then(|s| Uuid::parse_str(s).ok()))
                                .collect()
                        })
                        .unwrap_or_default();
                    let axis = parsed
                        .get("axis")
                        .and_then(|v| v.as_str())
                        .and_then(Axis::parse)
                        .unwrap_or(Axis::X);
                    if url == "/api/helpers/align" {
                        let mode = match parsed.get("mode").and_then(|v| v.as_str()) {
                            Some("max") => AlignMode::Max,
                            Some("center") => AlignMode::Center,
                            _ => AlignMode::Min,
                        };
                        helpers::align_commands(bus.ir(), &ids, axis, mode)
                    } else {
                        helpers::distribute_commands(bus.ir(), &ids, axis)
                    }
                };
            match result {
                Ok(commands) => {
                    if commands.is_empty() {
                        let out =
                            serde_json::json!({"ok": false, "error": "چیزی برای تغییر لازم نبود."});
                        respond_json(request, 200, out.to_string());
                        continue;
                    }
                    let label = if url == "/api/helpers/array" {
                        "ساخت ردیف"
                    } else if url == "/api/helpers/align" {
                        "تراز کردن"
                    } else {
                        "پخش یکنواخت"
                    };
                    match bus.execute(Transaction::human(label, commands)) {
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
                Err(issues) => {
                    let out = serde_json::json!({"ok": false, "issues": issues});
                    respond_json(request, 422, out.to_string());
                }
            }
            continue;
        }
        if method == Method::Get && url == "/api/catalog/places" {
            let cat = catalog.lock().unwrap();
            match cat.places_json() {
                Ok(body) => respond_json(request, 200, body),
                Err(e) => respond_json(request, 500, serde_json::json!({"error": e}).to_string()),
            }
            continue;
        }
        if method == Method::Get && url == "/api/catalog/interiors" {
            let cat = catalog.lock().unwrap();
            match cat.interiors_json() {
                Ok(body) => respond_json(request, 200, body),
                Err(e) => respond_json(request, 500, serde_json::json!({"error": e}).to_string()),
            }
            continue;
        }
        if method == Method::Get && url == "/api/map/vector" {
            let resp = Response::from_string(mapdata::vector_json()).with_header(json_header());
            let _ = request.respond(resp);
            continue;
        }
        if method == Method::Get && url == "/api/map/placements" {
            let resp = Response::from_string(mapdata::placements_json()).with_header(json_header());
            let _ = request.respond(resp);
            continue;
        }
        if method == Method::Get && url == "/api/map/heightfield.bin" {
            let header = Header::from_bytes("Content-Type", "application/octet-stream").unwrap();
            let resp = Response::from_data(mapdata::heightfield_bytes()).with_header(header);
            let _ = request.respond(resp);
            continue;
        }
        if method == Method::Get && url == "/api/map/landmask.bin" {
            let header = Header::from_bytes("Content-Type", "application/octet-stream").unwrap();
            let resp = Response::from_data(mapdata::landmask_bytes()).with_header(header);
            let _ = request.respond(resp);
            continue;
        }
        if method == Method::Get && url == "/api/map/meta" {
            let meta: serde_json::Value = serde_json::from_str(mapdata::heightfield_meta_json())
                .unwrap_or(serde_json::json!({}));
            respond_json(request, 200, meta.to_string());
            continue;
        }
        if method == Method::Get && url == "/api/provenance" {
            respond_json(request, 200, mapdata::provenance_json().to_string());
            continue;
        }
        if method == Method::Get && url == "/api/gta/texture" {
            let path = query_param(&raw_url, "path").unwrap_or_default();
            let txd = query_param(&raw_url, "txd").unwrap_or_default();
            let texture = query_param(&raw_url, "texture").unwrap_or_default();
            if path.trim().is_empty() || txd.trim().is_empty() || texture.trim().is_empty() {
                respond_json(
                    request,
                    400,
                    serde_json::json!({
                        "ok": false,
                        "code": "bad_request",
                        "error": "path, txd and texture are required"
                    })
                    .to_string(),
                );
                continue;
            }
            let cache_dir = texture_cache_dir();
            match realgta::load_gta_texture_cached(Path::new(&path), &txd, &texture, &cache_dir) {
                Ok((tex, from_cache)) => {
                    let resp = Response::from_data(tex.rgba)
                        .with_header(
                            Header::from_bytes(
                                "Content-Type",
                                "application/octet-stream".as_bytes(),
                            )
                            .unwrap(),
                        )
                        .with_header(
                            Header::from_bytes("Cache-Control", "private, max-age=3600".as_bytes())
                                .unwrap(),
                        )
                        .with_header(texture_header("X-Texture-Width", tex.width.to_string()))
                        .with_header(texture_header("X-Texture-Height", tex.height.to_string()))
                        .with_header(texture_header(
                            "X-Texture-Format",
                            format!("0x{:04x}", tex.format),
                        ))
                        .with_header(texture_header(
                            "X-Texture-Has-Alpha",
                            if tex.has_alpha { "1" } else { "0" }.to_string(),
                        ))
                        .with_header(texture_header("X-Texture-Levels", tex.levels.to_string()))
                        .with_header(texture_header(
                            "X-Texture-Cached",
                            if from_cache { "1" } else { "0" }.to_string(),
                        ))
                        .with_header(texture_header("X-Texture-Name", tex.name));
                    let _ = request.respond(resp);
                }
                Err(TextureLoadError::NotFound(detail)) => respond_json(
                    request,
                    404,
                    serde_json::json!({
                        "ok": false,
                        "code": "not_found",
                        "error": "texture not found",
                        "detail": detail
                    })
                    .to_string(),
                ),
                Err(TextureLoadError::InvalidName(detail)) => respond_json(
                    request,
                    400,
                    serde_json::json!({
                        "ok": false,
                        "code": "invalid_name",
                        "error": "invalid texture name",
                        "detail": detail
                    })
                    .to_string(),
                ),
                Err(TextureLoadError::Decode(
                    sanforge_core::txd::TxdDecodeError::UnsupportedFormat(format),
                )) => respond_json(
                    request,
                    415,
                    serde_json::json!({
                        "ok": false,
                        "code": "unsupported_format",
                        "format": format!("0x{format:04x}"),
                        "error": "unsupported texture format"
                    })
                    .to_string(),
                ),
                Err(other) => respond_json(
                    request,
                    422,
                    serde_json::json!({
                        "ok": false,
                        "code": "invalid_texture",
                        "error": other.to_string()
                    })
                    .to_string(),
                ),
            }
            continue;
        }
        if method == Method::Post && (url == "/api/gta/connect" || url == "/api/gta/real-map") {
            let body = read_body(&mut request);
            let parsed = match serde_json::from_str::<serde_json::Value>(&body) {
                Ok(v) => v,
                Err(e) => {
                    respond_json(
                        request,
                        400,
                        serde_json::json!({"ok": false, "error": format!("بدنهٔ درخواست خراب است: {e}")})
                            .to_string(),
                    );
                    continue;
                }
            };
            let path = parsed
                .get("path")
                .and_then(|v| v.as_str())
                .map(str::trim)
                .unwrap_or("");
            if path.is_empty() {
                respond_json(
                    request,
                    400,
                    serde_json::json!({"ok": false, "error": "مسیر پوشهٔ GTA را وارد کن."})
                        .to_string(),
                );
                continue;
            }
            if url == "/api/gta/connect" {
                let report = realmap::validate_gta_folder(Path::new(path));
                let status = if report.valid { 200 } else { 422 };
                let out = serde_json::json!({"ok": report.valid, "report": report});
                respond_json(request, status, out.to_string());
                continue;
            }
            let max_instances = parsed
                .get("max_instances")
                .and_then(|v| v.as_u64())
                .map(|v| (v as usize).clamp(1, 10_000))
                .unwrap_or(1_200);
            let max_models = parsed
                .get("max_models")
                .and_then(|v| v.as_u64())
                .map(|v| (v as usize).clamp(1, 512))
                .unwrap_or(64);
            match realgta::load_gta_map(Path::new(path), max_instances, max_models) {
                Ok(map) => {
                    let out = serde_json::json!({"ok": true, "map": map});
                    respond_json(request, 200, out.to_string());
                }
                Err(e) => {
                    let out = serde_json::json!({"ok": false, "error": e});
                    respond_json(request, 422, out.to_string());
                }
            }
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
        if method == Method::Post && url == "/api/export" {
            let body = read_body(&mut request);
            let (target, gamemode_name) = if body.trim().is_empty() {
                (Target::OpenMp, None)
            } else {
                match serde_json::from_str::<serde_json::Value>(&body) {
                    Ok(v) => {
                        let t = match v.get("target").and_then(|x| x.as_str()) {
                            Some("classic") => Target::Classic,
                            _ => Target::OpenMp,
                        };
                        let name = v
                            .get("gamemode_name")
                            .and_then(|x| x.as_str())
                            .map(|s| s.to_string());
                        (t, name)
                    }
                    Err(e) => {
                        respond_json(
                            request,
                            400,
                            serde_json::json!({"ok": false, "error": format!("بدنهٔ درخواست خراب است: {e}")})
                                .to_string(),
                        );
                        continue;
                    }
                }
            };
            let bus = bus.lock().unwrap();
            let opts = ExportOptions {
                target,
                gamemode_name,
            };
            match codegen::generate(bus.ir(), &opts) {
                Ok(pkg) => {
                    let out = serde_json::json!({
                        "ok": true,
                        "target": if target == Target::OpenMp { "openmp" } else { "classic" },
                        "gamemode": pkg.gamemode_slug,
                        "files": pkg.files,
                        "manifest": pkg.manifest,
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
        if method == Method::Post && url == "/api/boot-test" {
            let body = read_body(&mut request);
            let target = if !body.trim().is_empty() {
                match serde_json::from_str::<serde_json::Value>(&body) {
                    Ok(v) => match v.get("target").and_then(|x| x.as_str()) {
                        Some("classic") => Target::Classic,
                        _ => Target::OpenMp,
                    },
                    Err(_) => Target::OpenMp,
                }
            } else {
                Target::OpenMp
            };
            let ir_clone = {
                let bus = bus.lock().unwrap();
                bus.ir().clone()
            };
            let opts = ExportOptions {
                target,
                gamemode_name: None,
            };
            let report = boot_test(&ir_clone, &opts);
            respond_json(
                request,
                200,
                serde_json::to_string(&report).unwrap_or_else(|_| "{}".into()),
            );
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
