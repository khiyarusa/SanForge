//! Compile + boot test harness for exported packages (stage 08).
//!
//! Compiles with pinned pawncc 3.10.10, boots a real headless server on a
//! local test port, waits for the gamemode-loaded log line, and fails on
//! Runtime Error 19 / script errors / missing plugins. Works for both the
//! primary open.mp target and the SA-MP classic compatibility target.

use crate::codegen::{self, ExportOptions};
use crate::ir::{Ir, Target};
use crate::pins;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Read;
use std::net::UdpSocket;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use uuid::Uuid;

pub const OMP_LOADED_LINE: &str = "[SanForge] gamemode initialized";
pub const CLASSIC_LOADED_LINE: &str = "[SanForge] gamemode initialized";

#[derive(Debug, Clone)]
pub struct Toolchain {
    pub pawncc: PathBuf,
    pub pawncc_lib: Option<PathBuf>,
    pub runner: Option<PathBuf>,
    pub runner_sysroot: Option<PathBuf>,
    pub omp_dir: PathBuf,
    pub classic_dir: PathBuf,
}

fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var(key)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .map(PathBuf::from)
}

impl Toolchain {
    /// Resolves toolchain paths from env vars, falling back to the pinned
    /// local workspace toolchain directory.
    pub fn from_env() -> Option<Self> {
        let base = std::env::var("SANFORGE_TOOLCHAIN")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var("HOME")
                    .ok()
                    .map(|h| PathBuf::from(h).join("workspace/sanforge-tmp/toolchain"))
            });
        let pawncc = env_path("SANFORGE_PAWNCC").or_else(|| {
            base.as_ref()
                .map(|b| b.join("pawnc-3.10.10-linux/bin/pawncc"))
        })?;
        let pawncc_lib = env_path("SANFORGE_PAWNCC_LIB")
            .or_else(|| base.as_ref().map(|b| b.join("pawnc-3.10.10-linux/lib")));
        let omp_dir =
            env_path("SANFORGE_OMP_DIR").or_else(|| base.as_ref().map(|b| b.join("Server")))?;
        let classic_dir = env_path("SANFORGE_CLASSIC_DIR")
            .or_else(|| base.as_ref().map(|b| b.join("samp-classic/samp03")))?;
        if !pawncc.is_file()
            || !omp_dir.join("omp-server").is_file()
            || !classic_dir.join("samp03svr").is_file()
        {
            return None;
        }
        Some(Self {
            pawncc,
            pawncc_lib: pawncc_lib.filter(|p| p.is_dir()),
            runner: env_path("SANFORGE_RUNNER"),
            runner_sysroot: env_path("SANFORGE_RUNNER_SYSROOT"),
            omp_dir,
            classic_dir,
        })
    }

    pub(crate) fn pawncc_command_public(&self) -> Command {
        self.pawncc_command()
    }

    pub(crate) fn runner_command(&self, exe: &Path) -> Command {
        if let Some(runner) = &self.runner {
            let mut cmd = Command::new(runner);
            if let Some(sysroot) = &self.runner_sysroot {
                cmd.arg("-L").arg(sysroot);
            }
            cmd.arg(exe);
            cmd
        } else {
            Command::new(exe)
        }
    }

    fn pawncc_command(&self) -> Command {
        let mut cmd = self.runner_command(&self.pawncc);
        if let Some(lib) = &self.pawncc_lib {
            let prev = std::env::var("LD_LIBRARY_PATH").unwrap_or_default();
            let joined = if prev.is_empty() {
                lib.display().to_string()
            } else {
                format!("{}:{prev}", lib.display())
            };
            cmd.env("LD_LIBRARY_PATH", joined);
        }
        cmd
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootReport {
    pub target: String,
    pub ok: bool,
    pub message_fa: String,
    pub compile_ok: bool,
    pub compile_warnings: Vec<String>,
    pub compile_excerpt: Vec<String>,
    pub boot_ok: bool,
    pub log_excerpt: Vec<String>,
    pub versions: serde_json::Value,
    pub duration_ms: u64,
}

fn boot_temp_root() -> PathBuf {
    // Prefer /tmp so 32-bit binaries under qemu see small inode numbers.
    let tmp = PathBuf::from("/tmp");
    if tmp.is_dir() {
        tmp
    } else {
        std::env::temp_dir()
    }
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
    if let Ok(p) = std::env::var("SANFORGE_BOOT_PORT") {
        if let Ok(port) = p.parse::<u16>() {
            return port;
        }
    }
    let base = 17600 + ((std::process::id() % 800) as u16);
    for offset in 0..50 {
        let port = base + offset * 2;
        if let Ok(sock) = UdpSocket::bind(("127.0.0.1", port)) {
            drop(sock);
            return port;
        }
    }
    base
}

fn excerpt_from(text: &str, max_lines: usize) -> Vec<String> {
    let lines: Vec<String> = text
        .lines()
        .map(|l| l.trim_end().chars().take(240).collect::<String>())
        .filter(|l| !l.trim().is_empty())
        .collect();
    if lines.len() <= max_lines {
        lines
    } else {
        lines[lines.len() - max_lines..].to_vec()
    }
}

fn failure_patterns(target: Target) -> &'static [&'static str] {
    match target {
        Target::OpenMp => &[
            "run time error",
            "runtime error",
            "script error",
            "failed to load",
            "unable to start",
            "error loading",
            "missing plugin",
        ],
        Target::Classic => &[
            "run time error",
            "script error",
            "unable to start server",
            "failed (",
            "error loading",
            "missing plugin",
        ],
    }
}

