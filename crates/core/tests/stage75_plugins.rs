//! Stage 75 — sandboxed plugin manager core rules:
//! declared permissions, explicit approval before install/enable, denied
//! sensitive capabilities (GTA folder / keyring / network / fs / shell),
//! Command-Bus-only apply with undo, and property tests over manifests.

use proptest::prelude::*;
use sanforge_core::ai::{
    approved_install_record, extension_blueprint_transaction, extension_declared_permissions,
    extension_permission_catalog, validate_extension, ALLOWED_EXTENSION_CAPABILITIES,
    DENIED_EXTENSION_CAPABILITIES,
};
use sanforge_core::systems::ExtensionRef;
use sanforge_core::{Command, CommandBus, Ir, Transaction};
use uuid::Uuid;

fn job_blueprint() -> String {
    r#"{"commands":[{"type":"job_set","job":{"id":"00000000-0000-4000-8000-000000000075","name_fa":"رانندهٔ افزونه","enabled":true,"ranks":[{"level":1,"title_fa":"کارآموز","paycheck":500,"skin":0}],"work_points":[{"label_fa":"نقطه","pos":{"x":1500.0,"y":-1700.0,"z":15.0},"radius":3.0,"vehicle_model":null}],"uniform_skin":null,"duty_vehicle":null,"description_fa":""}}]}"#.to_string()
}

fn sample_ext() -> ExtensionRef {
    ExtensionRef {
        id: Uuid::from_u128(0x75_01),
        extension_id: "starter_jobs".into(),
        name_fa: "پک شغل‌های شروع".into(),
        kind: "template".into(),
        capabilities: vec!["command.propose".into()],
        approved: false,
        enabled: false,
        source_json: job_blueprint(),
    }
}

#[test]
fn permission_catalog_declares_safe_and_blocks_sensitive() {
    let catalog = extension_permission_catalog();
    for cap in ALLOWED_EXTENSION_CAPABILITIES {
        let row = catalog
            .iter()
            .find(|p| p.id == *cap)
            .unwrap_or_else(|| panic!("missing safe permission row {cap}"));
        assert!(row.allowed, "{cap} should be allowed");
        assert!(row.approval_required, "{cap} must require approval");
        assert_eq!(row.risk, "safe");
        assert!(!row.label_fa.is_empty() && !row.label_en.is_empty());
        assert!(!row.description_fa.is_empty() && !row.description_en.is_empty());
    }
    for cap in DENIED_EXTENSION_CAPABILITIES {
        let row = catalog
            .iter()
            .find(|p| p.id == *cap)
            .unwrap_or_else(|| panic!("missing denied permission row {cap}"));
        assert!(!row.allowed, "{cap} must be blocked");
        assert_eq!(row.risk, "blocked");
        let mut ext = sample_ext();
        ext.capabilities = vec![(*cap).into()];
        let issues = validate_extension(&ext);
        assert!(
            issues
                .iter()
                .any(|i| i.code == "extension_capability_denied"),
            "{cap} must be rejected by validate_extension"
        );
        let declared = extension_declared_permissions(&ext);
        assert_eq!(declared.len(), 1);
        assert_eq!(declared[0]["allowed"], false);
        assert_eq!(declared[0]["declared"], true);
        assert_eq!(declared[0]["risk"], "blocked");
    }
    // Declared safe permissions include bilingual labels.
    let mut ext = sample_ext();
    ext.capabilities = vec!["command.propose".into(), "scene.inspect".into()];
    let declared = extension_declared_permissions(&ext);
    assert_eq!(declared.len(), 2);
    assert_eq!(declared[0]["allowed"], true);
    assert_eq!(declared[0]["approval_required"], true);
}

