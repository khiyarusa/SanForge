use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::{from_canonical, Target};
use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut fixture = "crates/core/tests/fixtures/golden_slice.json".to_string();
    let mut out = "export-out".to_string();
    let mut target = Target::OpenMp;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--fixture" => {
                i += 1;
                fixture = args.get(i).cloned().unwrap_or(fixture);
            }
            "--out" => {
                i += 1;
                out = args.get(i).cloned().unwrap_or(out);
            }
            "--target" => {
                i += 1;
                target = if args.get(i).map(|s| s == "classic").unwrap_or(false) {
                    Target::Classic
                } else {
                    Target::OpenMp
                };
            }
            _ => {}
        }
        i += 1;
    }
    let raw = fs::read_to_string(&fixture).expect("fixture readable");
    let ir = from_canonical(&raw).expect("fixture parses");
    let opts = ExportOptions::with_target(target);
    match generate(&ir, &opts) {
        Ok(pkg) => {
            for file in &pkg.files {
                let path = Path::new(&out).join(&file.path);
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent).unwrap();
                }
                fs::write(&path, &file.content).unwrap();
            }
            println!("{} files -> {}", pkg.files.len(), out);
        }
        Err(issues) => {
            for issue in issues {
                eprintln!("{}: {}", issue.code, issue.message_fa);
            }
            std::process::exit(1);
        }
    }
}
