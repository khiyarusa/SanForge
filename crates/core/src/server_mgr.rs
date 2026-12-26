//! Stage 49: managed local test server (start/stop, live log, console command
//! and player list where the server logs support it). Uses the same pinned
//! toolchain as the boot-test harness; servers run on a free UDP port and are
//! cleaned up on stop.

use crate::boot::Toolchain;
use crate::codegen::{self, ExportOptions};
use crate::ir::{Ir, Target};
use serde::Serialize;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::{Duration, Instant};
use uuid::Uuid;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct PlayerInfo {
    pub name: String,
    pub id: Option<u32>,
}

pub struct ManagedServer {
    child: Child,
    stdin: Option<ChildStdin>,
    pub log_path: PathBuf,
    pub run_dir: PathBuf,
    pub target: Target,
    pub port: u16,
    pub started_ms: u64,
}

fn copy_dir_all(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let dest = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&entry.path(), &dest)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

fn free_udp_port() -> u16 {
    let base = 18600 + ((std::process::id() % 600) as u16);
    for offset in 0..60 {
        let port = base + offset * 2;
        if let Ok(sock) = UdpSocket::bind(("127.0.0.1", port)) {
            drop(sock);
            return port;
        }
    }
    base
}

fn write_package(dir: &Path, pkg: &codegen::ExportPackage) -> Result<(), String> {
    for file in &pkg.files {
        let path = dir.join(&file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&path, &file.content).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[allow(clippy::needless_late_init)]
impl ManagedServer {
    pub fn start(ir: &Ir, target: Target) -> Result<Self, String> {
        let tc = Toolchain::from_env()
            .ok_or("ابزار سرور تست پیدا نشد؛ اول scripts/setup_toolchain.sh رو اجرا کن.")?;
        let pkg = codegen::generate(ir, &ExportOptions::with_target(target)).map_err(|issues| {
            issues
                .first()
                .map(|i| i.message_fa.clone())
                .unwrap_or_else(|| "پروژه قبل از اجرا اعتبارسنجی نشد.".into())
        })?;
        if !tc.pawncc.is_file() {
            return Err("کامپایلر pawncc پیدا نشد.".into());
        }
        let tmp_base = if Path::new("/tmp").is_dir() {
            PathBuf::from("/tmp")
        } else {
            std::env::temp_dir()
        };
        let export_dir = tmp_base.join(format!("sf-ui-export-{}", Uuid::new_v4()));
        let run_dir = tmp_base.join(format!("sf-ui-run-{}", Uuid::new_v4()));
        let _ = fs::remove_dir_all(&run_dir);
        let result = (|| -> Result<Self, String> {
            write_package(&export_dir, &pkg)?;
            let port = free_udp_port();
            let log_path;
            let child;
            match target {
                Target::OpenMp => {
                    fs::create_dir_all(run_dir.join("gamemodes")).map_err(|e| e.to_string())?;
                    copy_dir_all(&tc.omp_dir.join("components"), &run_dir.join("components"))
                        .map_err(|e| e.to_string())?;
                    fs::copy(tc.omp_dir.join("omp-server"), run_dir.join("omp-server"))
                        .map_err(|e| e.to_string())?;
                    let amx = export_dir.join(format!("gamemodes/{}.amx", pkg.gamemode_slug));
                    // Compile with pinned pawncc.
                    let mut cc = Command::new(&tc.pawncc);
                    if let Some(lib) = &tc.pawncc_lib {
                        let prev = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
                        cc.env("LD_LIBRARY_PATH", format!("{}:{prev}", lib.display()));
                    }
                    if let Some(runner) = &tc.runner {
                        // Reuse runner wrapper through a small shell-free proxy:
                        let mut cmd = Command::new(runner);
                        if let Some(sr) = &tc.runner_sysroot {
                            cmd.arg("-L").arg(sr);
                        }
                        cmd.arg(&tc.pawncc);
                        let prev = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
                        if let Some(lib) = &tc.pawncc_lib {
                            cmd.env("LD_LIBRARY_PATH", format!("{}:{prev}", lib.display()));
                        }
                        cmd.arg(export_dir.join(format!("gamemodes/{}.pwn", pkg.gamemode_slug)))
                            .arg(format!("-i{}", export_dir.join("includes").display()))
                            .arg(format!("-o{}", amx.display()))
                            .current_dir(&export_dir)
                            .stdout(Stdio::null())
                            .stderr(Stdio::null());
                        let status = cmd.status().map_err(|e| format!("اجرای pawncc نشد: {e}"))?;
                        if !status.success() || !amx.is_file() {
                            return Err("کامپایل گیم‌مود برای اجرا خطا داد.".into());
                        }
                    } else {
                        cc.arg(export_dir.join(format!("gamemodes/{}.pwn", pkg.gamemode_slug)))
                            .arg(format!("-i{}", export_dir.join("includes").display()))
                            .arg(format!("-o{}", amx.display()))
                            .current_dir(&export_dir)
                            .stdout(Stdio::null())
                            .stderr(Stdio::null());
                        let status = cc.status().map_err(|e| format!("اجرای pawncc نشد: {e}"))?;
                        if !status.success() || !amx.is_file() {
                            return Err("کامپایل گیم‌مود برای اجرا خطا داد.".into());
                        }
                    }
                    fs::copy(
                        &amx,
                        run_dir.join(format!("gamemodes/{}.amx", pkg.gamemode_slug)),
                    )
                    .map_err(|e| e.to_string())?;
                    let cfg_raw = fs::read_to_string(export_dir.join("config.json"))
                        .map_err(|e| e.to_string())?;
                    let mut cfg: serde_json::Value =
                        serde_json::from_str(&cfg_raw).map_err(|e| e.to_string())?;
                    cfg["announce"] = serde_json::json!(false);
                    cfg["network"]["port"] = serde_json::json!(port);
                    fs::write(
                        run_dir.join("config.json"),
                        serde_json::to_string_pretty(&cfg).unwrap_or(cfg_raw),
                    )
                    .map_err(|e| e.to_string())?;
                    log_path = run_dir.join("log.txt");
                    let mut cmd = tc.runner_command(&run_dir.join("omp-server"));
                    cmd.current_dir(&run_dir)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null());
                    child = cmd.spawn().map_err(|e| format!("اجرای open.mp نشد: {e}"))?;
                }
                Target::Classic => {
                    copy_dir_all(&tc.classic_dir, &run_dir).map_err(|e| e.to_string())?;
                    let amx = export_dir.join(format!("gamemodes/{}.amx", pkg.gamemode_slug));
                    let cc = tc.pawncc_command_public();
                    let mut cc = cc;
                    cc.arg(export_dir.join(format!("gamemodes/{}.pwn", pkg.gamemode_slug)))
                        .arg(format!("-i{}", export_dir.join("includes").display()))
                        .arg(format!("-o{}", amx.display()))
                        .current_dir(&export_dir)
                        .stdout(Stdio::null())
                        .stderr(Stdio::null());
                    let status = cc.status().map_err(|e| format!("اجرای pawncc نشد: {e}"))?;
                    if !status.success() || !amx.is_file() {
                        return Err("کامپایل گیم‌مود برای اجرا خطا داد.".into());
                    }
                    fs::copy(
                        &amx,
                        run_dir.join(format!("gamemodes/{}.amx", pkg.gamemode_slug)),
                    )
                    .map_err(|e| e.to_string())?;
                    let cfg = fs::read_to_string(export_dir.join("server.cfg"))
                        .map_err(|e| e.to_string())?;
                    let cfg = cfg
                        .lines()
                        .map(|l| {
                            if l.starts_with("port ") {
                                format!("port {port}")
                            } else if l.starts_with("rcon_password ") {
                                "rcon_password sf_dev_only".to_string()
                            } else {
                                l.to_string()
                            }
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    fs::write(run_dir.join("server.cfg"), cfg + "\n").map_err(|e| e.to_string())?;
                    for stale in ["server_log.txt", "log.txt"] {
                        let _ = fs::remove_file(run_dir.join(stale));
                    }
                    log_path = run_dir.join("server_log.txt");
                    let mut cmd = tc.runner_command(&run_dir.join("samp03svr"));
                    cmd.current_dir(&run_dir)
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null());
                    child = cmd
                        .spawn()
                        .map_err(|e| format!("اجرای SA-MP کلاسیک نشد: {e}"))?;
                }
            }
            let mut child = child;
            let stdin = child.stdin.take();
            let mut mgr = Self {
                child,
                stdin,
                log_path,
                run_dir: run_dir.clone(),
                target,
                port,
                started_ms: Instant::now().elapsed().as_millis() as u64,
            };
            // Wait up to 12s for the gamemode initialized line.
            let started = Instant::now();
            let mut ready = false;
            let mut failure = None;
            while started.elapsed() < Duration::from_secs(12) {
                std::thread::sleep(Duration::from_millis(100));
                let log = mgr.read_log(200);
                let lower = log.to_lowercase();
                if lower.contains("run time error")
                    || lower.contains("script error")
                    || lower.contains("failed to load")
                {
                    failure = Some("سرور خطای اجرا داد؛ لاگ رو ببین.".to_string());
                    break;
                }
                if log.contains("[SanForge] gamemode initialized") {
                    ready = true;
                    break;
                }
                if let Ok(Some(status)) = mgr.child.try_wait() {
                    failure = Some(format!("سرور زودتر بسته شد ({status})."));
                    break;
                }
            }
            if !ready {
                let tail = mgr.read_log(12);
                let _ = mgr.child.kill();
                let _ = mgr.child.wait();
                return Err(format!(
                    "{} {}",
                    failure.unwrap_or_else(|| "مهلت بالا اومدن سرور تموم شد.".into()),
                    tail
                ));
            }
            Ok(mgr)
        })();
        let _ = fs::remove_dir_all(&export_dir);
        if result.is_err() {
            let _ = fs::remove_dir_all(&run_dir);
        }
        result
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.run_dir);
    }

    pub fn read_log(&self, max_lines: usize) -> String {
        match fs::read_to_string(&self.log_path) {
            Ok(text) => {
                let lines: Vec<&str> = text.lines().collect();
                let start = lines.len().saturating_sub(max_lines);
                lines[start..].join("\n")
            }
            Err(_) => String::new(),
        }
    }

    pub fn log_size(&self) -> u64 {
        fs::metadata(&self.log_path).map(|m| m.len()).unwrap_or(0)
    }

    pub fn log_tail_from(&self, offset: u64) -> (u64, String) {
        let Ok(mut file) = fs::File::open(&self.log_path) else {
            return (offset, String::new());
        };
        let _ = file.seek(SeekFrom::Start(offset));
        let mut buf = String::new();
        let _ = file.read_to_string(&mut buf);
        (offset + buf.len() as u64, buf)
    }

    pub fn send_command(&mut self, command: &str) -> Result<(), String> {
        let Some(stdin) = self.stdin.as_mut() else {
            return Err("ورودی کنسول سرور باز نیست.".into());
        };
        let clean = command.trim();
        if clean.is_empty() {
            return Err("دستور خالیه.".into());
        }
        if clean.chars().any(|c| c == '\n' || c == '\r') {
            return Err("دستور کنسول نباید چندخطی باشه.".into());
        }
        writeln!(stdin, "{clean}").map_err(|e| format!("ارسال دستور به سرور نشد: {e}"))?;
        stdin
            .flush()
            .map_err(|e| format!("ارسال دستور به سرور نشد: {e}"))?;
        Ok(())
    }

    pub fn players_from_log(&self) -> Vec<PlayerInfo> {
        parse_players_from_log(&self.read_log(500))
    }
}

/// Extracts player join/leave lines from SA-MP / open.mp logs where present.
pub fn parse_players_from_log(log: &str) -> Vec<PlayerInfo> {
    let mut joined: Vec<String> = Vec::new();
    for line in log.lines() {
        let body = line.split_once("] ").map(|(_, b)| b).unwrap_or(line).trim();
        let lower = body.to_lowercase();
        if lower.contains("has joined the server") || lower.contains("is joining the game") {
            let name = body
                .split(" has joined the server")
                .next()
                .unwrap_or(body)
                .split(" is joining the game")
                .next()
                .unwrap_or(body)
                .trim()
                .to_string();
            if !name.is_empty() && name.len() < 32 && !joined.contains(&name) {
                joined.push(name);
            }
        } else if lower.contains("has left the server") {
            let name = body
                .split(" has left the server")
                .next()
                .unwrap_or("")
                .trim();
            joined.retain(|p| p != name);
        }
    }
    joined
        .into_iter()
        .map(|name| PlayerInfo { name, id: None })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_player_join_and_leave_lines() {
        let log = "[12:00:01] Ali has joined the server (0:127.0.0.1)\n[12:00:05] Sara has joined the server (1:127.0.0.1)\n[12:00:09] Ali has left the server (0:1)\n";
        let players = parse_players_from_log(log);
        assert_eq!(players.len(), 1);
        assert_eq!(players[0].name, "Sara");
        assert!(parse_players_from_log("").is_empty());
    }
}
