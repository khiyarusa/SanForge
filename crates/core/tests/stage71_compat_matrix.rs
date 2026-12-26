//! Stage 71: automated classic SA-MP compatibility matrix generated from
//! codegen metadata + real classic export warnings.

use sanforge_core::codegen::{compat_matrix, generate, parity_matrix, ExportOptions};
use sanforge_core::systems::ServerOptions;
use sanforge_core::templates::apply_template;
use sanforge_core::{Command, CommandBus, Ir, Node, Transaction, Vec3};
use uuid::Uuid;

fn full_rp_with_object() -> CommandBus {
    let mut bus = CommandBus::new(Ir::new("ماتریس سازگاری"));
    let cmds = apply_template(bus.ir(), "full_rp").unwrap();
    bus.execute(Transaction::human("قالب کامل", cmds)).unwrap();
    bus.execute(Transaction::human(
        "آبجکت",
        vec![Command::PlaceObject {
            id: Uuid::from_u128(0x7101),
            name: "ستون".into(),
            model: 1225,
            pos: Vec3::new(1500.0, -1700.0, 15.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .unwrap();
    bus.execute(Transaction::human(
        "ماشین نمونه",
        vec![Command::PlaceVehicle {
            id: Uuid::from_u128(0x7102),
            name: "Infernus".into(),
            model: 411,
            pos: Vec3::new(1510.0, -1700.0, 15.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
            color1: 1,
            color2: 1,
        }],
    ))
    .unwrap();
    bus
}

#[test]
fn stage71_compat_matrix_is_generated_complete_and_deterministic() {
    let bus = full_rp_with_object();
    let ir = bus.ir();
    let matrix = compat_matrix(ir);
    assert_eq!(matrix.schema, "sanforge-compat-matrix/v1");
    assert_eq!(matrix.target_primary, "open.mp");
    assert!(matrix.target_compat.contains("SA-MP classic"));
    assert_eq!(matrix.openmp_version, "v1.6.7.3218");
    assert!(matrix.generator.starts_with("SanForge "));

    let ids: Vec<&str> = matrix.rows.iter().map(|r| r.id.as_str()).collect();
    for expected in [
        "placement.object",
        "placement.vehicle",
        "placement.spawn",
        "include.stdlib",
        "database.sqlite",
        "database.mysql",
        "map.dynamic_objects",
        "openmp.object_draw_distance",
        "openmp.player_weather",
        "openmp.components_config",
        "openmp.allow_037_clients",
        "world.depth",
        "system.accounts",
        "ui.dialogs",
        "ui.textdraws",
        "system.jobs",
        "system.factions",
        "system.economy",
        "system.shops",
        "system.houses",
        "system.vehicles",
        "system.inventory",
        "system.police",
        "system.missions",
        "logic.rules",
        "world.atmosphere",
        "system.admin",
        "system.races",
        "code.fragments",
    ] {
        assert!(ids.contains(&expected), "compat matrix missing {expected}");
    }
    // Every parity-matrix row must be covered by the exhaustive matrix.
    for row in parity_matrix(ir) {
        assert!(
            ids.contains(&row.id.as_str()),
            "parity row {} not in matrix",
            row.id
        );
    }
    // Every row has human Persian label/note and valid statuses.
    let valid = ["works", "fallback", "warned", "plugin", "disabled"];
    for row in &matrix.rows {
        assert!(
            !row.label_fa.trim().is_empty(),
            "empty label for {}",
            row.id
        );
        assert!(!row.openmp.note_fa.trim().is_empty());
        assert!(
            valid.contains(&row.openmp.status.as_str()),
            "bad openmp status {}",
            row.openmp.status
        );
        assert!(
            valid.contains(&row.classic.status.as_str()),
            "bad classic status {}",
            row.classic.status
        );
        assert!(
            row.openmp.status != "works"
                || row.openmp.codegen == "native"
                || row.id == "world.atmosphere"
                || row.id == "logic.rules"
        );
    }
    // Present flags reflect this IR.
    let present = |id: &str| matrix.rows.iter().find(|r| r.id == id).unwrap().present;
    assert!(present("placement.object"));
    assert!(present("placement.vehicle") == (ir.vehicle_count() > 0));
    assert!(present("system.accounts"));
    assert!(present("system.jobs"));
    assert!(present("world.depth"));
    assert!(!present("ui.textdraws"));
    assert!(!present("code.fragments"));

    // Summary counts are consistent with rows.
    let s = &matrix.summary;
    assert_eq!(s.total, matrix.rows.len());
    assert_eq!(s.present, matrix.rows.iter().filter(|r| r.present).count());
    assert_eq!(
        s.openmp_works,
        matrix
            .rows
            .iter()
            .filter(|r| r.openmp.status == "works")
            .count()
    );
    assert_eq!(
        s.classic_works,
        matrix
            .rows
            .iter()
            .filter(|r| r.classic.status == "works")
            .count()
    );
    assert_eq!(
        s.classic_fallback,
        matrix
            .rows
            .iter()
            .filter(|r| r.classic.status == "fallback")
            .count()
    );
    assert_eq!(
        s.classic_warned,
        matrix
            .rows
            .iter()
            .filter(|r| r.classic.status == "warned")
            .count()
    );
    assert!(s.classic_fallback > 0 && s.classic_warned > 0);

    // Deterministic: same IR => identical matrix.
    assert_eq!(matrix, compat_matrix(ir));
}

#[test]
fn stage71_matrix_warnings_come_from_real_classic_export_metadata() {
    let bus = full_rp_with_object();
    let ir = bus.ir();
    let matrix = compat_matrix(ir);
    let classic_pkg = generate(ir, &ExportOptions::classic()).unwrap();
    let actual_warnings: Vec<String> = classic_pkg.manifest["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert_eq!(matrix.classic_export_warnings, actual_warnings);

    let row = |id: &str| matrix.rows.iter().find(|r| r.id == id).unwrap();
    // Vehicle fallback warning comes straight from the classic export.
    assert_eq!(row("placement.vehicle").classic.status, "fallback");
    let veh_warn = row("placement.vehicle")
        .classic
        .warning_fa
        .as_ref()
        .expect("vehicle warning");
    assert!(actual_warnings.contains(veh_warn));
    assert!(veh_warn.contains("AddStaticVehicleEx"));

    // open.mp-only draw distance + per-player weather get explicit warnings.
    let draw = row("openmp.object_draw_distance");
    assert_eq!(draw.openmp.status, "works");
    assert_eq!(draw.classic.status, "fallback");
    let draw_warn = draw
        .classic
        .warning_fa
        .as_ref()
        .expect("draw distance warning");
    assert!(actual_warnings.contains(draw_warn) && draw_warn.contains("فاصلهٔ نمایش آبجکت"));

    for id in ["openmp.player_weather", "world.atmosphere", "logic.rules"] {
        let r = row(id);
        assert_eq!(
            r.classic.status, "fallback",
            "{id} should fall back on classic"
        );
        if let Some(w) = &r.classic.warning_fa {
            assert!(actual_warnings.contains(w));
            assert!(w.contains("آب‌وهوا"));
        }
    }
    // Accounts + SQLite require a classic plugin and carry the real warning.
    let acc = row("system.accounts");
    assert_eq!(acc.openmp.status, "works");
    assert_eq!(acc.classic.status, "warned");
    let acc_warn = acc.classic.warning_fa.as_ref().expect("sqlite warning");
    assert!(actual_warnings.contains(acc_warn));
    assert_eq!(row("database.mysql").openmp.status, "warned");

    // Every classic warning_fa must be an exact string from the classic export.
    for r in &matrix.rows {
        if let Some(w) = &r.classic.warning_fa {
            assert!(
                actual_warnings.contains(w),
                "row {} warning is hand-written, not from classic metadata: {w}",
                r.id
            );
        }
    }
}

#[test]
fn stage71_matrix_reflects_weather_toggle_and_streamer_threshold() {
    let mut bus = full_rp_with_object();
    bus.execute(Transaction::human(
        "خاموش کردن آب‌وهوای هر بازیکن",
        vec![Command::SetServerOptions {
            options: ServerOptions {
                per_player_weather: false,
                ..Default::default()
            },
        }],
    ))
    .unwrap();
    let matrix = compat_matrix(bus.ir());
    let weather = matrix
        .rows
        .iter()
        .find(|r| r.id == "openmp.player_weather")
        .unwrap();
    assert_eq!(weather.openmp.status, "disabled");
    assert_eq!(weather.classic.status, "works");
    assert!(weather.classic.warning_fa.is_none());
    let atmo = matrix
        .rows
        .iter()
        .find(|r| r.id == "world.atmosphere")
        .unwrap();
    assert_eq!(atmo.classic.status, "works");
    assert!(atmo.classic.warning_fa.is_none());

    // Large-map threshold (>800 objects) turns the dynamic objects row into a
    // real classic Streamer plugin warning.
    let mut ir = Ir::new("نقشهٔ بزرگ");
    for i in 0..801u32 {
        let id = Uuid::from_u128(0x7200_0000 + i as u128);
        ir.nodes.insert(
            id,
            sanforge_core::IrNode {
                id,
                name: format!("o{i}"),
                layer: None,
                node: Node::Object {
                    model: 1337,
                    pos: Vec3::new(1500.0 + (i % 30) as f32, -1700.0 + (i / 30) as f32, 15.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                },
            },
        );
    }
    let big = compat_matrix(&ir);
    let dyn_row = big
        .rows
        .iter()
        .find(|r| r.id == "map.dynamic_objects")
        .unwrap();
    assert!(dyn_row.present);
    assert_eq!(dyn_row.openmp.status, "works");
    assert_eq!(dyn_row.classic.status, "warned");
    let warn = dyn_row
        .classic
        .warning_fa
        .as_ref()
        .expect("streamer warning");
    assert!(warn.contains("Streamer"));
    assert!(big.classic_export_warnings.contains(warn));
}
