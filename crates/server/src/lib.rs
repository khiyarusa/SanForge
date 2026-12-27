//! Development/headless HTTP bridge to the same Rust core that Tauri embeds.
//! Serves the built frontend (dist/) and a JSON API on 127.0.0.1:4815.

use sanforge_core::ai::{
    self, AiMessage, AiSession, AiSettings, AiToolCall, ApplyOutcome, KeyStore, MemoryKeyStore,
    SystemKeyStore,
};
use sanforge_core::boot::boot_test;
use sanforge_core::codegen::{self, ExportOptions};
use sanforge_core::helpers::{self, AlignMode, Axis};
use sanforge_core::mapdata::{self, Catalog};
use sanforge_core::realgta::{self, TextureLoadError};
use sanforge_core::realmap;
use sanforge_core::server_mgr::ManagedServer;
use sanforge_core::{sanforge_health, CommandBus, Ir, Target, Transaction};
use sanforge_core::{Command, Transaction as BusTx};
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

fn project_db_path() -> PathBuf {
    if let Ok(v) = std::env::var("SANFORGE_PROJECT_DB") {
        if !v.trim().is_empty() {
            return PathBuf::from(v);
        }
    }
    if let Ok(v) = std::env::var("XDG_DATA_HOME") {
        if !v.trim().is_empty() {
            return PathBuf::from(v).join("sanforge/project.sqlite");
        }
    }
    if let Ok(h) = std::env::var("HOME") {
        if !h.trim().is_empty() {
            return PathBuf::from(h).join(".local/share/sanforge/project.sqlite");
        }
    }
    std::env::temp_dir().join("sanforge-project.sqlite")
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

fn ai_state_json(session: &AiSession, key_store: &dyn KeyStore) -> serde_json::Value {
    let configured = key_store
        .get(&session.settings.provider)
        .ok()
        .flatten()
        .is_some();
    serde_json::json!({
        "ok": true,
        "settings": session.settings,
        "usage_usd": session.usage_usd,
        "cost_cap_usd": session.settings.cost_cap_usd,
        "stopped": session.stopped,
        "key_configured": configured,
        "proposals": session.proposals,
        "pending": session.pending(),
        "audit": session.audit.iter().rev().take(40).collect::<Vec<_>>(),
        "tools": ai::ALLOWED_TOOLS,
        "extension_capabilities": ai::ALLOWED_EXTENSION_CAPABILITIES,
        "last_boot_fa": session.last_boot_fa,
        "plan": session.plan,
        "resumable": session.resume.is_some(),
        "prompt_tokens": session.prompt_tokens,
        "completion_tokens": session.completion_tokens,
        "provider_calls": session.provider_calls,
        "cap_percent": (session.cap_percent() * 100.0).round() / 100.0,
        "cap_warning": session.cap_warning_fa(),
    })
}

fn issues_json(issues: &[sanforge_core::Issue]) -> serde_json::Value {
    serde_json::json!({ "ok": false, "issues": issues })
}

fn compact_report(report: &sanforge_core::boot::BootReport) -> serde_json::Value {
    serde_json::json!({
        "target": report.target,
        "ok": report.ok,
        "compile_ok": report.compile_ok,
        "compile_warnings": report.compile_warnings,
        "boot_ok": report.boot_ok,
        "message_fa": report.message_fa,
        "log_excerpt": report.log_excerpt,
        "duration_ms": report.duration_ms,
    })
}

fn execute_ai_tool(
    session: &mut AiSession,
    bus: &mut CommandBus,
    catalog: &Catalog,
    call: &AiToolCall,
) -> (serde_json::Value, serde_json::Value) {
    let args = &call.arguments;
    let mut step = serde_json::json!({
        "tool": call.name,
        "status": "ok",
        "label_fa": call.name,
    });
    let result = match call.name.as_str() {
        "plan.create" => {
            let title = args.get("title_fa").and_then(|v| v.as_str()).unwrap_or("");
            let steps = args
                .get("steps")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|s| {
                            let label = s
                                .get("label_fa")
                                .or_else(|| s.get("label"))
                                .and_then(|v| v.as_str())?
                                .to_string();
                            let tool = s
                                .get("tool")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            Some((label, tool))
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            match ai::create_plan(session, title, steps) {
                Ok(id) => {
                    let count = session.plan.as_ref().map(|p| p.steps.len()).unwrap_or(0);
                    step = serde_json::json!({
                        "tool": "plan.create", "status": "ok", "label_fa": "برنامهٔ کاری",
                    });
                    serde_json::json!({"ok": true, "plan_id": id, "steps": count})
                }
                Err(issues) => {
                    step["status"] = serde_json::json!("error");
                    step["issues"] = serde_json::to_value(&issues).unwrap_or_default();
                    issues_json(&issues)
                }
            }
        }
        "validate.run" => {
            let issues = bus.ir().validate();
            serde_json::json!({"ok": true, "valid": issues.is_empty(), "issues": issues})
        }
        "project.query" => {
            let q = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let hits = ai::project_query(bus.ir(), q);
            serde_json::json!({"ok": true, "hits": hits})
        }
        "catalog.search" => {
            let q = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("all");
            let limit = args
                .get("limit")
                .and_then(|v| v.as_u64())
                .unwrap_or(12)
                .clamp(1, 50) as usize;
            match catalog.search(q, kind, limit) {
                Ok(hits) => serde_json::json!({"ok": true, "hits": hits}),
                Err(e) => serde_json::json!({"ok": false, "error": e}),
            }
        }
        "scene.view" => {
            let selection = args.get("selection").and_then(|v| v.as_str());
            let summary = ai::scoped_context_summary(bus.ir(), selection);
            let issues = bus.ir().validate();
            serde_json::json!({
                "ok": true,
                "scene_summary": summary,
                "node_count": bus.ir().nodes.len(),
                "issues": issues,
            })
        }
        "command.propose" | "code.propose" => {
            let tx = if call.name == "code.propose" {
                let fragment_val = args.get("fragment").cloned().unwrap_or_default();
                match serde_json::from_value::<sanforge_core::systems::CodeFragment>(fragment_val) {
                    Ok(fragment) => BusTx::ai(
                        format!("ذخیرهٔ قطعهٔ کد «{}»", fragment.name_fa),
                        vec![Command::CodeFragmentSet { fragment }],
                    ),
                    Err(e) => {
                        step["status"] = serde_json::json!("error");
                        let out = serde_json::json!({"ok": false, "error": format!("قطعهٔ کد نامعتبر: {e}")});
                        session.audit(&call.name, "درخواست نامعتبر", None, 0.0);
                        return (out, step);
                    }
                }
            } else {
                let tx_val = args
                    .get("transaction")
                    .cloned()
                    .unwrap_or_else(|| args.clone());
                if let Some(commands) = tx_val.get("commands").cloned() {
                    let label = tx_val
                        .get("label_fa")
                        .and_then(|v| v.as_str())
                        .unwrap_or("تغییر توسط ایجنت")
                        .to_string();
                    match serde_json::from_value::<Vec<Command>>(commands) {
                        Ok(cmds) => BusTx::ai(label, cmds),
                        Err(e) => {
                            step["status"] = serde_json::json!("error");
                            let out = serde_json::json!({"ok": false, "error": format!("دستور نامعتبر: {e}")});
                            session.audit(&call.name, "دستور نامعتبر", None, 0.0);
                            return (out, step);
                        }
                    }
                } else {
                    match serde_json::from_value::<BusTx>(tx_val) {
                        Ok(mut t) => {
                            t.actor = sanforge_core::Actor::Ai;
                            t
                        }
                        Err(e) => {
                            step["status"] = serde_json::json!("error");
                            let out = serde_json::json!({"ok": false, "error": format!("تراکنش نامعتبر: {e}")});
                            session.audit(&call.name, "تراکنش نامعتبر", None, 0.0);
                            return (out, step);
                        }
                    }
                }
            };
            let label = tx.label_fa.clone();
            let diff_fa = ai::diff_preview(bus.ir(), &tx);
            match ai::submit_transaction(session, bus, tx, false) {
                Ok(ApplyOutcome::Applied {
                    tx_id,
                    affected,
                    label_fa,
                }) => {
                    step = serde_json::json!({
                        "tool": call.name, "status": "applied", "label_fa": label_fa,
                        "tx_id": tx_id, "affected": affected, "diff_fa": diff_fa,
                    });
                    serde_json::json!({"ok": true, "status": "applied", "tx_id": tx_id, "affected": affected, "label_fa": label_fa, "diff_fa": diff_fa})
                }
                Ok(ApplyOutcome::Proposed {
                    proposal_id,
                    preview_fa,
                }) => {
                    step = serde_json::json!({
                        "tool": call.name, "status": "proposed", "label_fa": label,
                        "proposal_id": proposal_id, "preview_fa": preview_fa, "diff_fa": diff_fa,
                    });
                    serde_json::json!({"ok": true, "status": "proposed", "proposal_id": proposal_id, "preview_fa": preview_fa, "diff_fa": diff_fa, "needs_approval": true})
                }
                Err(issues) => {
                    step["status"] = serde_json::json!("error");
                    step["issues"] = serde_json::to_value(&issues).unwrap_or_default();
                    issues_json(&issues)
                }
            }
        }
        "code.read" => {
            let opts = ExportOptions::openmp();
            match codegen::generate(bus.ir(), &opts) {
                Ok(pkg) => {
                    let content = pkg
                        .files
                        .iter()
                        .find(|f| f.path.ends_with(".pwn"))
                        .map(|f| f.content.clone())
                        .unwrap_or_default();
                    let needle = args.get("needle").and_then(|v| v.as_str());
                    let snippet = match needle.and_then(|n| content.find(n)) {
                        Some(idx) => {
                            let start = idx.saturating_sub(200);
                            let end = (idx + 1200).min(content.len());
                            content[start..end].to_string()
                        }
                        None => content.chars().take(2500).collect(),
                    };
                    serde_json::json!({"ok": true, "gamemode": pkg.gamemode_slug, "code": snippet})
                }
                Err(issues) => serde_json::json!({"ok": false, "issues": issues}),
            }
        }
        "export.compile" | "server.boot" | "export.test" => {
            let ir = bus.ir().clone();
            let target_arg = args
                .get("target")
                .and_then(|v| v.as_str())
                .unwrap_or("openmp");
            let mut targets = Vec::new();
            if call.name == "export.test" {
                targets.push(Target::OpenMp);
                targets.push(Target::Classic);
            } else if target_arg == "classic" {
                targets.push(Target::Classic);
            } else {
                targets.push(Target::OpenMp);
            }
            let mut reports = Vec::new();
            for target in targets {
                let opts = ExportOptions::with_target(target);
                if call.name == "export.compile" {
                    let rep = sanforge_core::boot::compile_only(&ir, &opts);
                    reports.push(compact_report(&rep));
                } else {
                    let rep = sanforge_core::boot::boot_test(&ir, &opts);
                    session.last_boot_fa = Some(rep.message_fa.clone());
                    session.last_boot_log = rep.log_excerpt.clone();
                    reports.push(compact_report(&rep));
                }
            }
            let all_ok = reports
                .iter()
                .all(|r| r.get("ok").and_then(|v| v.as_bool()).unwrap_or(false));
            step = serde_json::json!({
                "tool": call.name,
                "status": if all_ok { "applied" } else { "error" },
                "label_fa": if call.name == "export.compile" { "کامپایل خروجی" } else { "تست بوت سرور" },
            });
            serde_json::json!({"ok": true, "all_ok": all_ok, "reports": reports})
        }
        "server.log" => {
            serde_json::json!({
                "ok": true,
                "last_boot_fa": session.last_boot_fa,
                "log": session.last_boot_log,
            })
        }
        "server.stop" => {
            step["label_fa"] = serde_json::json!("توقف سرور تست");
            serde_json::json!({"ok": true, "message_fa": "سرور تست متوقف شد."})
        }
        "template.propose" => {
            let ext_val = args
                .get("extension")
                .cloned()
                .unwrap_or_else(|| args.clone());
            match serde_json::from_value::<sanforge_core::systems::ExtensionRef>(ext_val) {
                Ok(ext) => match ai::propose_extension(session, &ext) {
                    Ok(id) => {
                        step = serde_json::json!({
                            "tool": "template.propose", "status": "proposed",
                            "label_fa": format!("نصب افزونهٔ «{}»", ext.name_fa),
                            "proposal_id": id,
                        });
                        serde_json::json!({"ok": true, "status": "proposed", "proposal_id": id})
                    }
                    Err(issues) => issues_json(&issues),
                },
                Err(e) => serde_json::json!({"ok": false, "error": format!("افزونه نامعتبر: {e}")}),
            }
        }
        other => {
            step["status"] = serde_json::json!("denied");
            serde_json::json!({"ok": false, "error": format!("ابزار «{other}» مجاز نیست.")})
        }
    };
    if step["status"] != "denied" {
        if let Some(label) = result.get("label_fa").and_then(|v| v.as_str()) {
            session.audit(&call.name, label, None, 0.0);
        } else if let Some(label) = step.get("label_fa").and_then(|v| v.as_str()) {
            session.audit(&call.name, label, None, 0.0);
        } else {
            session.audit(&call.name, "اجرای ابزار", None, 0.0);
        }
    }
    ai::record_plan_tool_result(session, &call.name, &step);
    (result, step)
}

fn store_ai_resume(session: &mut AiSession, messages: &[AiMessage], rounds_left: u32) {
    if let Some(plan) = session.plan.as_mut() {
        plan.status = sanforge_core::ai::PlanStatus::Stopped;
    }
    let plan_id = session.plan.as_ref().map(|p| p.id);
    session.resume = Some(sanforge_core::ai::ResumeState {
        messages: messages.to_vec(),
        rounds_left,
        plan_id,
    });
}

fn handle_request(
    mut request: Request,
    dist: &Path,
    bus: &Arc<Mutex<CommandBus>>,
    catalog: &Arc<Mutex<Catalog>>,
    ai_session: &Arc<Mutex<AiSession>>,
    key_store: &dyn KeyStore,
    managed: &Arc<Mutex<Option<ManagedServer>>>,
) {
    let raw_url = request.url().to_string();
    let url = raw_url.split('?').next().unwrap_or("/").to_string();
    let method = request.method().clone();

    if method == Method::Get && url == "/api/health" {
        respond_json(request, 200, sanforge_health().to_string());
        return;
    }
    if method == Method::Get && url == "/api/security/status" {
        let bus = bus.lock().unwrap();
        let fuzz = sanforge_core::security::fuzz_corpus_report();
        let export = sanforge_core::security::export_security_scan(bus.ir());
        let out = serde_json::json!({
            "ok": fuzz.ok && export.ok,
            "fuzz": fuzz,
            "export": export,
            "signed": false,
            "honest_note_fa": "این وضعیت از هستهٔ Rust و خروجی واقعی همین پروژه محاسبه می‌شه؛ فازینگ فقط روی دادهٔ ساختگی و اسکن خروجی روی open.mp و SA-MP کلاسیک اجرا می‌شه.",
            "honest_note_en": "This status is computed by the Rust core on the real export of this project; fuzzing uses synthetic fixtures only and the export scan covers both open.mp and classic."
        });
        respond_json(request, 200, out.to_string());
        return;
    }
    if method == Method::Get && url == "/api/state" {
        let bus = bus.lock().unwrap();
        respond_json(request, 200, state_json(&bus));
        return;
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
        return;
    }
    if method == Method::Post && url == "/api/pack/export" {
        let body = read_body(&mut request);
        let meta: sanforge_core::pack::PackMeta = match serde_json::from_str(&body) {
            Ok(m) => m,
            Err(e) => {
                respond_json(request, 400, serde_json::json!({"ok": false, "error": format!("درخواست ساخت پک معتبر نیست: {e}")}).to_string());
                return;
            }
        };
        let bus = bus.lock().unwrap();
        match sanforge_core::pack::export_pack(bus.ir(), meta) {
            Ok(pack) => respond_json(request, 200, sanforge_core::pack::pack_pretty_json(&pack)),
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Post && url == "/api/pack/preview" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let pack_val = parsed.get("pack").cloned().unwrap_or(parsed);
        let pack: sanforge_core::pack::PackFile = match serde_json::from_value(pack_val) {
            Ok(p) => p,
            Err(e) => {
                respond_json(
                    request,
                    422,
                    serde_json::json!({"ok": false, "issues": [{"code": "pack_format_invalid", "message_fa": format!("فایل پک خوانده نشد؛ باید JSON با فرمت sanforge-pack/v1 باشه ({e}).")}]}).to_string(),
                );
                return;
            }
        };
        let bus = bus.lock().unwrap();
        let preview = sanforge_core::pack::preview_pack(bus.ir(), &pack);
        respond_json(
            request,
            200,
            serde_json::to_string_pretty(&preview).unwrap_or_else(|_| "{}".into()),
        );
        return;
    }
    if method == Method::Post && url == "/api/pack/import" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let confirm = parsed
            .get("confirm")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let pack_val = parsed
            .get("pack")
            .cloned()
            .unwrap_or(serde_json::Value::Null);
        let pack: sanforge_core::pack::PackFile = match serde_json::from_value(pack_val) {
            Ok(p) => p,
            Err(e) => {
                respond_json(
                    request,
                    422,
                    serde_json::json!({"ok": false, "issues": [{"code": "pack_format_invalid", "message_fa": format!("فایل پک خوانده نشد: {e}")}]}).to_string(),
                );
                return;
            }
        };
        let mut bus = bus.lock().unwrap();
        match sanforge_core::pack::import_pack(&mut bus, &pack, confirm) {
            Ok(changes) => {
                let out = serde_json::json!({
                    "ok": true,
                    "changes": changes,
                    "state": bus.snapshot(),
                });
                respond_json(request, 200, out.to_string());
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Get && url == "/api/codegen/quality" {
        let target = match query_param(&raw_url, "target").as_deref() {
            Some("classic") => Target::Classic,
            _ => Target::OpenMp,
        };
        let bus = bus.lock().unwrap();
        let report = codegen::quality_report(bus.ir(), target);
        respond_json(request, 200, report.to_string());
        return;
    }
    if method == Method::Get && url == "/api/compat-matrix" {
        let bus = bus.lock().unwrap();
        let matrix = codegen::compat_matrix(bus.ir());
        let body = serde_json::to_string_pretty(&matrix)
            .unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"));
        respond_json(request, 200, body);
        return;
    }
    if method == Method::Get && url == "/api/parity" {
        let bus = bus.lock().unwrap();
        let ir = bus.ir();
        let rows = codegen::parity_matrix(ir);
        let classic_warnings =
            match codegen::generate(ir, &ExportOptions::with_target(Target::Classic)) {
                Ok(pkg) => pkg.manifest["warnings"].clone(),
                Err(_) => serde_json::json!([]),
            };
        let out = serde_json::json!({
            "ok": true,
            "openmp_primary": true,
            "rows": rows,
            "server_options": ir.systems.server,
            "components": codegen::component_plan(ir),
            "classic_warnings": classic_warnings,
            "openmp_version": sanforge_core::pins::OPENMP_SERVER_VERSION,
        });
        respond_json(request, 200, out.to_string());
        return;
    }
    if method == Method::Get && url == "/api/export/zip" {
        let target = match query_param(&raw_url, "target").as_deref() {
            Some("classic") => Target::Classic,
            _ => Target::OpenMp,
        };
        let bus = bus.lock().unwrap();
        match codegen::generate(bus.ir(), &ExportOptions::with_target(target)) {
            Ok(pkg) => {
                let bytes = sanforge_core::zip::package_zip(&pkg);
                let fname = format!(
                    "sanforge-{}-{}.zip",
                    pkg.gamemode_slug,
                    if target == Target::OpenMp {
                        "openmp"
                    } else {
                        "classic"
                    }
                );
                let ctype = Header::from_bytes("Content-Type", "application/zip").unwrap();
                let disp = Header::from_bytes(
                    "Content-Disposition",
                    format!("attachment; filename=\"{fname}\"").as_bytes(),
                )
                .unwrap();
                let resp = Response::from_data(bytes)
                    .with_header(ctype)
                    .with_header(disp);
                let _ = request.respond(resp);
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Get && url == "/api/update/check" {
        let out = serde_json::json!({
            "ok": true,
            "current_version": sanforge_core::SANFORGE_VERSION,
            "channel": "stable",
            "update_check_enabled": false,
            "note_fa": "بررسی به‌روزرسانی اختیاریه و این بیلد خودکار چک نمی‌کنه؛ نسخه‌های عمومی:",
            "releases_url": "https://github.com/khiyarusa/SanForge/releases",
        });
        respond_json(request, 200, out.to_string());
        return;
    }
    if method == Method::Get && url == "/api/server/status" {
        let mut guard = managed.lock().unwrap();
        let status = if let Some(mgr) = guard.as_mut() {
            let running = mgr.is_running();
            if !running {
                mgr.stop();
                *guard = None;
                serde_json::json!({"ok": true, "running": false, "log": "", "players": []})
            } else {
                serde_json::json!({
                    "ok": true,
                    "running": true,
                    "target": if mgr.target == Target::OpenMp { "openmp" } else { "classic" },
                    "port": mgr.port,
                    "log": mgr.read_log(120),
                    "players": mgr.players_from_log(),
                })
            }
        } else {
            serde_json::json!({"ok": true, "running": false, "log": "", "players": []})
        };
        drop(guard);
        respond_json(request, 200, status.to_string());
        return;
    }
    if method == Method::Post && url == "/api/server/start" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let target = match parsed.get("target").and_then(|v| v.as_str()) {
            Some("classic") => Target::Classic,
            _ => Target::OpenMp,
        };
        let mut guard = managed.lock().unwrap();
        if let Some(mgr) = guard.as_mut() {
            if mgr.is_running() {
                let out = serde_json::json!({"ok": false, "error": "یک سرور تست همین الان در حال اجراست؛ اول متوقفش کن."});
                respond_json(request, 409, out.to_string());
                return;
            }
        }
        let ir = bus.lock().unwrap().ir().clone();
        match ManagedServer::start(&ir, target) {
            Ok(mgr) => {
                let out = serde_json::json!({
                    "ok": true,
                    "running": true,
                    "target": if target == Target::OpenMp { "openmp" } else { "classic" },
                    "port": mgr.port,
                    "log": mgr.read_log(120),
                    "players": mgr.players_from_log(),
                });
                *guard = Some(mgr);
                respond_json(request, 200, out.to_string());
            }
            Err(e) => respond_json(
                request,
                422,
                serde_json::json!({"ok": false, "error": e}).to_string(),
            ),
        }
        return;
    }
    if method == Method::Post && url == "/api/server/stop" {
        let mut guard = managed.lock().unwrap();
        if let Some(mut mgr) = guard.take() {
            mgr.stop();
        }
        let out = serde_json::json!({"ok": true, "running": false, "log": "", "players": []});
        respond_json(request, 200, out.to_string());
        return;
    }
    if method == Method::Post && url == "/api/server/command" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let command = parsed.get("command").and_then(|v| v.as_str()).unwrap_or("");
        let mut guard = managed.lock().unwrap();
        let Some(mgr) = guard.as_mut() else {
            respond_json(
                request,
                409,
                serde_json::json!({"ok": false, "error": "اول سرور تست رو روشن کن."}).to_string(),
            );
            return;
        };
        match mgr.send_command(command) {
            Ok(()) => {
                let out = serde_json::json!({
                    "ok": true,
                    "sent": command,
                    "log": mgr.read_log(120),
                    "players": mgr.players_from_log(),
                });
                respond_json(request, 200, out.to_string());
            }
            Err(e) => respond_json(
                request,
                422,
                serde_json::json!({"ok": false, "error": e}).to_string(),
            ),
        }
        return;
    }
    if method == Method::Get && url == "/api/server/log" {
        let mut guard = managed.lock().unwrap();
        let (running, log, players) = if let Some(mgr) = guard.as_mut() {
            if mgr.is_running() {
                (true, mgr.read_log(200), mgr.players_from_log())
            } else {
                (false, String::new(), Vec::new())
            }
        } else {
            (false, String::new(), Vec::new())
        };
        respond_json(
            request,
            200,
            serde_json::json!({"ok": true, "running": running, "log": log, "players": players})
                .to_string(),
        );
        return;
    }
    if method == Method::Post && url == "/api/diagnostics" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let log = parsed.get("log").and_then(|v| v.as_str()).unwrap_or("");
        let diags = sanforge_core::diagnostics::translate_log(log);
        respond_json(
            request,
            200,
            serde_json::json!({"ok": true, "diagnostics": diags}).to_string(),
        );
        return;
    }
    if method == Method::Get && url == "/api/project/snapshots" {
        let path = project_db_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match sanforge_core::ProjectStore::open(&path) {
            Ok(store) => match store.list_snapshots() {
                Ok(list) => respond_json(
                    request,
                    200,
                    serde_json::json!({"ok": true, "snapshots": list}).to_string(),
                ),
                Err(e) => respond_json(
                    request,
                    500,
                    serde_json::json!({"ok": false, "error": e}).to_string(),
                ),
            },
            Err(e) => respond_json(
                request,
                500,
                serde_json::json!({"ok": false, "error": e}).to_string(),
            ),
        }
        return;
    }
    if method == Method::Post && url == "/api/project/snapshot" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let label = parsed
            .get("label")
            .and_then(|v| v.as_str())
            .unwrap_or("نسخهٔ دستی")
            .to_string();
        let path = project_db_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let bus_guard = bus.lock().unwrap();
        match sanforge_core::ProjectStore::open(&path) {
            Ok(store) => match store.create_snapshot(&label, bus_guard.ir()) {
                Ok(id) => {
                    let list = store.list_snapshots().unwrap_or_default();
                    respond_json(
                        request,
                        200,
                        serde_json::json!({"ok": true, "id": id, "snapshots": list}).to_string(),
                    );
                }
                Err(e) => respond_json(
                    request,
                    500,
                    serde_json::json!({"ok": false, "error": e}).to_string(),
                ),
            },
            Err(e) => respond_json(
                request,
                500,
                serde_json::json!({"ok": false, "error": e}).to_string(),
            ),
        }
        return;
    }
    if method == Method::Post && url == "/api/project/restore" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let id = parsed.get("id").and_then(|v| v.as_i64()).unwrap_or(-1);
        let path = project_db_path();
        let store = match sanforge_core::ProjectStore::open(&path) {
            Ok(s) => s,
            Err(e) => {
                respond_json(
                    request,
                    500,
                    serde_json::json!({"ok": false, "error": e}).to_string(),
                );
                return;
            }
        };
        match store.restore_snapshot(id) {
            Ok(ir) => {
                let mut bus_guard = bus.lock().unwrap();
                match bus_guard.execute(Transaction::human(
                    format!("بازگردانی نسخهٔ {id}"),
                    vec![Command::ReplaceProject { ir: Box::new(ir) }],
                )) {
                    Ok(changes) => {
                        let out = serde_json::json!({"ok": true, "changes": changes, "state": bus_guard.snapshot()});
                        respond_json(request, 200, out.to_string());
                    }
                    Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
                }
            }
            Err(e) => respond_json(
                request,
                404,
                serde_json::json!({"ok": false, "error": e}).to_string(),
            ),
        }
        return;
    }
    if method == Method::Get && url == "/api/project/backup" {
        let bus_guard = bus.lock().unwrap();
        match sanforge_core::store::export_backup_json(bus_guard.ir()) {
            Ok(json) => {
                let resp = Response::from_string(json)
                    .with_header(
                        Header::from_bytes("Content-Type", "application/json; charset=utf-8")
                            .unwrap(),
                    )
                    .with_header(
                        Header::from_bytes(
                            "Content-Disposition",
                            "attachment; filename=\"sanforge-project.json\"",
                        )
                        .unwrap(),
                    );
                let _ = request.respond(resp);
            }
            Err(e) => respond_json(
                request,
                500,
                serde_json::json!({"ok": false, "error": e}).to_string(),
            ),
        }
        return;
    }
    if method == Method::Post && url == "/api/project/import" {
        let body = read_body(&mut request);
        match sanforge_core::store::import_project_json(&body) {
            Ok(ir) => {
                let mut bus_guard = bus.lock().unwrap();
                match bus_guard.execute(Transaction::human(
                    "وارد کردن پروژه",
                    vec![Command::ReplaceProject { ir: Box::new(ir) }],
                )) {
                    Ok(changes) => {
                        let out = serde_json::json!({"ok": true, "changes": changes, "state": bus_guard.snapshot()});
                        respond_json(request, 200, out.to_string());
                    }
                    Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
                }
            }
            Err(e) => respond_json(
                request,
                422,
                serde_json::json!({"ok": false, "error": e}).to_string(),
            ),
        }
        return;
    }
    if method == Method::Post && url == "/api/project/diff" {
        let body = read_body(&mut request);
        let other = match serde_json::from_str::<serde_json::Value>(&body)
            .ok()
            .and_then(|v| v.get("ir").cloned())
            .ok_or_else(|| "بدنه باید ir داشته باشه.".to_string())
            .and_then(|v| serde_json::from_value::<Ir>(v).map_err(|e| e.to_string()))
        {
            Ok(ir) => ir,
            Err(e) => {
                respond_json(
                    request,
                    400,
                    serde_json::json!({"ok": false, "error": e}).to_string(),
                );
                return;
            }
        };
        let bus_guard = bus.lock().unwrap();
        let diff = sanforge_core::diff::diff_ir(bus_guard.ir(), &other);
        respond_json(
            request,
            200,
            serde_json::json!({"ok": true, "diff": diff}).to_string(),
        );
        return;
    }
    if method == Method::Get && url == "/api/db/schema" {
        let bus = bus.lock().unwrap();
        let ir = bus.ir();
        match codegen::generate(ir, &ExportOptions::openmp()) {
            Ok(p) => {
                let sqlite = p
                    .file("database/schema.sql")
                    .map(|f| f.content.clone())
                    .unwrap_or_default();
                let mysql = p
                    .file("database/mysql_schema.sql")
                    .map(|f| f.content.clone())
                    .unwrap_or_default();
                let sql = if ir.project.database == sanforge_core::DatabaseKind::Mysql
                    && !mysql.is_empty()
                {
                    mysql.as_str()
                } else {
                    sqlite.as_str()
                };
                let out = serde_json::json!({
                    "ok": true,
                    "database": match ir.project.database {
                        sanforge_core::DatabaseKind::Sqlite => "sqlite",
                        sanforge_core::DatabaseKind::Mysql => "mysql",
                    },
                    "tables": sanforge_core::db::columns_from_schema(sql),
                    "diff": sanforge_core::db::schema_diff(&sqlite, &mysql),
                });
                respond_json(request, 200, out.to_string());
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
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
        return;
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
            return;
        }
        let mut bus = bus.lock().unwrap();
        match sanforge_core::templates::apply_template(bus.ir(), id) {
            Ok(commands) => {
                if commands.is_empty() {
                    let out =
                        serde_json::json!({"ok": true, "state": bus.snapshot(), "applied": false});
                    respond_json(request, 200, out.to_string());
                    return;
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
        return;
    }
    if method == Method::Post
        && (url == "/api/logic/parse" || url == "/api/logic/render" || url == "/api/logic/blocks")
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
                            serde_json::json!({"ok": false, "error": e.to_string()}).to_string(),
                        );
                        return;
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
        return;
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
        return;
    }
    if method == Method::Get && url == "/api/ai/state" {
        let session = ai_session.lock().unwrap();
        respond_json(request, 200, ai_state_json(&session, key_store).to_string());
        return;
    }
    if method == Method::Post && url == "/api/ai/settings" {
        let body = read_body(&mut request);
        match serde_json::from_str::<AiSettings>(&body) {
            Ok(settings) => {
                let valid_url = settings.base_url.starts_with("http://")
                    || settings.base_url.starts_with("https://");
                let profiles_valid = settings
                    .profiles
                    .iter()
                    .all(|p| ai::validate_profile(p).is_empty());
                if !valid_url
                    || settings.model.trim().is_empty()
                    || !settings.cost_cap_usd.is_finite()
                    || settings.cost_cap_usd <= 0.0
                    || settings.cost_cap_usd > 1000.0
                    || settings.max_tool_rounds == 0
                    || settings.max_tool_rounds > 12
                    || !settings.input_price_per_million.is_finite()
                    || !settings.output_price_per_million.is_finite()
                    || settings.input_price_per_million < 0.0
                    || settings.output_price_per_million < 0.0
                    || !profiles_valid
                {
                    respond_json(
                        request,
                        422,
                        serde_json::json!({"ok": false, "error": "تنظیمات سرویس AI معتبر نیست (آدرس http/https، مدل، قیمت نامنفی و سقف هزینهٔ ۰ تا ۱۰۰۰ دلار)."}).to_string(),
                    );
                    return;
                }
                let mut session = ai_session.lock().unwrap();
                session.settings = settings;
                respond_json(request, 200, ai_state_json(&session, key_store).to_string());
            }
            Err(e) => {
                respond_json(
                    request,
                    400,
                    serde_json::json!({"ok": false, "error": format!("تنظیمات نامعتبر: {e}")})
                        .to_string(),
                );
            }
        }
        return;
    }
    if method == Method::Post && (url == "/api/ai/key" || url == "/api/ai/key/delete") {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let session = ai_session.lock().unwrap();
        let provider = parsed
            .get("provider")
            .and_then(|v| v.as_str())
            .unwrap_or(&session.settings.provider)
            .to_string();
        let result = if url == "/api/ai/key/delete" {
            key_store.delete(&provider)
        } else {
            let key = parsed.get("key").and_then(|v| v.as_str()).unwrap_or("");
            key_store.set(&provider, key)
        };
        drop(session);
        match result {
            Ok(()) => {
                let session = ai_session.lock().unwrap();
                respond_json(request, 200, ai_state_json(&session, key_store).to_string());
            }
            Err(e) => {
                // Never echo the key; only the Persian keyring error.
                respond_json(
                    request,
                    422,
                    serde_json::json!({"ok": false, "error": e}).to_string(),
                );
            }
        }
        return;
    }
    if method == Method::Get && url == "/api/ai/audit/export" {
        let format = query_param(&raw_url, "format").unwrap_or_else(|| "json".into());
        let (body, ctype, ext) = {
            let session = ai_session.lock().unwrap();
            let secret = key_store.get(&session.settings.provider).ok().flatten();
            if format == "md" || format == "markdown" {
                (
                    session.export_audit_markdown(secret.as_deref()),
                    "text/markdown; charset=utf-8",
                    "md",
                )
            } else {
                (
                    session.export_audit_json(secret.as_deref()),
                    "application/json; charset=utf-8",
                    "json",
                )
            }
        };
        let resp = Response::from_string(body)
            .with_header(Header::from_bytes("Content-Type", ctype.as_bytes()).unwrap())
            .with_header(
                Header::from_bytes(
                    "Content-Disposition",
                    format!("attachment; filename=\"sanforge-ai-audit.{ext}\"").as_bytes(),
                )
                .unwrap(),
            );
        let _ = request.respond(resp);
        return;
    }
    if method == Method::Post && url == "/api/ai/profiles/select" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let id = parsed.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let mut session = ai_session.lock().unwrap();
        let res = {
            let mut settings = session.settings.clone();
            match ai::select_profile(&mut settings, id) {
                Ok(()) => {
                    session.settings = settings;
                    session.audit("profile.select", &format!("انتخاب پروفایل {id}"), None, 0.0);
                    Ok(())
                }
                Err(issues) => Err(issues),
            }
        };
        match res {
            Ok(()) => respond_json(request, 200, ai_state_json(&session, key_store).to_string()),
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Post && url == "/api/ai/profiles/save" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let id = parsed
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let profile = sanforge_core::ai::ProviderProfile {
            id,
            name_fa: parsed
                .get("name_fa")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            provider: parsed
                .get("provider")
                .and_then(|v| v.as_str())
                .unwrap_or("openai-compatible")
                .to_string(),
            base_url: parsed
                .get("base_url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            model: parsed
                .get("model")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            vision_enabled: parsed
                .get("vision_enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(true),
            input_price_per_million: parsed
                .get("input_price_per_million")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0),
            output_price_per_million: parsed
                .get("output_price_per_million")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0),
            builtin: false,
            note_fa: "پروفایل ذخیره‌شده توسط کاربر".into(),
        };
        let mut session = ai_session.lock().unwrap();
        let mut settings = session.settings.clone();
        match ai::upsert_profile(&mut settings, profile) {
            Ok(profile_id) => {
                settings.active_profile_id = Some(profile_id.clone());
                session.settings = settings;
                session.audit(
                    "profile.save",
                    &format!("ذخیرهٔ پروفایل {profile_id}"),
                    None,
                    0.0,
                );
                respond_json(request, 200, ai_state_json(&session, key_store).to_string());
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Post && url == "/api/ai/profiles/delete" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let id = parsed.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let mut session = ai_session.lock().unwrap();
        let mut settings = session.settings.clone();
        match ai::remove_profile(&mut settings, id) {
            Ok(()) => {
                session.settings = settings;
                session.audit("profile.delete", &format!("حذف پروفایل {id}"), None, 0.0);
                respond_json(request, 200, ai_state_json(&session, key_store).to_string());
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Post && url == "/api/ai/vision-qa" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let screenshot = parsed
            .get("screenshot")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let question = parsed
            .get("question")
            .and_then(|v| v.as_str())
            .unwrap_or("بازبینی تصویری صحنه: آیا چیدمان و تغییرات روی نقشه درست دیده می‌شه؟");
        let settings = { ai_session.lock().unwrap().settings.clone() };
        if ai_session.lock().unwrap().usage_usd >= settings.cost_cap_usd {
            ai_session.lock().unwrap().stopped = true;
            respond_json(
                request,
                409,
                serde_json::json!({"ok": false, "error": "سقف هزینهٔ این سشن پر شده؛ برای بازبینی تصویری سقف رو بیشتر کن."}).to_string(),
            );
            return;
        }
        let key = match key_store.get(&settings.provider) {
            Ok(Some(k)) => k,
            Ok(None) => {
                respond_json(request, 422, serde_json::json!({"ok": false, "error": "کلید API تنظیم نشده؛ برای بازبینی تصویری اول کلیدت رو ذخیره کن."}).to_string());
                return;
            }
            Err(e) => {
                respond_json(
                    request,
                    422,
                    serde_json::json!({"ok": false, "error": e}).to_string(),
                );
                return;
            }
        };
        let vision_used = settings.vision_enabled && !screenshot.trim().is_empty();
        let msg = if vision_used {
            ai::vision_qa_message(screenshot, question)
        } else {
            let summary = ai::scoped_context_summary(bus.lock().unwrap().ir(), None);
            AiMessage::user(format!(
                "{question}\n(بینایی خاموشه یا اسکرین‌شات نیست؛ خلاصهٔ صحنه:\n{summary})"
            ))
        };
        let messages = vec![msg];
        match ai::call_provider(&settings, &key, &messages, &[]) {
            Ok(reply) => {
                let mut session = ai_session.lock().unwrap();
                let usage_err = session.record_provider_usage(&reply.usage).err();
                session.audit(
                    "vision.qa",
                    "بازبینی تصویری صحنه",
                    None,
                    reply.usage.cost_usd,
                );
                let state = ai_state_json(&session, key_store);
                drop(session);
                if let Some(e) = usage_err {
                    respond_json(
                        request,
                        200,
                        serde_json::json!({"ok": false, "error": e, "vision": vision_used, "ai": state}).to_string(),
                    );
                } else {
                    respond_json(
                        request,
                        200,
                        serde_json::json!({"ok": true, "reply": reply.text, "vision": vision_used, "ai": state}).to_string(),
                    );
                }
            }
            Err(e) => respond_json(
                request,
                200,
                serde_json::json!({"ok": false, "error": ai::redact_secret(&e, &key)}).to_string(),
            ),
        }
        return;
    }
    if method == Method::Post && (url == "/api/ai/stop" || url == "/api/ai/resume") {
        let mut session = ai_session.lock().unwrap();
        if url == "/api/ai/stop" {
            session.stopped = true;
            if let Some(plan) = session.plan.as_mut() {
                if plan.status != sanforge_core::ai::PlanStatus::Completed {
                    plan.status = sanforge_core::ai::PlanStatus::Stopped;
                }
            }
            session.audit("stop", "توقف فوری توسط کاربر", None, 0.0);
        } else {
            session.stopped = false;
            if let Some(plan) = session.plan.as_mut() {
                if plan.status == sanforge_core::ai::PlanStatus::Stopped {
                    plan.status = sanforge_core::ai::PlanStatus::Active;
                }
            }
            session.audit("resume", "ادامهٔ کار ایجنت", None, 0.0);
        }
        respond_json(request, 200, ai_state_json(&session, key_store).to_string());
        return;
    }
    if method == Method::Post && (url == "/api/ai/plan/undo" || url == "/api/ai/plan/redo") {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let plan_id = parsed
            .get("plan_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let mut session = ai_session.lock().unwrap();
        let mut bus = bus.lock().unwrap();
        let res = if url == "/api/ai/plan/undo" {
            ai::plan_undo(&mut session, &mut bus, plan_id)
        } else {
            ai::plan_redo(&mut session, &mut bus, plan_id)
        };
        match res {
            Ok(changes) => {
                let out = serde_json::json!({
                    "ok": true,
                    "count": changes.len(),
                    "ai": ai_state_json(&session, key_store),
                    "bus": bus.snapshot(),
                });
                respond_json(request, 200, out.to_string());
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Post && url == "/api/ai/proposal" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let id = parsed
            .get("id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let approve = parsed
            .get("approve")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let Some(id) = id else {
            respond_json(
                request,
                400,
                serde_json::json!({"ok": false, "error": "شناسهٔ پیشنهاد نامعتبره."}).to_string(),
            );
            return;
        };
        let mut session = ai_session.lock().unwrap();
        let mut bus = bus.lock().unwrap();
        match ai::resolve_proposal(&mut session, &mut bus, id, approve) {
            Ok(outcome) => {
                let state = serde_json::json!({
                    "ok": true,
                    "outcome": outcome,
                    "ai": ai_state_json(&session, key_store),
                    "bus": bus.snapshot(),
                });
                respond_json(request, 200, state.to_string());
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Get && url == "/api/extensions/catalog" {
        let out = serde_json::json!({
            "ok": true,
            "permissions": ai::extension_permission_catalog(),
            "allowed_capabilities": ai::ALLOWED_EXTENSION_CAPABILITIES,
            "denied_capabilities": ai::DENIED_EXTENSION_CAPABILITIES,
            "note_fa": "هر افزونه باید قابلیت‌هاش رو صریح اعلام کنه و نصب/فعال‌سازی فقط با تأیید تو انجام می‌شه. دسترسی به پوشهٔ GTA، کلیدهای API، شبکه، فایل‌ها و شل برای افزونه‌ها همیشه بسته‌ست.",
            "note_en": "Every plugin must declare its capabilities explicitly; install and enable only happen with your approval. GTA folder, API keys, network, files and shell are always blocked for plugins."
        });
        respond_json(request, 200, out.to_string());
        return;
    }
    if method == Method::Post && url == "/api/extensions/preview" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(e) => {
                respond_json(request, 400, serde_json::json!({"ok": false, "error": format!("درخواست پیش‌نمایش افزونه خراب است: {e}")}).to_string());
                return;
            }
        };
        let ext_val = parsed.get("extension").cloned().unwrap_or(parsed);
        match serde_json::from_value::<sanforge_core::systems::ExtensionRef>(ext_val) {
            Ok(ext) => {
                let issues = ai::validate_extension(&ext);
                let permissions = ai::extension_declared_permissions(&ext);
                let commands_count = serde_json::from_str::<serde_json::Value>(&ext.source_json)
                    .ok()
                    .and_then(|v| {
                        v.get("commands")
                            .and_then(|c| c.as_array())
                            .map(|a| a.len())
                    })
                    .unwrap_or(0);
                let out = serde_json::json!({
                    "ok": issues.is_empty(),
                    "issues": issues,
                    "permissions": permissions,
                    "approval_required": true,
                    "commands_count": commands_count,
                    "preview_fa": if issues.is_empty() {
                        format!("افزونه «{}» با {} قابلیت اعلام‌شده آمادهٔ تأییده؛ فقط دستورهای تایپ‌شده اجرا می‌شن و بعد از تأیید می‌تونی فعال/غیرفعالش کنی.", ext.name_fa, ext.capabilities.len())
                    } else {
                        "افزونه با قوانین سندباکس نمی‌خونه؛ قبل از نصب باید درستش کنی.".to_string()
                    },
                });
                respond_json(request, 200, out.to_string());
            }
            Err(e) => respond_json(
                request,
                400,
                serde_json::json!({"ok": false, "error": format!("افزونه نامعتبر: {e}")})
                    .to_string(),
            ),
        }
        return;
    }
    if method == Method::Post && url == "/api/extensions/install" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(e) => {
                respond_json(request, 400, serde_json::json!({"ok": false, "error": format!("درخواست نصب افزونه خراب است: {e}")}).to_string());
                return;
            }
        };
        if parsed.get("confirm").and_then(|v| v.as_bool()) != Some(true) {
            respond_json(
                request,
                422,
                serde_json::json!({"ok": false, "issues": [{"code": "extension_confirm_required", "message_fa": "برای نصب افزونه اول باید قابلیت‌هاش رو ببینی و صریح تأیید کنی."}]}).to_string(),
            );
            return;
        }
        let ext_val = parsed.get("extension").cloned().unwrap_or_default();
        let mut ext: sanforge_core::systems::ExtensionRef = match serde_json::from_value(ext_val) {
            Ok(e) => e,
            Err(e) => {
                respond_json(
                    request,
                    400,
                    serde_json::json!({"ok": false, "error": format!("افزونه نامعتبر: {e}")})
                        .to_string(),
                );
                return;
            }
        };
        if ext.id.is_nil() {
            ext.id = Uuid::new_v4();
        }
        match ai::approved_install_record(&ext) {
            Ok(installed) => {
                let mut session = ai_session.lock().unwrap();
                let mut bus = bus.lock().unwrap();
                let tx = Transaction::human(
                    format!("نصب افزونهٔ «{}» با تأیید کاربر", installed.name_fa),
                    vec![Command::ExtensionSet {
                        extension: installed,
                    }],
                );
                match bus.execute(tx) {
                    Ok(changes) => {
                        session.audit(
                            "extension.install",
                            &format!("نصب افزونهٔ «{}» بعد از تأیید کاربر", ext.name_fa),
                            Some(changes.tx_id),
                            0.0,
                        );
                        let out = serde_json::json!({
                            "ok": true,
                            "changes": changes,
                            "state": bus.snapshot(),
                            "ai": ai_state_json(&session, key_store),
                        });
                        respond_json(request, 200, out.to_string());
                    }
                    Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
                }
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Post
        && (url == "/api/extensions/enable" || url == "/api/extensions/disable")
    {
        let enable = url == "/api/extensions/enable";
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let id = parsed
            .get("id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let Some(id) = id else {
            respond_json(
                request,
                400,
                serde_json::json!({"ok": false, "error": "شناسهٔ افزونه نامعتبره."}).to_string(),
            );
            return;
        };
        let mut session = ai_session.lock().unwrap();
        let mut bus = bus.lock().unwrap();
        let tx = Transaction::human(
            if enable {
                "فعال‌سازی افزونه"
            } else {
                "غیرفعال‌سازی افزونه"
            },
            vec![Command::ExtensionEnable {
                id,
                enabled: enable,
            }],
        );
        match bus.execute(tx) {
            Ok(changes) => {
                session.audit(
                    if enable {
                        "extension.enable"
                    } else {
                        "extension.disable"
                    },
                    if enable {
                        "فعال‌سازی افزونه توسط کاربر"
                    } else {
                        "غیرفعال‌سازی افزونه توسط کاربر"
                    },
                    Some(changes.tx_id),
                    0.0,
                );
                let out = serde_json::json!({
                    "ok": true,
                    "changes": changes,
                    "state": bus.snapshot(),
                    "ai": ai_state_json(&session, key_store),
                });
                respond_json(request, 200, out.to_string());
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Post && url == "/api/extensions/apply" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let id = parsed
            .get("id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let Some(id) = id else {
            respond_json(
                request,
                400,
                serde_json::json!({"ok": false, "error": "شناسهٔ افزونه نامعتبره."}).to_string(),
            );
            return;
        };
        let mut session = ai_session.lock().unwrap();
        let mut bus = bus.lock().unwrap();
        let ext = bus
            .ir()
            .systems
            .extensions
            .iter()
            .find(|e| e.id == id)
            .cloned();
        let Some(ext) = ext else {
            respond_json(
                request,
                422,
                serde_json::json!({"ok": false, "issues": [{"code": "extension_not_found", "message_fa": "این افزونه پیدا نشد؛ شاید قبلاً حذف شده."}]}).to_string(),
            );
            return;
        };
        let name = ext.name_fa.clone();
        match ai::extension_blueprint_transaction(&ext) {
            Ok(tx) => match bus.execute(tx) {
                Ok(changes) => {
                    session.audit(
                        "extension.apply",
                        &format!("اعمال دستورهای افزونهٔ «{name}»"),
                        Some(changes.tx_id),
                        0.0,
                    );
                    let out = serde_json::json!({
                        "ok": true,
                        "changes": changes,
                        "state": bus.snapshot(),
                        "ai": ai_state_json(&session, key_store),
                    });
                    respond_json(request, 200, out.to_string());
                }
                Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
            },
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Post && url == "/api/extensions/propose" {
        let body = read_body(&mut request);
        match serde_json::from_str::<sanforge_core::systems::ExtensionRef>(&body) {
            Ok(ext) => {
                let mut session = ai_session.lock().unwrap();
                match ai::propose_extension(&mut session, &ext) {
                    Ok(id) => {
                        let out = serde_json::json!({
                            "ok": true,
                            "proposal_id": id,
                            "ai": ai_state_json(&session, key_store),
                        });
                        respond_json(request, 200, out.to_string());
                    }
                    Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
                }
            }
            Err(e) => respond_json(
                request,
                400,
                serde_json::json!({"ok": false, "error": format!("افزونه نامعتبر: {e}")})
                    .to_string(),
            ),
        }
        return;
    }
    if method == Method::Post && url == "/api/extensions/remove" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let id = parsed
            .get("id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let Some(id) = id else {
            respond_json(
                request,
                400,
                serde_json::json!({"ok": false, "error": "شناسهٔ افزونه نامعتبره."}).to_string(),
            );
            return;
        };
        let mut session = ai_session.lock().unwrap();
        let mut bus = bus.lock().unwrap();
        let res = bus.execute(Transaction::human(
            "حذف افزونه",
            vec![Command::ExtensionDelete { id }],
        ));
        match res {
            Ok(changes) => {
                session.audit(
                    "extension.remove",
                    "حذف افزونه توسط کاربر",
                    Some(changes.tx_id),
                    0.0,
                );
                let out = serde_json::json!({
                    "ok": true,
                    "ai": ai_state_json(&session, key_store),
                    "bus": bus.snapshot(),
                    "state": bus.snapshot(),
                });
                respond_json(request, 200, out.to_string());
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Post && url == "/api/ai/chat" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(e) => {
                respond_json(request, 400, serde_json::json!({"ok": false, "error": format!("بدنهٔ درخواست خراب است: {e}")}).to_string());
                return;
            }
        };
        let incoming: Vec<AiMessage> =
            serde_json::from_value(parsed.get("messages").cloned().unwrap_or_default())
                .unwrap_or_default();
        let resume_request = parsed
            .get("resume")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if incoming.is_empty() && !resume_request {
            respond_json(
                request,
                400,
                serde_json::json!({"ok": false, "error": "پیام کاربر خالیه."}).to_string(),
            );
            return;
        }
        let selection = parsed.get("selection").and_then(|v| v.as_str());
        let screenshot = parsed.get("screenshot").and_then(|v| v.as_str());
        let settings = { ai_session.lock().unwrap().settings.clone() };
        let stopped = { ai_session.lock().unwrap().stopped };
        if stopped {
            respond_json(
                request,
                409,
                serde_json::json!({"ok": false, "error": "ایجنت متوقف شده؛ اول دکمهٔ ادامه رو بزن."}).to_string(),
            );
            return;
        }
        if ai_session.lock().unwrap().usage_usd >= settings.cost_cap_usd {
            ai_session.lock().unwrap().stopped = true;
            respond_json(
                request,
                409,
                serde_json::json!({"ok": false, "error": "سقف هزینهٔ این سشن پر شده؛ ایجنت متوقف شد."}).to_string(),
            );
            return;
        }
        let key = match key_store.get(&settings.provider) {
            Ok(Some(k)) => k,
            Ok(None) => {
                respond_json(request, 422, serde_json::json!({"ok": false, "error": "کلید API تنظیم نشده؛ کلیدت رو توی کی‌چین سیستم ذخیره کن."}).to_string());
                return;
            }
            Err(e) => {
                respond_json(
                    request,
                    422,
                    serde_json::json!({"ok": false, "error": e}).to_string(),
                );
                return;
            }
        };
        let (mut messages, rounds_total) = if resume_request {
            let mut session = ai_session.lock().unwrap();
            let Some(st) = session.resume.take() else {
                drop(session);
                respond_json(
                    request,
                    409,
                    serde_json::json!({"ok": false, "error": "ادامه‌ای در صف نیست؛ یک پیام تازه بفرست."}).to_string(),
                );
                return;
            };
            if let Some(plan) = session.plan.as_mut() {
                if plan.status == sanforge_core::ai::PlanStatus::Stopped {
                    plan.status = sanforge_core::ai::PlanStatus::Active;
                }
            }
            let mut msgs = st.messages;
            msgs.push(AiMessage::user("ادامه بعد از توقف"));
            (msgs, st.rounds_left.max(1))
        } else {
            let context = ai::scoped_context_summary(bus.lock().unwrap().ir(), selection);
            let system_prompt = format!(
                "تو ایجنت ساخت داخل SanForge هستی. فارسی انسانی و کوتاه جواب بده. فقط از ابزارهای تایپ‌شده استفاده کن؛ تغییرات از Command Bus رد می‌شن و حذف/تغییر گسترده خودکار برای تأیید کاربر می‌مونه. هیچ‌وقت بدون تست بوت نگو تمیزه. اول برای کارهای چندمرحله‌ای با ابزار plan.create برنامهٔ چک‌لیستی نشون بده. خلاصهٔ پروژه:\n{context}"
            );
            let mut messages = vec![AiMessage::system(system_prompt)];
            let mut incoming = incoming;
            if let Some(shot) = screenshot {
                if settings.vision_enabled {
                    if let Some(last_user) = incoming.iter_mut().rev().find(|m| m.role == "user") {
                        last_user.images.push(shot.to_string());
                    }
                }
            }
            messages.extend(incoming.into_iter().take(24));
            (messages, settings.max_tool_rounds as u32)
        };
        let tools = ai::tool_definitions();
        let mut steps: Vec<serde_json::Value> = Vec::new();
        let mut final_text = String::new();
        let mut error_message: Option<String> = None;
        let mut was_stopped = false;
        for round in 0..rounds_total {
            if ai_session.lock().unwrap().stopped {
                let mut session = ai_session.lock().unwrap();
                store_ai_resume(&mut session, &messages, rounds_total - round);
                was_stopped = true;
                error_message = Some("ایجنت توسط کاربر متوقف شد.".into());
                break;
            }
            let reply = match ai::call_provider(&settings, &key, &messages, &tools) {
                Ok(r) => r,
                Err(e) => {
                    error_message = Some(e);
                    break;
                }
            };
            {
                let mut session = ai_session.lock().unwrap();
                if let Err(e) = session.record_provider_usage(&reply.usage) {
                    error_message = Some(e);
                    break;
                }
                session.audit("provider.chat", "پاسخ مدل", None, reply.usage.cost_usd);
            }
            if !reply.text.trim().is_empty() {
                final_text = reply.text.clone();
                messages.push(AiMessage::assistant(reply.text.clone()));
            } else {
                messages.push(AiMessage::assistant("دارم ابزارها رو انجام می‌دم."));
            }
            if reply.tool_calls.is_empty() {
                break;
            }
            let mut call_stopped = false;
            for call in &reply.tool_calls {
                if ai_session.lock().unwrap().stopped {
                    let mut session = ai_session.lock().unwrap();
                    store_ai_resume(&mut session, &messages, rounds_total - round);
                    was_stopped = true;
                    error_message = Some("ایجنت توسط کاربر متوقف شد.".into());
                    call_stopped = true;
                    break;
                }
                let (result, step) = {
                    let mut session = ai_session.lock().unwrap();
                    let mut bus = bus.lock().unwrap();
                    let cat = catalog.lock().unwrap();
                    execute_ai_tool(&mut session, &mut bus, &cat, call)
                };
                steps.push(step);
                messages.push(AiMessage::user(format!(
                    "نتیجهٔ ابزار {}: {}",
                    call.name,
                    serde_json::to_string(&result).unwrap_or_default()
                )));
            }
            if call_stopped || error_message.is_some() {
                break;
            }
        }
        if !was_stopped {
            if let Ok(mut session) = ai_session.lock() {
                session.resume = None;
            }
        }
        let state = {
            let session = ai_session.lock().unwrap();
            ai_state_json(&session, key_store)
        };
        if let Some(err) = error_message {
            let out = serde_json::json!({"ok": false, "error": err, "steps": steps, "ai": state, "resumable": was_stopped});
            respond_json(request, 200, out.to_string());
        } else {
            let out = serde_json::json!({
                "ok": true,
                "reply": final_text,
                "steps": steps,
                "ai": state,
            });
            respond_json(request, 200, out.to_string());
        }
        return;
    }
    if method == Method::Get && url == "/api/validation/suite" {
        let bus = bus.lock().unwrap();
        let out = sanforge_core::validation::issue_summary(bus.ir());
        respond_json(request, 200, out.to_string());
        return;
    }
    if method == Method::Post && url == "/api/validation/fix" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let code = parsed.get("code").and_then(|v| v.as_str()).unwrap_or("");
        let node = parsed
            .get("node")
            .and_then(|v| v.as_str())
            .and_then(|x| Uuid::parse_str(x).ok());
        let bus_guard = bus.lock().unwrap();
        let issue = bus_guard
            .ir()
            .validate()
            .into_iter()
            .find(|i| i.code == code && (node.is_none() || i.node == node));
        let Some(issue) = issue else {
            respond_json(
                request,
                404,
                serde_json::json!({"ok": false, "error": "این مشکل پیدا نشد؛ شاید قبلاً درست شده."})
                    .to_string(),
            );
            return;
        };
        let _ = issue;
        let cmds = sanforge_core::validation::fix_all_commands(bus_guard.ir());
        if cmds.is_empty() {
            respond_json(request, 422, serde_json::json!({"ok": false, "error": "برای این مورد اصلاح خودکار امن وجود نداره؛ دستی درستش کن."}).to_string());
            return;
        }
        drop(bus_guard);
        let mut bus2 = bus.lock().unwrap();
        match bus2.execute(Transaction::human("اصلاح خودکار خطاها", cmds)) {
            Ok(changes) => {
                let out = serde_json::json!({"ok": true, "changes": changes, "state": bus2.snapshot(), "suite": sanforge_core::validation::issue_summary(bus2.ir())});
                respond_json(request, 200, out.to_string());
            }
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
    }
    if method == Method::Get && url == "/api/validation" {
        let bus = bus.lock().unwrap();
        let issues = bus.ir().validate();
        let out = serde_json::json!({"ok": issues.is_empty(), "issues": issues});
        respond_json(request, 200, out.to_string());
        return;
    }
    if method == Method::Get && url == "/api/balance" {
        let players = query_param(&raw_url, "players")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(10)
            .clamp(1, 1000);
        let bus = bus.lock().unwrap();
        let report = sanforge_core::balance::balance_report(bus.ir(), players);
        respond_json(
            request,
            200,
            serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".into()),
        );
        return;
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
        return;
    }
    if method == Method::Get && url == "/api/catalog/counts" {
        let cat = catalog.lock().unwrap();
        match cat.counts() {
            Ok(c) => respond_json(request, 200, serde_json::to_string(&c).unwrap()),
            Err(e) => respond_json(request, 500, serde_json::json!({"error": e}).to_string()),
        }
        return;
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
        return;
    }
    if method == Method::Get && url == "/api/catalog/categories" {
        let cat = catalog.lock().unwrap();
        match cat.categories_json() {
            Ok(body) => respond_json(request, 200, body),
            Err(e) => respond_json(request, 500, serde_json::json!({"error": e}).to_string()),
        }
        return;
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
        return;
    }
    if method == Method::Post && url == "/api/helpers/prefab" {
        let body = read_body(&mut request);
        let parsed: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
        let prefab_id = parsed
            .get("prefab_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok());
        let origin_v = parsed.get("origin");
        let origin = sanforge_core::Vec3::new(
            origin_v
                .and_then(|o| o.get("x"))
                .and_then(|v| v.as_f64())
                .unwrap_or(1500.0) as f32,
            origin_v
                .and_then(|o| o.get("y"))
                .and_then(|v| v.as_f64())
                .unwrap_or(-1680.0) as f32,
            origin_v
                .and_then(|o| o.get("z"))
                .and_then(|v| v.as_f64())
                .unwrap_or(15.0) as f32,
        );
        let mut bus_guard = bus.lock().unwrap();
        let res = if let Some(pid) = prefab_id {
            let count = bus_guard
                .ir()
                .systems
                .prefabs
                .iter()
                .find(|p| p.id == pid)
                .map(|p| p.items.len())
                .unwrap_or(0);
            let ids: Vec<Uuid> = (0..count).map(|_| Uuid::new_v4()).collect();
            sanforge_core::helpers::prefab_commands(bus_guard.ir(), pid, origin, &ids)
        } else {
            Err(vec![sanforge_core::Issue::new(
                "prefab_required",
                "پریفب انتخاب‌شده پیدا نشد.",
            )])
        };
        match res {
            Ok(cmds) => match bus_guard.execute(Transaction::human("گذاشتن پریفب", cmds))
            {
                Ok(changes) => {
                    let out = serde_json::json!({"ok": true, "changes": changes, "state": bus_guard.snapshot()});
                    respond_json(request, 200, out.to_string());
                }
                Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
            },
            Err(issues) => respond_json(request, 422, issues_json(&issues).to_string()),
        }
        return;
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
                return;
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
                    return;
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
        return;
    }
    if method == Method::Get && url == "/api/catalog/places" {
        let cat = catalog.lock().unwrap();
        match cat.places_json() {
            Ok(body) => respond_json(request, 200, body),
            Err(e) => respond_json(request, 500, serde_json::json!({"error": e}).to_string()),
        }
        return;
    }
    if method == Method::Get && url == "/api/catalog/interiors" {
        let cat = catalog.lock().unwrap();
        match cat.interiors_json() {
            Ok(body) => respond_json(request, 200, body),
            Err(e) => respond_json(request, 500, serde_json::json!({"error": e}).to_string()),
        }
        return;
    }
    if method == Method::Get && url == "/api/map/vector" {
        let resp = Response::from_string(mapdata::vector_json()).with_header(json_header());
        let _ = request.respond(resp);
        return;
    }
    if method == Method::Get && url == "/api/map/placements" {
        let resp = Response::from_string(mapdata::placements_json()).with_header(json_header());
        let _ = request.respond(resp);
        return;
    }
    if method == Method::Get && url == "/api/map/heightfield.bin" {
        let header = Header::from_bytes("Content-Type", "application/octet-stream").unwrap();
        let resp = Response::from_data(mapdata::heightfield_bytes()).with_header(header);
        let _ = request.respond(resp);
        return;
    }
    if method == Method::Get && url == "/api/map/landmask.bin" {
        let header = Header::from_bytes("Content-Type", "application/octet-stream").unwrap();
        let resp = Response::from_data(mapdata::landmask_bytes()).with_header(header);
        let _ = request.respond(resp);
        return;
    }
    if method == Method::Get && url == "/api/map/landuse-mask.bin" {
        let header = Header::from_bytes("Content-Type", "application/octet-stream").unwrap();
        let resp = Response::from_data(mapdata::landuse_mask_bytes()).with_header(header);
        let _ = request.respond(resp);
        return;
    }
    if method == Method::Get && url == "/api/perf/profile" {
        let body = sanforge_core::perf::profile_json();
        respond_json(request, 200, body);
        return;
    }
    if method == Method::Get && url == "/api/map/meta" {
        let meta: serde_json::Value =
            serde_json::from_str(mapdata::heightfield_meta_json()).unwrap_or(serde_json::json!({}));
        respond_json(request, 200, meta.to_string());
        return;
    }
    if method == Method::Get && url == "/api/provenance" {
        respond_json(request, 200, mapdata::provenance_json().to_string());
        return;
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
            return;
        }
        let cache_dir = texture_cache_dir();
        let requested_level = query_param(&raw_url, "level").and_then(|v| v.parse::<u8>().ok());
        let loaded = match requested_level {
            Some(level) if level > 0 => {
                realgta::load_gta_texture_level(Path::new(&path), &txd, &texture, level)
                    .map(|tex| (tex, false))
            }
            _ => realgta::load_gta_texture_cached(Path::new(&path), &txd, &texture, &cache_dir),
        };
        match loaded {
            Ok((tex, from_cache)) => {
                let alpha_mode = sanforge_core::txd::classify_alpha_mode(&tex.rgba);
                let resp = Response::from_data(tex.rgba)
                    .with_header(
                        Header::from_bytes("Content-Type", "application/octet-stream".as_bytes())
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
                        "X-Texture-Alpha-Mode",
                        alpha_mode.to_string(),
                    ))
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
        return;
    }
    if method == Method::Get && url == "/api/gta/col" {
        let path = query_param(&raw_url, "path").unwrap_or_default();
        let name = query_param(&raw_url, "name").unwrap_or_default();
        if path.trim().is_empty() || name.trim().is_empty() {
            respond_json(
                request,
                400,
                serde_json::json!({
                    "ok": false,
                    "code": "bad_request",
                    "error": "path and name are required"
                })
                .to_string(),
            );
            return;
        }
        match realgta::read_gta_col_bounds(Path::new(&path), &name) {
            Ok(bounds) => respond_json(
                request,
                200,
                serde_json::json!({ "ok": true, "bounds": bounds }).to_string(),
            ),
            Err(detail) => respond_json(
                request,
                404,
                serde_json::json!({
                    "ok": false,
                    "code": "not_found",
                    "error": "COL bounds not found",
                    "detail": detail
                })
                .to_string(),
            ),
        }
        return;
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
                return;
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
                serde_json::json!({"ok": false, "error": "مسیر پوشهٔ GTA را وارد کن."}).to_string(),
            );
            return;
        }
        if url == "/api/gta/connect" {
            let report = realmap::validate_gta_folder(Path::new(path));
            let status = if report.valid { 200 } else { 422 };
            let out = serde_json::json!({"ok": report.valid, "report": report});
            respond_json(request, status, out.to_string());
            return;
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
        return;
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
        return;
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
                    return;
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
        return;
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
        return;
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
        return;
    }
    if method == Method::Post {
        respond_json(
            request,
            404,
            serde_json::json!({"ok": false, "error": "not found"}).to_string(),
        );
        return;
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

/// Runs the local SanForge HTTP bridge on 127.0.0.1:<port> (port 0 = pick a
/// free port). Blocks until the socket stops. Returns the bound port.
pub fn run_blocking(dist: PathBuf, port: u16) -> std::io::Result<u16> {
    let bus = Arc::new(Mutex::new(CommandBus::new(Ir::new("پروژهٔ بدون نام"))));
    let catalog = Arc::new(Mutex::new(Catalog::open().expect("open catalog")));
    let ai_session = Arc::new(Mutex::new(AiSession::default()));
    let managed_server: Arc<Mutex<Option<ManagedServer>>> = Arc::new(Mutex::new(None));
    let key_store: Arc<dyn KeyStore> =
        if std::env::var("SANFORGE_KEYRING_BACKEND").as_deref() == Ok("memory") {
            // Test-only ephemeral keyring for automated local fixture runs; the
            // default production path is the real OS keyring (SystemKeyStore).
            Arc::new(MemoryKeyStore::default())
        } else {
            Arc::new(SystemKeyStore)
        };
    let server = Server::http(("127.0.0.1", port))
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::AddrInUse, e.to_string()))?;
    let bound = server
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .unwrap_or(port);
    println!(
        "sanforge-server http://127.0.0.1:{bound} dist={}",
        dist.display()
    );

    for request in server.incoming_requests() {
        let dist_c = dist.clone();
        let bus_c = bus.clone();
        let catalog_c = catalog.clone();
        let ai_c = ai_session.clone();
        let key_store_c = key_store.clone();
        let managed_c = managed_server.clone();
        std::thread::spawn(move || {
            handle_request(
                request,
                &dist_c,
                &bus_c,
                &catalog_c,
                &ai_c,
                key_store_c.as_ref(),
                &managed_c,
            );
        });
    }
    Ok(bound)
}

/// Starts the HTTP bridge on a background thread. Returns the bound port and
/// the thread handle (used by the Tauri desktop shell).
pub fn spawn_server(
    dist: PathBuf,
    port: u16,
) -> std::io::Result<(u16, std::thread::JoinHandle<()>)> {
    // Bind synchronously so the port is known before the caller opens a window.
    let bus = Arc::new(Mutex::new(CommandBus::new(Ir::new("پروژهٔ بدون نام"))));
    let catalog = Arc::new(Mutex::new(Catalog::open().expect("open catalog")));
    let ai_session = Arc::new(Mutex::new(AiSession::default()));
    let managed_server: Arc<Mutex<Option<ManagedServer>>> = Arc::new(Mutex::new(None));
    let key_store: Arc<dyn KeyStore> =
        if std::env::var("SANFORGE_KEYRING_BACKEND").as_deref() == Ok("memory") {
            Arc::new(MemoryKeyStore::default())
        } else {
            Arc::new(SystemKeyStore)
        };
    let server = Server::http(("127.0.0.1", port))
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::AddrInUse, e.to_string()))?;
    let bound = server
        .server_addr()
        .to_ip()
        .map(|a| a.port())
        .unwrap_or(port);
    let handle = std::thread::spawn(move || {
        for request in server.incoming_requests() {
            let dist_c = dist.clone();
            let bus_c = bus.clone();
            let catalog_c = catalog.clone();
            let ai_c = ai_session.clone();
            let key_store_c = key_store.clone();
            let managed_c = managed_server.clone();
            std::thread::spawn(move || {
                handle_request(
                    request,
                    &dist_c,
                    &bus_c,
                    &catalog_c,
                    &ai_c,
                    key_store_c.as_ref(),
                    &managed_c,
                );
            });
        }
    });
    Ok((bound, handle))
}
