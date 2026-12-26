//! Stage 38: standalone ZIP package, manifest completeness, config tuning.

use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::templates::apply_template;
use sanforge_core::zip::{package_zip, read_zip};
use sanforge_core::{CommandBus, Ir, Target, Transaction};

fn full_bus() -> CommandBus {
    let mut bus = CommandBus::new(Ir::new("بستهٔ کامل"));
    let cmds = apply_template(bus.ir(), "full_rp").unwrap();
    bus.execute(Transaction::human("full", cmds)).unwrap();
    bus
}

#[test]
fn zip_package_matches_files_manifest_and_readme() {
    let bus = full_bus();
    for target in [Target::OpenMp, Target::Classic] {
        let pkg = generate(bus.ir(), &ExportOptions::with_target(target)).unwrap();
        let zip = package_zip(&pkg);
        let entries = read_zip(&zip).unwrap();
        let names: Vec<String> = entries.iter().map(|(n, _)| n.clone()).collect();
        let files: Vec<String> = pkg.files.iter().map(|f| f.path.clone()).collect();
        assert_eq!(names, files);
        for (name, data) in &entries {
            let file = pkg.file(name).unwrap();
            assert_eq!(data.as_slice(), file.content.as_bytes());
        }
        let manifest_raw = entries.iter().find(|(n, _)| n == "manifest.json").unwrap();
        let manifest: serde_json::Value = serde_json::from_slice(&manifest_raw.1).unwrap();
        let listed: Vec<String> = manifest["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect();
        assert_eq!(listed, files);
        assert_eq!(manifest["packaging"]["zip"], true);
        assert_eq!(manifest["packaging"]["clean_machine"], true);
        assert!(manifest["boot_evidence"]["loaded_line"]
            .as_str()
            .unwrap()
            .contains("gamemode initialized"));
        assert!(entries.iter().any(|(n, _)| n == "RUN-FA.md"));
        let readme = entries.iter().find(|(n, _)| n == "README-FA.md").unwrap();
        assert!(String::from_utf8_lossy(&readme.1).contains("اجرا"));
    }
}

#[test]
fn config_is_tuned_by_map_size_and_stream_layers() {
    let bus = full_bus();
    let pkg = generate(bus.ir(), &ExportOptions::classic()).unwrap();
    let cfg = pkg.file("server.cfg").unwrap().content.clone();
    assert!(cfg.contains("stream_distance 300.0"));
    assert!(pkg.manifest["packaging"]["stream_distance"] == 300.0);
    // Large map tune: >400 objects raises classic stream distance.
    let mut ir = bus.ir().clone();
    for i in 0..450 {
        let id = uuid::Uuid::from_u128(0x3800 + i);
        ir.nodes.insert(
            id,
            sanforge_core::IrNode {
                id,
                name: format!("o{i}"),
                layer: None,
                node: sanforge_core::Node::Object {
                    model: 1225,
                    pos: sanforge_core::Vec3::new(
                        1400.0 + (i % 30) as f32,
                        -1700.0 + (i / 30) as f32,
                        15.0,
                    ),
                    rot: sanforge_core::Vec3::new(0.0, 0.0, 0.0),
                },
            },
        );
    }
    let pkg2 = generate(&ir, &ExportOptions::classic()).unwrap();
    assert!(pkg2
        .file("server.cfg")
        .unwrap()
        .content
        .contains("stream_distance 350.0"));
    assert!(pkg2
        .file("server.cfg")
        .unwrap()
        .content
        .contains("stream_rate 1500"));
}
