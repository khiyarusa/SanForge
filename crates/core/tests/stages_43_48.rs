//! Stages 43–48: medical/news/government pack, turf wars, minigames events,
//! NPC actors, prefab placement helper, audio/ambience authoring rules.

use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::helpers::prefab_commands;
use sanforge_core::systems::*;
use sanforge_core::templates::{apply_template, stable_id};
use sanforge_core::{Command, CommandBus, Ir, IrNode, Node, Transaction, Vec3};
use uuid::Uuid;

fn apply(bus: &mut CommandBus, id: &str) {
    let cmds = apply_template(bus.ir(), id).unwrap();
    bus.execute(Transaction::human(format!("قالب {id}"), cmds))
        .unwrap();
}

#[test]
fn stage43_mednews_gov_pack_and_boot_surface() {
    let mut bus = CommandBus::new(Ir::new("درمان و خبر"));
    apply(&mut bus, "mednews_gov_rp");
    assert!(bus.ir().validate().is_empty());
    let names: Vec<&str> = bus
        .ir()
        .systems
        .jobs
        .iter()
        .map(|j| j.name_fa.as_str())
        .collect();
    assert!(names.contains(&"پزشک"));
    assert!(names.contains(&"خبرنگار"));
    assert!(names.contains(&"کارمند دولت"));
    let pois: Vec<PointKind> = bus
        .ir()
        .nodes
        .values()
        .filter_map(|n| match &n.node {
            Node::PointOfInterest { kind, .. } => Some(*kind),
            _ => None,
        })
        .collect();
    assert!(pois.contains(&PointKind::Hospital));
    assert!(pois.contains(&PointKind::News));
    assert!(pois.contains(&PointKind::Government));
    assert!(!bus.ir().systems.factions.is_empty());
}

