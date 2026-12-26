//! Stage 33: streamer-aware large-map threshold, per-area streaming settings,
//! manifest warnings and budgets.

use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::systems::LayerDef;
use sanforge_core::{Command, CommandBus, Ir, IrNode, Node, Target, Transaction, Vec3};
use uuid::Uuid;

fn large_project(objects: usize) -> CommandBus {
    let mut bus = CommandBus::new(Ir::new("نقشهٔ بزرگ"));
    let layer = LayerDef {
        id: Uuid::from_u128(0x3300),
        name_fa: "مرکز شهر".into(),
        color: 0x4fd1c5,
        visible: true,
        locked: false,
        stream_distance: 180.0,
        stream_rate: 1000,
    };
    bus.execute(Transaction::human("لایه", vec![Command::LayerSet { layer }]))
        .unwrap();
    let mut cmds = Vec::new();
    for i in 0..objects {
        let id = Uuid::from_u128(0x3301 + i as u128);
        cmds.push(Command::CreateNode {
            entry: IrNode {
                id,
                name: format!("دیوار {i}"),
                node: Node::Object {
                    model: 2395,
                    pos: Vec3::new(
                        1400.0 + (i % 40) as f32 * 4.0,
                        -1700.0 + (i / 40) as f32 * 4.0,
                        15.0,
                    ),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                },
                layer: Some(Uuid::from_u128(0x3300)),
            },
        });
        if cmds.len() == 100 {
            bus.execute(Transaction::human("توده", std::mem::take(&mut cmds)))
                .unwrap();
        }
    }
    if !cmds.is_empty() {
        bus.execute(Transaction::human("توده", cmds)).unwrap();
    }
    bus
}

#[test]
fn streamer_auto_switch_and_manifest_notes_above_threshold() {
    let bus = large_project(850);
    assert!(bus.ir().validate().is_empty());
    let open = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let classic = generate(bus.ir(), &ExportOptions::classic()).unwrap();
    for (pkg, target) in [(&open, Target::OpenMp), (&classic, Target::Classic)] {
        assert_eq!(pkg.manifest["streamer"]["auto"], true, "{target:?}");
        assert_eq!(pkg.manifest["streamer"]["objects"], 850);
        let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
        assert!(pawn.contains("#define SF_USE_STREAMER 1"));
        assert!(pawn.contains("SF_LAYER_COUNT 1"));
        assert!(pawn.contains("distance=180.0000"));
        assert!(!pkg.manifest["warnings"].as_array().unwrap().is_empty());
    }
    assert!(classic.manifest["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .any(|w| w.as_str().unwrap().contains("Streamer")));
    // Below threshold no auto streamer flag.
    let small = large_project(20);
    let pkg = generate(small.ir(), &ExportOptions::openmp()).unwrap();
    assert_eq!(pkg.manifest["streamer"]["auto"], false);
}

#[test]
fn per_area_streaming_settings_validated() {
    let mut bus = large_project(1);
    let mut bad = LayerDef {
        id: Uuid::from_u128(0x3300),
        name_fa: "بد".into(),
        color: 0,
        visible: true,
        locked: false,
        stream_distance: 0.0,
        stream_rate: 0,
    };
    let err = bus
        .execute(Transaction::human(
            "لایه بد",
            vec![Command::LayerSet { layer: bad.clone() }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "layer_stream_distance"));
    assert!(err.iter().any(|i| i.code == "layer_stream_rate"));
    bad.stream_distance = 500.0;
    bad.stream_rate = 2500;
    bus.execute(Transaction::human(
        "لایه خوب",
        vec![Command::LayerSet { layer: bad }],
    ))
    .unwrap();
    assert_eq!(bus.ir().systems.layers[0].stream_distance, 500.0);
    assert_eq!(bus.ir().systems.layers[0].stream_rate, 2500);
}