fn has_failure(lines: &str, target: Target) -> Option<String> {
    let lower = lines.to_lowercase();
    for pat in failure_patterns(target) {
        if lower.contains(pat) {
            return Some((*pat).to_string());
        }
    }
    None
}

fn write_export_dir(dir: &Path, pkg: &codegen::ExportPackage) -> Result<(), String> {
    for file in &pkg.files {
        let path = dir.join(&file.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("ساخت پوشهٔ خروجی نشد: {e}"))?;
        }
        fs::write(&path, &file.content).map_err(|e| format!("نوشتن فایل خروجی نشد: {e}"))?;
    }
    Ok(())
}

fn compile_package(
    tc: &Toolchain,
    export_dir: &Path,
    target: Target,
    slug: &str,
) -> Result<(bool, Vec<String>, Vec<String>, PathBuf), String> {
    let pwn = export_dir.join(format!("gamemodes/{slug}.pwn"));
    let amx = export_dir.join(format!("gamemodes/{slug}.amx"));
    let includes = export_dir.join("includes");
    let mut cmd = tc.pawncc_command();
    cmd.arg(&pwn)
        .arg(format!("-i{}", includes.display()))
        .arg(format!("-o{}", amx.display()))
        .current_dir(export_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let output = cmd
        .output()
        .map_err(|e| format!("اجرای pawncc ممکن نشد: {e}"))?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let warnings: Vec<String> = combined
        .lines()
        .filter(|l| l.to_lowercase().contains("warning"))
        .map(|l| l.trim().chars().take(200).collect())
        .collect();
    let mut ok = output.status.success() && amx.is_file();
    if target == Target::Classic && !combined.to_lowercase().contains("error") {
        ok = output.status.success() && amx.is_file();
    }
    Ok((ok, warnings, excerpt_from(&combined, 18), amx))
}

fn boot_openmp(
    tc: &Toolchain,
    export_dir: &Path,
    slug: &str,
    port: u16,
) -> Result<(bool, Vec<String>), String> {
    let run_dir = boot_temp_root().join(format!("sf-run-omp-{}", Uuid::new_v4()));
    let result = (|| -> Result<(bool, Vec<String>), String> {
        fs::create_dir_all(run_dir.join("gamemodes")).map_err(|e| e.to_string())?;
        copy_dir_all(&tc.omp_dir.join("components"), &run_dir.join("components"))
            .map_err(|e| e.to_string())?;
        fs::copy(tc.omp_dir.join("omp-server"), run_dir.join("omp-server"))
            .map_err(|e| e.to_string())?;
        let amx = export_dir.join(format!("gamemodes/{slug}.amx"));
        fs::copy(&amx, run_dir.join(format!("gamemodes/{slug}.amx"))).map_err(|e| e.to_string())?;
        let cfg_raw =
            fs::read_to_string(export_dir.join("config.json")).map_err(|e| e.to_string())?;
        let mut cfg: serde_json::Value =
            serde_json::from_str(&cfg_raw).map_err(|e| e.to_string())?;
        cfg["announce"] = serde_json::json!(false);
        cfg["network"]["port"] = serde_json::json!(port);
        fs::write(
            run_dir.join("config.json"),
            serde_json::to_string_pretty(&cfg).unwrap_or(cfg_raw),
        )
        .map_err(|e| e.to_string())?;

        let mut cmd = tc.runner_command(&run_dir.join("omp-server"));
        cmd.current_dir(&run_dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("اجرای open.mp ممکن نشد: {e}"))?;
        let log_path = run_dir.join("log.txt");
        let started = Instant::now();
        let mut found = false;
        let mut failure: Option<String> = None;
        let mut exited: Option<String> = None;
        while started.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(80));
            let log = fs::read_to_string(&log_path).unwrap_or_default();
            if has_failure(&log, Target::OpenMp).is_none() && log.contains(OMP_LOADED_LINE) {
                found = true;
                break;
            }
            if let Some(hit) = has_failure(&log, Target::OpenMp) {
                failure = Some(hit);
                break;
            }
            if let Ok(Some(status)) = child.try_wait() {
                exited = Some(format!("سرور زودتر بسته شد ({status})"));
                break;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        let log = fs::read_to_string(&log_path).unwrap_or_default();
        let excerpt = excerpt_from(&log, 22);
        let ok = found && failure.is_none() && exited.is_none();
        if !ok && found {
            return Ok((false, excerpt));
        }
        if !found {
            let reason = failure
                .or(exited)
                .unwrap_or_else(|| "مهلت تست بوت تموم شد".to_string());
            let mut lines = vec![format!("دلیل: {reason}")];
            lines.extend(excerpt);
            return Ok((false, lines));
        }
        Ok((ok, excerpt))
    })();
    let _ = fs::remove_dir_all(&run_dir);
    result
}

fn boot_classic(
    tc: &Toolchain,
    export_dir: &Path,
    slug: &str,
    port: u16,
) -> Result<(bool, Vec<String>), String> {
    let run_dir = boot_temp_root().join(format!("sf-run-cl-{}", Uuid::new_v4()));
    let result = (|| -> Result<(bool, Vec<String>), String> {
        fs::create_dir_all(run_dir.join("gamemodes")).map_err(|e| e.to_string())?;
        copy_dir_all(&tc.classic_dir, &run_dir).map_err(|e| e.to_string())?;
        let amx = export_dir.join(format!("gamemodes/{slug}.amx"));
        fs::copy(&amx, run_dir.join(format!("gamemodes/{slug}.amx"))).map_err(|e| e.to_string())?;
        let cfg = fs::read_to_string(export_dir.join("server.cfg")).map_err(|e| e.to_string())?;
        let cfg = cfg
            .lines()
            .map(|line| {
                if line.starts_with("port ") {
                    format!("port {port}")
                } else if line.starts_with("rcon_password ") {
                    "rcon_password sf_boot_test_only".to_string()
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        fs::write(run_dir.join("server.cfg"), cfg + "\n").map_err(|e| e.to_string())?;
        for stale in ["server_log.txt", "log.txt"] {
            let _ = fs::remove_file(run_dir.join(stale));
        }

        let mut cmd = tc.runner_command(&run_dir.join("samp03svr"));
        cmd.current_dir(&run_dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("اجرای سرور کلاسیک ممکن نشد: {e}"))?;
        let log_path = run_dir.join("server_log.txt");
        let started = Instant::now();
        let mut found = false;
        let mut failure: Option<String> = None;
        let mut exited: Option<String> = None;
        while started.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(80));
            let log = fs::read_to_string(&log_path).unwrap_or_default();
            if has_failure(&log, Target::Classic).is_none() && log.contains(CLASSIC_LOADED_LINE) {
                found = true;
                break;
            }
            if let Some(hit) = has_failure(&log, Target::Classic) {
                failure = Some(hit);
                break;
            }
            if let Ok(Some(status)) = child.try_wait() {
                exited = Some(format!("سرور زودتر بسته شد ({status})"));
                break;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
        let log = fs::read_to_string(&log_path).unwrap_or_default();
        let excerpt = excerpt_from(&log, 22);
        if has_failure(&log, Target::Classic).is_none() && found {
            return Ok((true, excerpt));
        }
        let mut lines = Vec::new();
        if let Some(reason) = failure.or(exited) {
            lines.push(format!("دلیل: {reason}"));
        } else {
            lines.push("دلیل: مهلت تست بوت تموم شد".to_string());
        }
        lines.extend(excerpt);
        Ok((false, lines))
    })();
    let _ = fs::remove_dir_all(&run_dir);
    result
}

fn target_name(target: Target) -> &'static str {
    match target {
        Target::OpenMp => "openmp",
        Target::Classic => "classic",
    }
}

/// Runs validation -> codegen -> pawncc compile -> real headless server boot.
pub fn boot_test(ir: &Ir, options: &ExportOptions) -> BootReport {
    let started = Instant::now();
    let target = options.target;
    let versions = serde_json::json!({
        "openMp": pins::OPENMP_SERVER_VERSION,
        "pawncc": pins::PAWNCC_VERSION,
        "classicServer": "0.3.7-R2-2-1"
    });
    let base = |ok: bool, message_fa: String| BootReport {
        target: target_name(target).to_string(),
        ok,
        message_fa,
        compile_ok: false,
        compile_warnings: vec![],
        compile_excerpt: vec![],
        boot_ok: false,
        log_excerpt: vec![],
        versions: versions.clone(),
        duration_ms: started.elapsed().as_millis() as u64,
    };

    let Some(tc) = Toolchain::from_env() else {
        return base(
            false,
            "ابزار تست بوت پیدا نشد؛ اول scripts/setup_toolchain.sh رو اجرا کن تا سرورهای پین‌شده آماده بشن.".into(),
        );
    };

    let pkg = match codegen::generate(ir, options) {
        Ok(p) => p,
        Err(issues) => {
            let msg = issues
                .first()
                .map(|i| i.message_fa.clone())
                .unwrap_or_else(|| "پروژه قبل از خروجی اعتبارسنجی نشد.".into());
            return base(false, format!("اعتبارسنجی رد شد: {msg}"));
        }
    };

    let export_dir = boot_temp_root().join(format!("sf-export-{}", Uuid::new_v4()));
    let result = (|| -> BootReport {
        if let Err(e) = write_export_dir(&export_dir, &pkg) {
            return base(false, e);
        }
        let mut report = base(false, String::new());
        let (compile_ok, warnings, compile_excerpt, _amx) =
            match compile_package(&tc, &export_dir, target, &pkg.gamemode_slug) {
                Ok(v) => v,
                Err(e) => {
                    report.message_fa = e;
                    return report;
                }
            };
        report.compile_ok = compile_ok && warnings.is_empty();
        report.compile_warnings = warnings.clone();
        report.compile_excerpt = compile_excerpt;
        if !compile_ok {
            report.message_fa = "کامپایل با pawncc خطا داد؛ خروجی کامپایل رو ببین.".into();
            return report;
        }
        if !warnings.is_empty() {
            report.message_fa = format!(
                "کامپایل هشدار داد ({} هشدار)؛ طبق قانون پروژه هشدارها هم باید صفر بشن.",
                warnings.len()
            );
            return report;
        }
        let port = free_udp_port();
        let boot = match target {
            Target::OpenMp => boot_openmp(&tc, &export_dir, &pkg.gamemode_slug, port),
            Target::Classic => boot_classic(&tc, &export_dir, &pkg.gamemode_slug, port),
        };
        match boot {
            Ok((boot_ok, excerpt)) => {
                report.boot_ok = boot_ok;
                report.log_excerpt = excerpt;
                report.ok = boot_ok;
                report.message_fa = if boot_ok {
                    match target {
                        Target::OpenMp => "سرور open.mp بالا اومد و گیم‌مود لود شد.".into(),
                        Target::Classic => "سرور SA-MP کلاسیک بالا اومد و گیم‌مود لود شد.".into(),
                    }
                } else {
                    "سرور بالا اومد ولی گیم‌مود تمیز لود نشد؛ لاگ رو ببین.".into()
                };
            }
            Err(e) => {
                report.message_fa = e;
            }
        }
        report
    })();
    let _ = fs::remove_dir_all(&export_dir);
    let mut out = result;
    out.duration_ms = started.elapsed().as_millis() as u64;
    out
}

/// Used by tests/tools that only want to check compile behavior without booting.
pub fn compile_only(ir: &Ir, options: &ExportOptions) -> BootReport {
    let started = Instant::now();
    let target = options.target;
    let mut report = BootReport {
        target: target_name(target).to_string(),
        ok: false,
        message_fa: String::new(),
        compile_ok: false,
        compile_warnings: vec![],
        compile_excerpt: vec![],
        boot_ok: false,
        log_excerpt: vec![],
        versions: serde_json::json!({"pawncc": pins::PAWNCC_VERSION}),
        duration_ms: 0,
    };
    let Some(tc) = Toolchain::from_env() else {
        report.message_fa = "ابزار pawncc پیدا نشد.".into();
        report.duration_ms = started.elapsed().as_millis() as u64;
        return report;
    };
    let pkg = match codegen::generate(ir, options) {
        Ok(p) => p,
        Err(issues) => {
            report.message_fa = issues
                .first()
                .map(|i| i.message_fa.clone())
                .unwrap_or_default();
            report.duration_ms = started.elapsed().as_millis() as u64;
            return report;
        }
    };
    let dir = boot_temp_root().join(format!("sf-compile-{}", Uuid::new_v4()));
    if write_export_dir(&dir, &pkg).is_ok() {
        match compile_package(&tc, &dir, target, &pkg.gamemode_slug) {
            Ok((ok, warnings, excerpt, _)) => {
                report.compile_ok = ok && warnings.is_empty();
                report.compile_warnings = warnings;
                report.compile_excerpt = excerpt;
                report.ok = report.compile_ok;
                report.message_fa = if report.ok {
                    "کامپایل تمیز بود.".into()
                } else {
                    "کامپایل خطا یا هشدار داشت.".into()
                };
            }
            Err(e) => report.message_fa = e,
        }
    }
    let _ = fs::remove_dir_all(&dir);
    report.duration_ms = started.elapsed().as_millis() as u64;
    report
}

/// Reads at most `max` bytes from a file (helper for diagnostics in tests).
pub fn read_head(path: &Path, max: usize) -> String {
    let mut file = match fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return String::new(),
    };
    let mut buf = Vec::new();
    let _ = file.by_ref().take(max as u64).read_to_end(&mut buf);
    String::from_utf8_lossy(&buf).into_owned()
}
