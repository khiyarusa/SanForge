//! Property tests for stage 01: apply→inverse identity, transaction
//! atomicity, canonical JSON round-trip, and boundary validation.

use proptest::prelude::*;
use sanforge_core::canonical_json;
use sanforge_core::{from_canonical, Command, CommandBus, Ir, Node, Transaction, Vec3};
use uuid::Uuid;

fn pool_id(i: u8) -> Uuid {
    Uuid::from_u128(i as u128 + 1)
}

#[derive(Debug, Clone)]
enum Op {
    PlaceObject {
        slot: u8,
        model: u32,
        pos: Vec3,
        rot: Vec3,
    },
    PlaceVehicle {
        slot: u8,
        model: u32,
        pos: Vec3,
        rot: Vec3,
    },
    PlaceSpawn {
        slot: u8,
        skin: u16,
        pos: Vec3,
        rot: f32,
    },
    Remove {
        slot: u8,
    },
    Move {
        slot: u8,
        pos: Vec3,
    },
    Rotate {
        slot: u8,
        rot: Vec3,
    },
    Rename {
        slot: u8,
        name: String,
    },
    SetTarget(bool),
}

impl Op {
    fn to_command(&self) -> Command {
        match self {
            Op::PlaceObject {
                slot,
                model,
                pos,
                rot,
            } => Command::PlaceObject {
                id: pool_id(*slot),
                name: "آبجکت".into(),
                model: *model,
                pos: *pos,
                rot: *rot,
            },
            Op::PlaceVehicle {
                slot,
                model,
                pos,
                rot,
            } => Command::PlaceVehicle {
                id: pool_id(*slot),
                name: "ماشین".into(),
                model: *model,
                pos: *pos,
                rot: *rot,
                color1: 1,
                color2: 0,
            },
            Op::PlaceSpawn {
                slot,
                skin,
                pos,
                rot,
            } => Command::PlaceSpawn {
                id: pool_id(*slot),
                name: "اسپاون".into(),
                skin: *skin,
                pos: *pos,
                rot: *rot,
            },
            Op::Remove { slot } => Command::RemoveNode { id: pool_id(*slot) },
            Op::Move { slot, pos } => Command::MoveNode {
                id: pool_id(*slot),
                pos: *pos,
            },
            Op::Rotate { slot, rot } => Command::RotateNode {
                id: pool_id(*slot),
                rot: *rot,
            },
            Op::Rename { slot, name } => Command::RenameNode {
                id: pool_id(*slot),
                name: name.clone(),
            },
            Op::SetTarget(openmp) => Command::SetTarget {
                target: if *openmp {
                    sanforge_core::Target::OpenMp
                } else {
                    sanforge_core::Target::Classic
                },
            },
        }
    }
}

fn coord() -> impl Strategy<Value = f32> {
    prop_oneof![
        (-3000.0f32..=3000.0f32),
        Just(0.0f32),
        Just(-3000.0f32),
        Just(3000.0f32),
        Just(f32::NAN),
        Just(5000.0f32),
    ]
}

fn pos() -> impl Strategy<Value = Vec3> {
    (coord(), coord(), -100.0f32..500.0f32).prop_map(|(x, y, z)| Vec3::new(x, y, z))
}

fn rot() -> impl Strategy<Value = Vec3> {
    (-360.0f32..360.0, -360.0f32..360.0, -360.0f32..360.0).prop_map(|(x, y, z)| Vec3::new(x, y, z))
}

