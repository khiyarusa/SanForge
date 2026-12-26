//! Stage 12: accounts, characters, spawn flow, password hashing + SQL params.

use sanforge_core::canonical_json;
use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::systems::AccountConfig;
use sanforge_core::templates::apply_template;
use sanforge_core::{Command, CommandBus, Ir, Target, Transaction};

#[test]
fn accounts_template_generates_hash_and_parameterized_sql() {
    let mut bus = CommandBus::new(Ir::new("حساب تست"));
    let cmds = apply_template(bus.ir(), "accounts_rp").unwrap();
    bus.execute(Transaction::human("قالب حساب", cmds)).unwrap();
    assert!(bus.ir().validate().is_empty());
    assert!(bus.ir().systems.accounts.enabled);
    assert!(bus.ir().systems.admin.enabled);
    for target in [Target::OpenMp, Target::Classic] {
        let pkg = generate(bus.ir(), &ExportOptions::with_target(target)).unwrap();
        let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
        assert!(pawn.contains("SF_HashPassword"));
        assert!(pawn.contains("SF_SQL_ACCOUNT_LOAD"));
        assert!(pawn.contains("WHERE username = ?"));
        assert!(pawn.contains("values (?, ?, ?, ?)") || pawn.contains("VALUES (?, ?, ?, ?)"));
        assert!(pawn.contains("SF_ShowCharacterChoice"));
        assert!(pawn.contains("SF_ShowSpawnChoice"));
        assert!(pawn.contains("SF_AdminCan"));
        assert!(pawn.contains("DIALOG_STYLE_INPUT"));
        assert!(!pawn.contains("password_min_len: 8") || pawn.contains("SF_PASSWORD_MIN_LEN 8"));
        let schema = pkg.file("database/schema.sql").unwrap().content.clone();
        assert!(schema.contains("CREATE TABLE IF NOT EXISTS accounts"));
        assert!(schema.contains("password_hash INTEGER"));
        assert!(schema.contains("CREATE TABLE IF NOT EXISTS characters"));
    }
    // Template application is idempotent.
    let before = canonical_json(bus.ir()).unwrap();
    let again = apply_template(bus.ir(), "accounts_rp").unwrap();
    bus.execute(Transaction::human("دوباره", again)).unwrap();
    assert_eq!(canonical_json(bus.ir()).unwrap(), before);
    // Undo the second (no-op systems) transaction then full template.
    let mut bus2 = CommandBus::new(Ir::new("حساب تست"));
    let cmds = apply_template(bus2.ir(), "accounts_rp").unwrap();
    bus2.execute(Transaction::human("قالب حساب", cmds)).unwrap();
    let after = canonical_json(bus2.ir()).unwrap();
    bus2.undo().unwrap();
    assert!(!bus2.ir().systems.accounts.enabled);
    assert!(bus2.ir().nodes.is_empty());
    bus2.redo().unwrap();
    assert_eq!(canonical_json(bus2.ir()).unwrap(), after);
}

#[test]
fn account_validation_rejects_weak_config() {
    let mut bus = CommandBus::new(Ir::new("اعتبار حساب"));
    let bad = Command::SetAccounts {
        accounts: AccountConfig {
            enabled: true,
            password_min_len: 3,
            max_characters: 0,
            sql_parameterized: false,
            ..AccountConfig::default()
        },
    };
    let err = bus
        .execute(Transaction::human("بد", vec![bad]))
        .unwrap_err();
    assert!(err.iter().any(|i| i.code == "password_too_short"));
    assert!(err.iter().any(|i| i.code == "no_character_slots"));
    assert!(err.iter().any(|i| i.code == "sql_not_parameterized"));
    assert!(!bus.ir().systems.accounts.enabled);
}
