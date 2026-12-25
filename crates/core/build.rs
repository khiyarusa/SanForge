use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=../../data/includes/openmp");
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let includes_dir = manifest_dir.join("../../data/includes/openmp");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let mut entries: Vec<(String, String)> = Vec::new();
    if let Ok(read_dir) = fs::read_dir(&includes_dir) {
        for entry in read_dir.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            if !(name.ends_with(".inc") || name.ends_with(".md")) {
                continue;
            }
            entries.push((name, path.to_string_lossy().to_string()));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut code = String::new();
    code.push_str("/// Embedded pinned open.mp v1.6.7.3218 includes (MPL-2.0).\n");
    code.push_str("pub const OMP_INCLUDES: &[(&str, &str)] = &[\n");
    for (name, path) in &entries {
        let escaped = path.replace('\\', "/");
        code.push_str(&format!("    ({:?}, include_str!({:?})),\n", name, escaped));
    }
    code.push_str("];\n");
    fs::write(out_dir.join("includes_data.rs"), code).expect("write includes_data.rs");
}