#[test]
fn stage44_turf_wars_validate_and_commands_undo() {
    let mut bus = CommandBus::new(Ir::new("جنگ قلمرو"));
    apply(&mut bus, "factions_rp");
    assert!(bus.ir().validate().is_empty());
    let war = bus.ir().systems.turf_wars[0].clone();
    assert_eq!(war.attacker_faction, stable_id("faction", "gang"));
    assert!(bus.ir().nodes.contains_key(&war.turf_node));
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    assert_eq!(pkg.manifest["counts"]["turf_wars"], 1);
    // Missing turf reference rejected.
    let mut bad = war.clone();
    bad.turf_node = Uuid::from_u128(999_999);
    let err = bus
        .execute(Transaction::human(
            "بد",
            vec![Command::TurfWarSet { war: bad }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "turf_war_zone_missing"));
    // Delete + undo via command.
    bus.execute(Transaction::human(
        "حذف جنگ",
        vec![Command::TurfWarDelete { id: war.id }],
    ))
    .unwrap();
    assert!(bus.ir().systems.turf_wars.is_empty());
    bus.undo().unwrap();
    assert_eq!(bus.ir().systems.turf_wars.len(), 1);
}

#[test]
fn stage45_minigames_pack_has_race_derby_treasure() {
    let mut bus = CommandBus::new(Ir::new("مینی‌گیم"));
    apply(&mut bus, "minigames_rp");
    assert!(bus.ir().validate().is_empty());
    let kinds: Vec<EventKind> = bus.ir().systems.events.iter().map(|e| e.kind).collect();
    assert!(kinds.contains(&EventKind::Derby));
    assert!(kinds.contains(&EventKind::TreasureHunt));
    assert_eq!(bus.ir().systems.races.len(), 1);
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    assert_eq!(pkg.manifest["counts"]["events"], 2);
    assert_eq!(pkg.manifest["counts"]["races"], 1);
}

#[test]
fn stage46_actors_codegen_both_targets_and_validation() {
    let mut bus = CommandBus::new(Ir::new("بازیگرها"));
    apply(&mut bus, "mednews_gov_rp");
    assert!(bus.ir().validate().is_empty());
    let actor_count = bus
        .ir()
        .nodes
        .values()
        .filter(|n| matches!(n.node, Node::Actor { .. }))
        .count();
    assert_eq!(actor_count, 2);
    for target in [
        sanforge_core::Target::OpenMp,
        sanforge_core::Target::Classic,
    ] {
        let pkg = generate(bus.ir(), &ExportOptions::with_target(target)).unwrap();
        let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
        assert!(pawn.contains("CreateActor("));
        assert!(pawn.contains("SetActorVirtualWorld(gSF_actor[0], 0)"));
        assert_eq!(pkg.manifest["counts"]["actors"], 2);
    }
    let id = Uuid::from_u128(0x4601);
    let long = "x".repeat(1100);
    let err = bus
        .execute(Transaction::human(
            "بازیگر پرحرف",
            vec![Command::CreateNode {
                entry: IrNode {
                    id,
                    name: "پرگو".into(),
                    layer: None,
                    node: Node::Actor {
                        skin: 0,
                        pos: Vec3::new(1500.0, -1700.0, 15.0),
                        rot: 0.0,
                        dialogue: long,
                        scenario: String::new(),
                    },
                },
            }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "actor_dialogue_long"));
}

#[test]
fn stage47_prefab_library_and_apply_commands() {
    let mut bus = CommandBus::new(Ir::new("پریفب"));
    apply(&mut bus, "mednews_gov_rp");
    assert!(bus.ir().systems.prefabs.len() >= 2);
    let bench = bus
        .ir()
        .systems
        .prefabs
        .iter()
        .find(|p| p.name_fa.contains("نیمکت"))
        .unwrap()
        .clone();
    assert_eq!(bench.items.len(), 3);
    let ids: Vec<Uuid> = (0..3).map(|i| Uuid::from_u128(0x4700 + i)).collect();
    let cmds = prefab_commands(bus.ir(), bench.id, Vec3::new(1500.0, -1700.0, 15.0), &ids).unwrap();
    assert_eq!(cmds.len(), 3);
    bus.execute(Transaction::human("گذاشتن پریفب", cmds))
        .unwrap();
    let p = bus.ir().get(ids[1]).unwrap().node.position();
    assert_eq!((p.x, p.y, p.z), (1504.0, -1700.0, 15.0));
    bus.undo().unwrap();
    assert!(bus.ir().get(ids[0]).is_none());
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    assert!(pkg.manifest["counts"]["prefabs"].as_u64().unwrap() >= 2);
}

#[test]
fn stage48_audio_ambience_authoring_validation_and_codegen() {
    let mut bus = CommandBus::new(Ir::new("صدا"));
    apply(&mut bus, "atmosphere_rp");
    assert!(
        bus.ir().validate().is_empty(),
        "disabled example stream must be allowed"
    );
    let stream = AudioStream {
        id: Uuid::from_u128(0x4801),
        name_fa: "صدای محله".into(),
        url: "https://example.com/stream.mp3".into(),
        pos: Vec3::new(1500.0, -1700.0, 15.0),
        radius: 60.0,
        volume: 0.4,
        enabled: true,
    };
    bus.execute(Transaction::human(
        "صدای کاربر",
        vec![Command::AudioStreamSet {
            stream: stream.clone(),
        }],
    ))
    .unwrap();
    assert!(bus.ir().validate().is_empty());
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(pawn.contains("https://example.com/stream.mp3"));
    assert_eq!(pkg.manifest["counts"]["audio_streams"], 1);
    let bad = AudioStream {
        id: Uuid::from_u128(0x4802),
        url: String::new(),
        ..stream.clone()
    };
    let err = bus
        .execute(Transaction::human(
            "بدون لینک",
            vec![Command::AudioStreamSet { stream: bad }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "audio_url_empty"));
    let bad_amb = AmbienceZone {
        id: Uuid::from_u128(0x4803),
        radius: -5.0,
        audio_volume: 2.0,
        ..AmbienceZone::default()
    };
    let err = bus
        .execute(Transaction::human(
            "منطقه بد",
            vec![Command::AmbienceSet { zone: bad_amb }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "ambience_invalid"));
    // Disabled invalid ambience zones are ignored.
    let disabled = AmbienceZone {
        id: Uuid::from_u128(0x4804),
        enabled: false,
        radius: -1.0,
        ..AmbienceZone::default()
    };
    bus.execute(Transaction::human(
        "خاموش",
        vec![Command::AmbienceSet { zone: disabled }],
    ))
    .unwrap();
}
