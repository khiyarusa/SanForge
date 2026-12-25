use sanforge_core::codegen::{generate, validate_for_export, ExportOptions};
use sanforge_core::{from_canonical, Target};
use std::fs;
use std::path::{Path, PathBuf};

fn fixture_ir() -> sanforge_core::Ir {
    let raw = include_str!("fixtures/golden_slice.json");
    from_canonical(raw).expect("fixture parses")
}

fn golden_dir(target: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(target)
}

fn bless_and_compare(target: Target, dir_name: &str) {
    let ir = fixture_ir();
    let mut opts = ExportOptions::with_target(target);
    opts.gamemode_name = Some("golden_slice".into());
    let pkg = generate(&ir, &opts).expect("golden package generates");
    let dir = golden_dir(dir_name);
    let non_include: Vec<_> = pkg
        .files
        .iter()
        .filter(|f| !f.path.starts_with("includes/") || f.path == "includes/a_samp.inc")
        .collect();
    assert!(
        non_include
            .iter()
            .any(|f| f.path == "gamemodes/golden_slice.pwn"),
        "gamemode file present"
    );
    if std::env::var("SANFORGE_BLESS").as_deref() == Ok("1") {
        let _ = fs::remove_dir_all(&dir);
        for file in &non_include {
            let path = dir.join(&file.path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &file.content).unwrap();
        }
    }
    for file in &non_include {
        let path = dir.join(&file.path);
        let expected = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("missing golden {}: {e}", path.display()));
        assert_eq!(expected, file.content, "golden mismatch for {}", file.path);
    }
    // Determinism: two runs are byte-identical.
    let pkg2 = generate(&ir, &opts).unwrap();
    assert_eq!(pkg.files, pkg2.files, "codegen must be deterministic");

    // Manifest file list matches emitted files.
    let listed: Vec<String> = pkg.manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    let actual: Vec<String> = pkg.files.iter().map(|f| f.path.clone()).collect();
    assert_eq!(listed, actual, "manifest files list matches emitted files");
}

#[test]
fn golden_openmp_slice_codegen() {
    let ir = fixture_ir();
    let issues = validate_for_export(&ir);
    assert!(issues.is_empty(), "fixture must validate: {issues:?}");
    bless_and_compare(Target::OpenMp, "openmp");
    let pkg = generate(&ir, &ExportOptions::openmp()).unwrap();
    let pawn = pkg
        .file("gamemodes/golden-slice.pwn")
        .expect("slug from project name when no override");
    assert!(pawn.content.contains("#include <open.mp>"));
    assert!(pawn.content.contains("CreateObject(615"));
    assert!(pawn.content.contains("CreateVehicle(411"));
    assert!(pawn.content.contains("AddPlayerClass(0"));
    assert!(pawn.content.contains("OnGameModeInit"));
    assert!(pkg.file("includes/open.mp.inc").is_some());
    assert!(pkg.file("includes/LICENSE-MPL-2.0.md").is_some());
    assert!(pkg.file("config.json").is_some());
    assert!(pkg.file("README-FA.md").is_some());
    let manifest = &pkg.manifest;
    assert_eq!(manifest["target"], "openmp");
    assert_eq!(manifest["versions"]["openMp"], "v1.6.7.3218");
    assert_eq!(manifest["versions"]["pawncc"], "3.10.10");
    assert_eq!(manifest["counts"]["objects"], 2);
    assert_eq!(manifest["counts"]["vehicles"], 2);
    assert_eq!(manifest["counts"]["spawns"], 1);
    let config: serde_json::Value =
        serde_json::from_str(&pkg.file("config.json").unwrap().content).unwrap();
    assert_eq!(config["pawn"]["main_scripts"][0], "golden-slice 1");
    assert_eq!(config["rcon"]["password"], "CHANGE_ME_BEFORE_PUBLIC");
}

#[test]
fn golden_classic_slice_codegen() {
    bless_and_compare(Target::Classic, "classic");
    let ir = fixture_ir();
    let pkg = generate(&ir, &ExportOptions::classic()).unwrap();
    let pawn = pkg.file("gamemodes/golden-slice.pwn").unwrap();
    assert!(pawn.content.contains("#include <a_samp>"));
    assert!(pawn.content.contains("AddStaticVehicleEx(411"));
    assert!(!pawn.content.contains("CreateVehicle(411"));
    assert!(pkg.file("server.cfg").is_some());
    assert!(pkg.file("includes/a_samp.inc").is_some());
    assert_eq!(pkg.manifest["target"], "classic");
    assert!(!pkg.manifest["warnings"].as_array().unwrap().is_empty());
    assert!(pkg.manifest["features"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["id"] == "placement.vehicle" && f["classic"] == "fallback"));
}

#[test]
fn validation_runs_before_codegen() {
    let mut ir = fixture_ir();
    let id = ir.nodes.keys().next().copied().unwrap();
    ir.nodes
        .get_mut(&id)
        .unwrap()
        .node
        .set_position(sanforge_core::Vec3::new(5000.0, 0.0, 10.0));
    let err = generate(&ir, &ExportOptions::openmp()).unwrap_err();
    assert!(err.iter().any(|i| i.code == "coord_out_of_world"));
    assert!(err.iter().all(|i| !i.message_fa.is_empty()));

    let mut ir2 = fixture_ir();
    ir2.project.name = "   ".into();
    let err2 = generate(&ir2, &ExportOptions::openmp()).unwrap_err();
    assert!(err2.iter().any(|i| i.code == "project_name_empty"));
}

#[test]
fn slugify_handles_persian_and_empty() {
    assert_eq!(
        sanforge_core::codegen::slugify("پروژهٔ من", None),
        "sanforge"
    );
    assert_eq!(
        sanforge_core::codegen::slugify("My Server 2!", None),
        "my-server-2"
    );
    assert_eq!(
        sanforge_core::codegen::slugify("پروژه", Some("custom_name")),
        "custom_name"
    );
}
