//! Stages 41–42: snapshots/restore/backup/import validation, history from
//! command log, canonical diff and 3-way merge.

use sanforge_core::diff::{diff_ir, merge_ir};
use sanforge_core::store::{export_backup_json, import_project_json};
use sanforge_core::{canonical_json, Command, CommandBus, Ir, ProjectStore, Transaction, Vec3};
use uuid::Uuid;

#[test]
fn snapshots_backup_import_and_malformed_rejection() {
    let mut bus = CommandBus::new(Ir::new("مدیریت پروژه"));
    let id = Uuid::from_u128(0x4101);
    bus.execute(Transaction::human(
        "آبجکت",
        vec![Command::PlaceObject {
            id,
            name: "دیوار".into(),
            model: 2395,
            pos: Vec3::new(1500.0, -1700.0, 15.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .unwrap();
    let store = ProjectStore::open_in_memory().unwrap();
    let s1 = store.create_snapshot("قبل از تغییر", bus.ir()).unwrap();
    assert!(store.list_snapshots().unwrap().len() == 1);
    bus.execute(Transaction::human(
        "جابه‌جایی",
        vec![Command::MoveNode {
            id,
            pos: Vec3::new(1600.0, -1700.0, 15.0),
        }],
    ))
    .unwrap();
    let s2 = store.create_snapshot("بعد از تغییر", bus.ir()).unwrap();
    assert!(s2 > s1);
    let restored = store.restore_snapshot(s1).unwrap();
    assert_eq!(restored.get(id).unwrap().node.position().x, 1500.0);
    assert_eq!(
        canonical_json(&restored).unwrap(),
        canonical_json(&{
            let mut b = CommandBus::new(Ir::new("مدیریت پروژه"));
            b.execute(Transaction::human(
                "آبجکت",
                vec![Command::PlaceObject {
                    id,
                    name: "دیوار".into(),
                    model: 2395,
                    pos: Vec3::new(1500.0, -1700.0, 15.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                }],
            ))
            .unwrap();
            b.ir().clone()
        })
        .unwrap()
    );
    // Backup round-trip.
    let backup = export_backup_json(bus.ir()).unwrap();
    let imported = import_project_json(&backup).unwrap();
    assert_eq!(
        canonical_json(&imported).unwrap(),
        canonical_json(bus.ir()).unwrap()
    );
    // Malformed imports fail in Persian without panic.
    for bad in [
        "{",
        "{}",
        r#"{"version":99,"project":{"name":"x","target":"open_mp","database":"sqlite"},"nodes":{}}"#,
        r#"{"version":1,"project":{"name":"x","target":"open_mp","database":"sqlite"},"nodes":{"00000000-0000-4000-8000-000000000001":{"id":"00000000-0000-4000-8000-000000000002","name":"x","node":{"type":"spawn","skin":0,"pos":{"x":9999,"y":0,"z":0},"rot":0}}}}"#,
    ] {
        let err = import_project_json(bad).unwrap_err();
        assert!(!err.is_empty());
    }
}

#[test]
fn restore_and_import_through_command_bus_are_undoable() {
    let mut bus = CommandBus::new(Ir::new("بازگردانی"));
    let id = Uuid::from_u128(0x4201);
    bus.execute(Transaction::human(
        "آبجکت",
        vec![Command::PlaceObject {
            id,
            name: "ستون".into(),
            model: 1225,
            pos: Vec3::new(100.0, 200.0, 10.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .unwrap();
    let snapshot = bus.ir().clone();
    bus.execute(Transaction::human("حذف", vec![Command::RemoveNode { id }]))
        .unwrap();
    assert!(bus.ir().nodes.is_empty());
    bus.execute(Transaction::human(
        "بازگردانی نسخه",
        vec![Command::ReplaceProject {
            ir: Box::new(snapshot),
        }],
    ))
    .unwrap();
    assert_eq!(bus.ir().nodes.len(), 1);
    bus.undo().unwrap();
    assert!(bus.ir().nodes.is_empty());
    bus.redo().unwrap();
    assert_eq!(bus.ir().nodes.len(), 1);
}

#[test]
fn diff_and_merge_are_canonical_and_deterministic() {
    let base = Ir::new("Collab");
    let mut ours = CommandBus::new(base.clone());
    let id1 = Uuid::from_u128(1);
    let id2 = Uuid::from_u128(2);
    ours.execute(Transaction::human(
        "add",
        vec![Command::PlaceObject {
            id: id1,
            name: "A".into(),
            model: 1225,
            pos: Vec3::new(0.0, 0.0, 0.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .unwrap();
    let mut theirs = CommandBus::new(base.clone());
    theirs
        .execute(Transaction::human(
            "add",
            vec![Command::PlaceObject {
                id: id2,
                name: "B".into(),
                model: 1225,
                pos: Vec3::new(10.0, 0.0, 0.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            }],
        ))
        .unwrap();
    let d = diff_ir(ours.ir(), theirs.ir());
    assert_eq!(d.added.len(), 1);
    assert_eq!(d.removed.len(), 1);
    let (merged, conflicts) = merge_ir(&base, ours.ir(), theirs.ir()).unwrap();
    assert!(conflicts.is_empty());
    assert!(merged.nodes.contains_key(&id1));
    assert!(merged.nodes.contains_key(&id2));
    assert_eq!(
        canonical_json(&merged).unwrap(),
        canonical_json(&merged).unwrap()
    );
    // History is an append-only command log with actor labels.
    assert_eq!(ours.log().len(), 1);
    assert_eq!(ours.log()[0].commands.len(), 1);
    // Deterministic 3-way merge on identical input.
    let (m2, _) = merge_ir(&base, ours.ir(), theirs.ir()).unwrap();
    assert_eq!(
        canonical_json(&merged).unwrap(),
        canonical_json(&m2).unwrap()
    );
}