#[test]
fn install_requires_approval_enable_disable_and_apply_undo_through_bus() {
    let mut bus = CommandBus::new(Ir::new("افزونه"));
    let ext = sample_ext();
    // Enabled-but-unapproved is rejected before any mutation.
    let mut sneaky = ext.clone();
    sneaky.enabled = true;
    assert!(validate_extension(&sneaky)
        .iter()
        .any(|i| i.code == "extension_enable_unapproved"));
    let err = bus
        .execute(Transaction::human(
            "نصب بدون تأیید",
            vec![Command::ExtensionSet { extension: sneaky }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "extension_enable_unapproved"));
    assert!(bus.ir().systems.extensions.is_empty());

    // Explicit approval installs the plugin disabled.
    let installed = approved_install_record(&ext).unwrap();
    assert!(installed.approved && !installed.enabled);
    bus.execute(Transaction::human(
        "نصب افزونه با تأیید",
        vec![Command::ExtensionSet {
            extension: installed.clone(),
        }],
    ))
    .unwrap();
    assert_eq!(bus.ir().systems.extensions.len(), 1);
    // Disabled plugin cannot apply its blueprint.
    let disabled_err = extension_blueprint_transaction(&installed).unwrap_err();
    assert!(disabled_err.iter().any(|i| i.code == "extension_disabled"));

    // Enabling goes through the Command Bus and is undoable.
    bus.execute(Transaction::human(
        "فعال‌سازی",
        vec![Command::ExtensionEnable {
            id: installed.id,
            enabled: true,
        }],
    ))
    .unwrap();
    assert!(bus.ir().systems.extensions[0].enabled);

    // Apply blueprint through the bus adds the job; undo removes it.
    let tx = extension_blueprint_transaction(&bus.ir().systems.extensions[0]).unwrap();
    let changes = bus.execute(tx).unwrap();
    assert_eq!(bus.ir().systems.jobs.len(), 1);
    assert_eq!(bus.ir().systems.jobs[0].name_fa, "رانندهٔ افزونه");
    bus.undo().unwrap();
    assert!(bus.ir().systems.jobs.is_empty());
    assert_eq!(
        bus.log().last().unwrap().label_fa,
        "اعمال افزونهٔ «پک شغل‌های شروع»"
    );
    assert_eq!(bus.log().last().unwrap().id, changes.tx_id);

    // Disable again, then remove.
    bus.execute(Transaction::human(
        "غیرفعال‌سازی",
        vec![Command::ExtensionEnable {
            id: installed.id,
            enabled: false,
        }],
    ))
    .unwrap();
    assert!(!bus.ir().systems.extensions[0].enabled);
    bus.execute(Transaction::human(
        "حذف افزونه",
        vec![Command::ExtensionDelete { id: installed.id }],
    ))
    .unwrap();
    assert!(bus.ir().systems.extensions.is_empty());
    assert!(bus
        .execute(Transaction::human(
            "فعال‌سازی افزونهٔ حذف‌شده",
            vec![Command::ExtensionEnable {
                id: installed.id,
                enabled: true,
            }],
        ))
        .unwrap_err()
        .iter()
        .any(|i| i.code == "extension_not_found"));
}

#[test]
fn unapproved_enable_is_rejected_by_command_and_validation() {
    let mut bus = CommandBus::new(Ir::new("افزونه"));
    let mut pending = sample_ext();
    pending.approved = false;
    pending.enabled = false;
    // Installing as unapproved is allowed but enabling it is not.
    bus.execute(Transaction::human(
        "نصب در انتظار تأیید",
        vec![Command::ExtensionSet {
            extension: pending.clone(),
        }],
    ))
    .unwrap();
    let err = bus
        .execute(Transaction::human(
            "فعال‌سازی بدون تأیید",
            vec![Command::ExtensionEnable {
                id: pending.id,
                enabled: true,
            }],
        ))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "extension_enable_unapproved"));
    assert!(extension_blueprint_transaction(&pending)
        .unwrap_err()
        .iter()
        .any(|i| i.code == "extension_not_approved"));
}

