//! Stage 10: layers, zones, interiors, checkpoints, pickups, labels, icons.

use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::systems::{LayerDef, ZoneKind};
use sanforge_core::{Command, CommandBus, Ir, IrNode, Node, Transaction, Vec3};
use uuid::Uuid;

fn id(n: u128) -> Uuid {
    Uuid::from_u128(0x1000_0000 + n)
}

fn layer(id: Uuid, name: &str) -> LayerDef {
    LayerDef {
        id,
        name_fa: name.into(),
        color: 0x4fd1c5,
        visible: true,
        locked: false,
        stream_distance: 250.0,
        stream_rate: 1000,
    }
}

#[test]
fn world_nodes_and_layers_roundtrip_through_bus() {
    let mut bus = CommandBus::new(Ir::new("World Depth"));
    let lid = id(1);
    bus.execute(Transaction::human(
        "ساختن لایه",
        vec![Command::LayerSet {
            layer: layer(lid, "مرکز شهر"),
        }],
    ))
    .unwrap();

    let zone_id = id(2);
    let pickup_id = id(3);
    let cp_id = id(4);
    let label_id = id(5);
    let interior_id = id(6);
    let entry_id = id(7);
    let commands = vec![
        Command::CreateNode {
            entry: IrNode {
                id: zone_id,
                name: "قلمرو گنگ".into(),
                node: Node::Zone {
                    zone_kind: ZoneKind::Gang,
                    min_x: 1400.0,
                    min_y: -1800.0,
                    max_x: 1550.0,
                    max_y: -1680.0,
                    label: "قلمرو".into(),
                    owner_faction: None,
                },
                layer: Some(lid),
            },
        },
        Command::CreateNode {
            entry: IrNode {
                id: pickup_id,
                name: "پیکاپ".into(),
                node: Node::Pickup {
                    kind: 1240,
                    pos: Vec3::new(1480.0, -1720.0, 20.0),
                    respawn_ms: 30000,
                },
                layer: Some(lid),
            },
        },
        Command::CreateNode {
            entry: IrNode {
                id: cp_id,
                name: "چک‌پوینت".into(),
                node: Node::Checkpoint {
                    pos: Vec3::new(1490.0, -1710.0, 20.0),
                    radius: 4.0,
                },
                layer: None,
            },
        },
        Command::CreateNode {
            entry: IrNode {
                id: label_id,
                name: "لیبل".into(),
                node: Node::TextLabel3D {
                    text: "ورود آزاد".into(),
                    pos: Vec3::new(1490.0, -1710.0, 24.0),
                    color: 0xffffffff,
                    distance: 40.0,
                },
                layer: None,
            },
        },
        Command::CreateNode {
            entry: IrNode {
                id: interior_id,
                name: "اینتریور".into(),
                node: Node::Interior {
                    interior_id: 1,
                    pos: Vec3::new(200.0, 300.0, 10.0),
                    width: 14.0,
                    depth: 12.0,
                    height: 4.0,
                },
                layer: None,
            },
        },
        Command::CreateNode {
            entry: IrNode {
                id: entry_id,
                name: "ورودی".into(),
                node: Node::EnterExit {
                    pos: Vec3::new(1480.0, -1720.0, 20.0),
                    exit: Vec3::new(210.0, 310.0, 10.0),
                    interior: 1,
                    label: "ورودی".into(),
                },
                layer: None,
            },
        },
    ];
    bus.execute(Transaction::human("ساختن دنیای عمیق", commands))
        .unwrap();
    assert!(bus.ir().validate().is_empty());
    assert_eq!(bus.ir().systems.layers.len(), 1);
    assert_eq!(bus.ir().nodes.len(), 6);

    // Deleting a layer in use is rejected without mutating.
    let before = sanforge_core::canonical_json(bus.ir()).unwrap();
    let err = bus
        .execute(Transaction::human(
            "حذف لایه",
            vec![Command::LayerDelete { id: lid }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "layer_in_use"));
    assert_eq!(sanforge_core::canonical_json(bus.ir()).unwrap(), before);

    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/world-depth.pwn").unwrap();
    assert!(pawn.content.contains("GangZoneCreate(1400.0000"));
    assert!(pawn.content.contains("CreatePickup(1240"));
    assert!(pawn.content.contains("SetPlayerCheckpoint(playerid"));
    assert!(pawn.content.contains("Create3DTextLabel(\"ورود آزاد\""));
    assert!(pkg.manifest["counts"]["zones"] == 1);
    assert!(pkg.manifest["counts"]["pickups"] == 1);
    // Undo the whole world transaction.
    bus.undo().unwrap();
    assert_eq!(bus.ir().nodes.len(), 0);
    assert_eq!(bus.ir().systems.layers.len(), 1);
}

#[test]
fn invalid_zone_bounds_and_layer_ref_are_rejected() {
    let mut bus = CommandBus::new(Ir::new("خطاها"));
    let bad_zone = Command::CreateNode {
        entry: IrNode {
            id: id(10),
            name: "ناحیهٔ خراب".into(),
            node: Node::Zone {
                zone_kind: ZoneKind::Safe,
                min_x: 100.0,
                min_y: 100.0,
                max_x: 50.0,
                max_y: 50.0,
                label: "خراب".into(),
                owner_faction: None,
            },
            layer: None,
        },
    };
    let err = bus
        .execute(Transaction::human("ناحیهٔ خراب", vec![bad_zone]))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "zone_bounds_invalid"));

    let missing_layer = Command::CreateNode {
        entry: IrNode {
            id: id(11),
            name: "آبجکت لایه‌دار".into(),
            node: Node::Object {
                model: 1225,
                pos: Vec3::new(10.0, 20.0, 5.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            },
            layer: Some(id(99)),
        },
    };
    let err = bus
        .execute(Transaction::human("لایهٔ ناموجود", vec![missing_layer]))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "layer_ref_missing"));
    assert!(bus.ir().nodes.is_empty());
}

#[test]
fn set_layer_undo_restores_previous_assignment() {
    let mut bus = CommandBus::new(Ir::new("لایه"));
    let lid = id(20);
    bus.execute(Transaction::human(
        "لایه",
        vec![Command::LayerSet {
            layer: layer(lid, "اصلی"),
        }],
    ))
    .unwrap();
    let nid = id(21);
    bus.execute(Transaction::human(
        "آبجکت",
        vec![Command::PlaceObject {
            id: nid,
            name: "دیوار".into(),
            model: 2395,
            pos: Vec3::new(1500.0, -1700.0, 20.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .unwrap();
    bus.execute(Transaction::human(
        "لایه",
        vec![Command::SetLayer {
            id: nid,
            layer: Some(lid),
        }],
    ))
    .unwrap();
    assert_eq!(bus.ir().get(nid).unwrap().layer, Some(lid));
    bus.undo().unwrap();
    assert_eq!(bus.ir().get(nid).unwrap().layer, None);
    bus.redo().unwrap();
    assert_eq!(bus.ir().get(nid).unwrap().layer, Some(lid));
}
