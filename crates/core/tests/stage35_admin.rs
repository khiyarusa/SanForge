//! Stage 35: admin levels, moderation helpers and anti-cheat basic checks.

use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::systems::AdminConfig;
use sanforge_core::templates::apply_template;
use sanforge_core::{Command, CommandBus, Ir, Target, Transaction};

#[test]
fn admin_codegen_contains_moderation_and_anticheat_hooks() {
    let mut bus = CommandBus::new(Ir::new("مدیریت"));
    let cmds = apply_template(bus.ir(), "accounts_rp").unwrap();
    bus.execute(Transaction::human("قالب", cmds)).unwrap();
    for target in [Target::OpenMp, Target::Classic] {
        let pkg = generate(bus.ir(), &ExportOptions::with_target(target)).unwrap();
        let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
        for needle in [
            "SF_IsAdmin",
            "SF_AdminJail",
            "SF_AdminFreeze",
            "SF_AdminSpectate",
            "SF_Report",
            "SF_CheckWeapon",
            "SF_CheckTeleport",
            "SF_CheckSpeed",
            "SF_ANTICHEAT_MAX_SPEED",
            "/report",
            "/jail",
            "/freeze",
            "/spectate",
        ] {
            assert!(pawn.contains(needle), "missing {needle}");
        }
        assert!(pkg.manifest["counts"]["admin"] == 1);
        assert!(pkg.manifest["features"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["id"] == "system.admin"));
    }
}

#[test]
fn admin_config_validation_and_undo() {
    let mut bus = CommandBus::new(Ir::new("مدیریت"));
    let bad = AdminConfig {
        enabled: true,
        owner_level: 1,
        default_level: 3,
        anti_cheat_max_speed_kmh: 10.0,
        ..AdminConfig::default()
    };
    let err = bus
        .execute(Transaction::human(
            "بد",
            vec![Command::SetAdmin { admin: bad }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "admin_levels_invalid"));
    assert!(err.iter().any(|i| i.code == "anticheat_speed_invalid"));
    let good = AdminConfig {
        enabled: true,
        owner_level: 5,
        default_level: 0,
        anti_cheat_max_speed_kmh: 420.0,
        ..AdminConfig::default()
    };
    bus.execute(Transaction::human(
        "خوب",
        vec![Command::SetAdmin { admin: good }],
    ))
    .unwrap();
    assert_eq!(bus.ir().systems.admin.owner_level, 5);
    bus.undo().unwrap();
    assert!(!bus.ir().systems.admin.enabled);
}