fn op() -> impl Strategy<Value = Op> {
    prop_oneof![
        (0u8..8, 0u32..25_000, pos(), rot()).prop_map(|(slot, model, pos, rot)| Op::PlaceObject {
            slot,
            model,
            pos,
            rot
        }),
        (0u8..8, 380u32..640, pos(), rot()).prop_map(|(slot, model, pos, rot)| {
            Op::PlaceVehicle {
                slot,
                model,
                pos,
                rot,
            }
        }),
        (0u8..8, 0u16..340, pos(), -360.0f32..360.0).prop_map(|(slot, skin, pos, rot)| {
            Op::PlaceSpawn {
                slot,
                skin,
                pos,
                rot,
            }
        }),
        (0u8..8).prop_map(|slot| Op::Remove { slot }),
        (0u8..8, pos()).prop_map(|(slot, pos)| Op::Move { slot, pos }),
        (0u8..8, rot()).prop_map(|(slot, rot)| Op::Rotate { slot, rot }),
        (0u8..8, "[a-zA-Z\u{0600}-\u{06FF} ]{0,10}")
            .prop_map(|(slot, name)| Op::Rename { slot, name }),
        any::<bool>().prop_map(Op::SetTarget),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// apply → inverse = identity on IR over random command sequences.
    #[test]
    fn apply_inverse_identity(ops in prop::collection::vec(op(), 1..40)) {
        let mut bus = CommandBus::new(Ir::new("پراپرتی"));
        let before = canonical_json(bus.ir()).unwrap();
        let mut applied = 0usize;
        for op in &ops {
            let tx = Transaction::human("تصادفی", vec![op.to_command()]);
            if bus.execute(tx).is_ok() {
                applied += 1;
            }
        }
        let after = canonical_json(bus.ir()).unwrap();
        for _ in 0..applied {
            bus.undo().unwrap().expect("undo entry");
        }
        prop_assert_eq!(canonical_json(bus.ir()).unwrap(), before.clone());
        for _ in 0..applied {
            bus.redo().unwrap().expect("redo entry");
        }
        prop_assert_eq!(canonical_json(bus.ir()).unwrap(), after);
    }

    /// Canonical JSON → IR → canonical JSON is byte-identical.
    #[test]
    fn canonical_roundtrip(ops in prop::collection::vec(op(), 0..30)) {
        let mut bus = CommandBus::new(Ir::new("رفت و برگشت"));
        for op in &ops {
            let _ = bus.execute(Transaction::human("تصادفی", vec![op.to_command()]));
        }
        let json = canonical_json(bus.ir()).unwrap();
        let parsed = from_canonical(&json).unwrap();
        prop_assert_eq!(canonical_json(&parsed).unwrap(), json);
    }

    /// A failing command mid-transaction leaves IR and history untouched.
    #[test]
    fn transaction_atomicity(
        slot in 0u8..8,
        model in 0u32..20_000,
        pos in pos(),
        rot in rot(),
        bad_x in prop_oneof![Just(-3000.01f32), Just(3000.01f32), Just(f32::INFINITY)],
    ) {
        let mut bus = CommandBus::new(Ir::new("اتمیک"));
        // seed a node
        let seed = Transaction::human(
            "بذر",
            vec![Command::PlaceObject {
                id: pool_id(0),
                name: "اولی".into(),
                model: 1337,
                pos: Vec3::new(0.0, 0.0, 0.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            }],
        );
        bus.execute(seed).unwrap();
        let before = canonical_json(bus.ir()).unwrap();
        let log_before = bus.log().len();
        let tx = Transaction::human(
            "تراکنش خراب",
            vec![
                Command::PlaceObject {
                    id: pool_id(slot + 1),
                    name: "دومی".into(),
                    model,
                    pos,
                    rot,
                },
                Command::MoveNode {
                    id: pool_id(0),
                    pos: Vec3::new(bad_x, 0.0, 0.0),
                },
            ],
        );
        prop_assert!(bus.execute(tx).is_err());
        prop_assert_eq!(canonical_json(bus.ir()).unwrap(), before);
        prop_assert_eq!(bus.log().len(), log_before);
    }
}

#[test]
fn boundary_coordinate_limits() {
    let mut bus = CommandBus::new(Ir::new("مرزها"));
    let id = pool_id(1);
    let ok = Transaction::human(
        "لبه",
        vec![Command::PlaceObject {
            id,
            name: "لبه".into(),
            model: 1225,
            pos: Vec3::new(-3000.0, 3000.0, 0.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    );
    bus.execute(ok).unwrap();
    let bad = Transaction::human(
        "بیرون",
        vec![Command::MoveNode {
            id,
            pos: Vec3::new(3000.001, 0.0, 0.0),
        }],
    );
    assert!(bus.execute(bad).is_err());
    assert_eq!(bus.ir().get(id).unwrap().node.position().x, -3000.0);
}

#[test]
fn object_count_limit_is_enforced() {
    let mut ir = Ir::new("سقف");
    for i in 0..sanforge_core::ir::MAX_OBJECTS {
        let id = Uuid::from_u128(100_000 + i as u128);
        ir.nodes.insert(
            id,
            sanforge_core::IrNode {
                id,
                name: "آبجکت".into(),
                node: Node::Object {
                    model: 1,
                    pos: Vec3::new(0.0, 0.0, 0.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                },
                layer: None,
            },
        );
    }
    let mut bus = CommandBus::new(ir);
    let tx = Transaction::human(
        "یکی بیشتر",
        vec![Command::PlaceObject {
            id: Uuid::from_u128(999_999),
            name: "اضافه".into(),
            model: 1,
            pos: Vec3::new(0.0, 0.0, 0.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    );
    assert!(bus.execute(tx).is_err());
    assert_eq!(bus.ir().object_count(), 1000);
}
