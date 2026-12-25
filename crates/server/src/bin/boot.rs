use sanforge_core::boot::boot_test;
use sanforge_core::codegen::ExportOptions;
use sanforge_core::{from_canonical, Target};
use std::env;
use std::fs;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let mut target = Target::OpenMp;
    let mut fixture = "crates/core/tests/fixtures/golden_slice.json".to_string();
    let mut out_path: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--target" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    target = if v == "classic" {
                        Target::Classic
                    } else {
                        Target::OpenMp
                    };
                }
            }
            "--fixture" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    fixture = v.clone();
                }
            }
            "--out" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    out_path = Some(v.clone());
                }
            }
            other => {
                eprintln!("unknown argument: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }
    let raw = match fs::read_to_string(&fixture) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("fixture not readable ({fixture}): {e}");
            return ExitCode::from(2);
        }
    };
    let ir = match from_canonical(&raw) {
        Ok(ir) => ir,
        Err(e) => {
            eprintln!("fixture invalid: {e}");
            return ExitCode::from(2);
        }
    };
    let opts = ExportOptions {
        target,
        gamemode_name: None,
    };
    let report = boot_test(&ir, &opts);
    let json = serde_json::to_string_pretty(&report).unwrap_or_else(|_| "{}".into());
    if let Some(path) = out_path {
        let _ = fs::write(path, &json);
    }
    println!("{json}");
    if report.ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