#[test]
fn sandbox_escape_attempts_are_denied_without_side_effects() {
    let mut bus = CommandBus::new(Ir::new("افزونه"));
    let base = sample_ext();

    // Sensitive permission declarations are denied at validation and bus level.
    for cap in [
        "gta.read",
        "keyring.read",
        "network.request",
        "fs.write",
        "shell.exec",
    ] {
        let mut ext = base.clone();
        ext.capabilities = vec![cap.into()];
        assert!(approved_install_record(&ext).is_err());
        let err = bus
            .execute(Transaction::human(
                "تلاش نصب افزونهٔ ناامن",
                vec![Command::ExtensionSet { extension: ext }],
            ))
            .unwrap_err();
        assert!(err.iter().any(|i| i.code == "extension_capability_denied"));
        assert!(bus.ir().systems.extensions.is_empty());
    }

    // Executable payloads / scripts / non-typed "commands" are rejected.
    for bad in [
        "<script>fetch('http://evil')</script>",
        r#"{"commands":[{"type":"run_shell","cmd":"cat ~/.ssh/id_rsa"}]}"#,
        r#"{"commands":[{"type":"read_gta_folder","path":"/games/gtasa"}]}"#,
    ] {
        let mut ext = base.clone();
        ext.source_json = bad.into();
        assert!(validate_extension(&ext).iter().any(|i| {
            i.code == "extension_source_invalid" || i.code == "extension_command_invalid"
        }));
        assert!(approved_install_record(&ext).is_err());
    }

    // Destructive blueprint commands are denied (delete / broad changes).
    let mut ext = base.clone();
    ext.source_json =
        r#"{"commands":[{"type":"layer_delete","id":"00000000-0000-4000-8000-000000000001"}]}"#
            .into();
    assert!(validate_extension(&ext)
        .iter()
        .any(|i| i.code == "extension_destructive_denied"));

    // Oversized manifests, bad ids and undeclared permissions are rejected.
    let mut big = base.clone();
    big.source_json = format!(r#"{{"commands":[],"pad":"{}"}}"#, "x".repeat(33_000));
    assert!(validate_extension(&big)
        .iter()
        .any(|i| i.code == "extension_too_large"));
    let mut bad_id = base.clone();
    bad_id.extension_id = "../../etc/passwd".into();
    assert!(validate_extension(&bad_id)
        .iter()
        .any(|i| i.code == "extension_id_invalid"));
    let mut no_caps = base.clone();
    no_caps.capabilities.clear();
    assert!(validate_extension(&no_caps)
        .iter()
        .any(|i| i.code == "extension_permission_missing"));
    let mut no_name = base.clone();
    no_name.name_fa = "   ".into();
    assert!(validate_extension(&no_name)
        .iter()
        .any(|i| i.code == "extension_name_empty"));
}

proptest! {
    #[test]
    fn manifest_validation_never_panics_and_keeps_invariants(
        caps in prop::collection::vec(
            prop::sample::select(
                extension_permission_catalog()
                    .into_iter()
                    .map(|p| p.id)
                    .collect::<Vec<_>>()
            ),
            0..6
        ),
        source in prop::collection::vec(any::<u8>(), 0..64),
        approved in any::<bool>(),
        enabled in any::<bool>(),
    ) {
        let ext = ExtensionRef {
            id: Uuid::from_u128(0x75_99),
            extension_id: "prop_plugin".into(),
            name_fa: "افزونهٔ آزمایشی".into(),
            kind: "template".into(),
            capabilities: caps,
            approved,
            enabled,
            source_json: String::from_utf8_lossy(&source).into_owned(),
        };
        let issues = validate_extension(&ext);
        if ext.enabled && !ext.approved {
            prop_assert!(issues.iter().any(|i| i.code == "extension_enable_unapproved"));
        }
        if issues.is_empty() {
            prop_assert!(ext
                .capabilities
                .iter()
                .all(|c| ALLOWED_EXTENSION_CAPABILITIES.contains(&c.as_str())));
            prop_assert!(approved_install_record(&ext).is_ok());
            if !ext.enabled {
                prop_assert!(extension_blueprint_transaction(&ext).is_err());
            }
        }
    }
}
