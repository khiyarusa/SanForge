//! Stage 72: Pawn codegen quality + determinism (≥256 property cases),
//! readable sectioned output with comments, user-region preservation and
//! quality report metadata.

use proptest::prelude::*;
use sanforge_core::codegen::{generate, quality_report, ExportOptions};
use sanforge_core::systems::CodeFragment;
use sanforge_core::templates::apply_template;
use sanforge_core::{canonical_json, Command, CommandBus, Ir, Target, Transaction, Vec3};
use uuid::Uuid;

fn full_ir() -> Ir {
    let mut bus = CommandBus::new(Ir::new("کیفیت کدجن"));
    let cmds = apply_template(bus.ir(), "full_rp").unwrap();
    bus.execute(Transaction::human("قالب کامل", cmds)).unwrap();
    bus.execute(Transaction::human(
        "آبجکت",
        vec![Command::PlaceObject {
            id: Uuid::from_u128(0x7201),
            name: "ستون".into(),
            model: 1225,
            pos: Vec3::new(1500.0, -1700.0, 15.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .unwrap();
    bus.execute(Transaction::human(
        "قطعهٔ کد کاربر",
        vec![Command::CodeFragmentSet {
            fragment: CodeFragment {
                id: Uuid::from_u128(0x7202),
                name_fa: "قطعهٔ تست".into(),
                region_name: "quality_region".into(),
                code: "stock MySampleCode() { return 42; }".into(),
                enabled: true,
            },
        }],
    ))
    .unwrap();
    bus.ir().clone()
}

#[test]
fn stage72_quality_report_checks_readability_determinism_and_user_regions() {
    let ir = full_ir();
    for target in [Target::OpenMp, Target::Classic] {
        let rep = quality_report(&ir, target);
        assert_eq!(rep["schema"], "sanforge-codegen-quality/v1");
        assert_eq!(rep["ok"], true, "quality report failed: {rep}");
        let checks = rep["checks"].as_object().unwrap();
        for (k, v) in checks {
            assert_eq!(v, true, "check {k} failed for {target:?}: {rep}");
        }
        assert!(rep["pawn_lines"].as_u64().unwrap() > 80);
        assert!(rep["comment_lines"].as_u64().unwrap() > 20);
        assert!(rep["comment_percent"].as_f64().unwrap() >= 3.0);
        assert!(rep["sections"].as_array().unwrap().len() >= 4);
        assert!(rep["persian_string_lines"].as_u64().unwrap() > 0);
        assert_eq!(rep["user_region_markers"], 1);
        let hash = rep["deterministic_hash"].as_str().unwrap();
        assert!(hash.starts_with("fnv1a64:") && hash.len() == 24);
    }
    // The report itself is deterministic for the same IR + target.
    assert_eq!(
        quality_report(&ir, Target::OpenMp),
        quality_report(&ir, Target::OpenMp)
    );
    let pkg = generate(&ir, &ExportOptions::openmp()).unwrap();
    let q = &pkg.manifest["codegen_quality"];
    assert_eq!(q["deterministic"], true);
    assert_eq!(q["sectioned"], true);
    assert!(q["pawn_lines"].as_u64().unwrap() > 80);
    assert!(q["sections"].as_array().unwrap().len() >= 4);
    let pawn = &pkg
        .files
        .iter()
        .find(|f| f.path.ends_with(".pwn"))
        .unwrap()
        .content;
    assert!(pawn.contains("// ============================================================"));
    assert!(pawn.contains("//  Callbacks"));
    assert!(pawn.contains("// ----- Objects ("));
    assert!(pawn.contains("// SF-USER-BEGIN quality_region"));
    assert!(pawn.contains("stock MySampleCode() { return 42; }"));
    assert!(pawn.contains("// gamemode: "));
    assert!(pawn.ends_with('\n'));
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
        (18u8..24, 0u32..20_000, coord(), coord(), -20.0f32..120.0)
            .prop_map(|(slot, model, x, y, z)| Op::Object(slot, model, Vec3::new(x, y, z))),
        (18u8..24, 400u32..612, coord(), coord(), -20.0f32..120.0)
            .prop_map(|(slot, model, x, y, z)| Op::Vehicle(slot, model, Vec3::new(x, y, z))),
        (18u8..24, 0u16..312, coord(), coord(), -20.0f32..120.0)
            .prop_map(|(slot, skin, x, y, z)| Op::Spawn(slot, skin, Vec3::new(x, y, z))),
    ]
}

fn template_id() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "jobs_rp",
        "factions_rp",
        "economy_rp",
        "shops_rp",
        "houses_rp",
        "inventory_rp",
        "police_rp",
        "missions_rp",
        "logic_rp",
        "minigames_rp",
        "atmosphere_rp",
        "mednews_gov_rp",
    ])
}

fn build_ir(ops: &[Op], tpl: &str) -> Ir {
    let mut bus = CommandBus::new(Ir::new("Property Quality"));
    let cmds = apply_template(bus.ir(), tpl).unwrap_or_default();
    let _ = bus.execute(Transaction::human("قالب", cmds));
    for op in ops {
        let cmd = match op {
            Op::Object(slot, model, pos) => Command::PlaceObject {
                id: Uuid::from_u128(0x7300 + *slot as u128),
                name: format!("obj-{slot}"),
                model: *model,
                pos: *pos,
                rot: Vec3::new(0.0, 0.0, 30.0),
            },
            Op::Vehicle(slot, model, pos) => Command::PlaceVehicle {
                id: Uuid::from_u128(0x7400 + *slot as u128),
                name: format!("veh-{slot}"),
                model: *model,
                pos: *pos,
                rot: Vec3::new(0.0, 0.0, 90.0),
                color1: 1,
                color2: 2,
            },
            Op::Spawn(slot, skin, pos) => Command::PlaceSpawn {
                id: Uuid::from_u128(0x7500 + *slot as u128),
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
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn stage72_codegen_determinism_256_cases(
        ops in prop::collection::vec(op(), 0..12),
        tpl in template_id(),
    ) {
        let ir = build_ir(&ops, tpl);
        let canonical_before = canonical_json(&ir).unwrap();
        for target in [Target::OpenMp, Target::Classic] {
            let opts = ExportOptions::with_target(target);
            let a = generate(&ir, &opts).expect("valid random IR generates");
            let b = generate(&ir, &opts).expect("second run generates");
            prop_assert_eq!(&a.files, &b.files, "files must be byte-identical");
            prop_assert_eq!(&a.manifest, &b.manifest);
            let pawn = &a.files.iter().find(|f| f.path.ends_with(".pwn")).unwrap().content;
            prop_assert!(a.files.iter().all(|f| f.content.is_empty() || f.content.ends_with('\n')));
            prop_assert!(pawn.contains("// ============================================================"));
            prop_assert!(pawn.lines().any(|l| l.trim_start().starts_with("// -----")));
            prop_assert!(!pawn.contains("TODO") && !pawn.contains("FIXME"));
            let rep = quality_report(&ir, target);
            prop_assert_eq!(rep["ok"].as_bool(), Some(true), "rep={}", rep);
            prop_assert_eq!(rep["checks"]["deterministic"].as_bool(), Some(true));
            prop_assert_eq!(rep["checks"]["ir_unchanged"].as_bool(), Some(true));
            prop_assert_eq!(rep["checks"]["sections_present"].as_bool(), Some(true));
            prop_assert_eq!(rep["checks"]["comments_present"].as_bool(), Some(true));
        }
        prop_assert_eq!(canonical_json(&ir).unwrap(), canonical_before, "IR must stay unchanged");
    }
}
