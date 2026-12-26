//! Property tests: codegen determinism and validation-before-codegen.

use proptest::prelude::*;
use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::{Command, CommandBus, Ir, Node, Target, Transaction, Vec3};
use uuid::Uuid;

fn fixed_id(n: u8) -> Uuid {
    Uuid::from_u128(0x1000 + n as u128)
}

#[derive(Debug, Clone)]
enum Op {
    Object(u8, u32, Vec3),
    Vehicle(u8, u32, Vec3),
    Spawn(u8, u16, Vec3),
}

fn coord() -> impl Strategy<Value = f32> {
    prop_oneof![
        (-3000.0f32..=3000.0f32),
        Just(0.0f32),
        Just(-3000.0f32),
        Just(3000.0f32),
    ]
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        (0u8..10, 0u32..20_000, coord(), coord(), -50.0f32..200.0)
            .prop_map(|(slot, model, x, y, z)| Op::Object(slot, model, Vec3::new(x, y, z))),
        (0u8..10, 400u32..612, coord(), coord(), -50.0f32..200.0)
            .prop_map(|(slot, model, x, y, z)| Op::Vehicle(slot, model, Vec3::new(x, y, z))),
        (0u8..10, 0u16..312, coord(), coord(), -50.0f32..200.0)
            .prop_map(|(slot, skin, x, y, z)| Op::Spawn(slot, skin, Vec3::new(x, y, z))),
    ]
}

fn build_ir(ops: &[Op]) -> Ir {
    let mut bus = CommandBus::new(Ir::new("Property Server"));
    for op in ops {
        let cmd = match op {
            Op::Object(slot, model, pos) => Command::PlaceObject {
                id: fixed_id(*slot),
                name: format!("obj-{slot}"),
                model: *model,
                pos: *pos,
                rot: Vec3::new(0.0, 0.0, 30.0),
            },
            Op::Vehicle(slot, model, pos) => Command::PlaceVehicle {
                id: fixed_id(slot + 20),
                name: format!("veh-{slot}"),
                model: *model,
                pos: *pos,
                rot: Vec3::new(0.0, 0.0, 90.0),
                color1: 1,
                color2: 2,
            },
            Op::Spawn(slot, skin, pos) => Command::PlaceSpawn {
                id: fixed_id(slot + 40),
                name: format!("spawn-{slot}"),
                skin: *skin,
                pos: *pos,
                rot: 0.0,
            },
        };
        let _ = bus.execute(Transaction::human("property", vec![cmd]));
    }
    bus.ir().clone()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn codegen_is_deterministic(ops in prop::collection::vec(op(), 0..25)) {
        let ir = build_ir(&ops);
        for target in [Target::OpenMp, Target::Classic] {
            let opts = ExportOptions::with_target(target);
            let a = generate(&ir, &opts);
            let b = generate(&ir, &opts);
            match (a, b) {
                (Ok(pa), Ok(pb)) => {
                    prop_assert_eq!(pa.files, pb.files);
                    prop_assert_eq!(pa.manifest, pb.manifest);
                }
                (Err(ea), Err(eb)) => {
                    prop_assert_eq!(ea, eb);
                }
                _ => return Err(TestCaseError::fail("one run generated and the other failed")),
            }
        }
    }

    #[test]
    fn invalid_coordinate_is_blocked_before_codegen(slot in 60u8..250) {
        let mut ir = Ir::new("Bad Coord");
        let id = fixed_id(slot);
        ir.nodes.insert(id, sanforge_core::IrNode {
            id,
            name: "bad".into(),
            node: Node::Object {
                model: 615,
                pos: Vec3::new(3000.01, 0.0, 0.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            },
            layer: None,
        });
        let err = generate(&ir, &ExportOptions::openmp()).unwrap_err();
        prop_assert!(err.iter().any(|i| i.code == "coord_out_of_world"));
    }
}
