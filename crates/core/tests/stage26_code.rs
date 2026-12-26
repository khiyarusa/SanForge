//! Stage 26: direct code editing — user regions preserved on regen, symbol
//! conflicts rejected before export.

use sanforge_core::codegen::{
    extract_user_regions, generate, preserve_user_regions, ExportOptions,
};
use sanforge_core::systems::CodeFragment;
use sanforge_core::{Command, CommandBus, Ir, Target, Transaction};
use uuid::Uuid;

fn fragment(id: u128, region: &str, code: &str) -> CodeFragment {
    CodeFragment {
        id: Uuid::from_u128(id),
        name_fa: "قطعهٔ کاربر".into(),
        region_name: region.into(),
        code: code.into(),
        enabled: true,
    }
}

#[test]
fn user_region_is_emitted_verbatim_and_preserved_on_regen() {
    let mut bus = CommandBus::new(Ir::new("کد مستقیم"));
    let code =
        "stock UserHello()\n{\n    SendClientMessage(0, 0xFFFFFFFF, \"سلام\");\n    return 1;\n}";
    bus.execute(Transaction::human(
        "قطعهٔ کد",
        vec![Command::CodeFragmentSet {
            fragment: fragment(0x2601, "hello_region", code),
        }],
    ))
    .unwrap();
    for target in [Target::OpenMp, Target::Classic] {
        let pkg = generate(bus.ir(), &ExportOptions::with_target(target)).unwrap();
        let pawn = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
        assert!(pawn.contains("// SF-USER-BEGIN hello_region"));
        assert!(pawn.contains(code));
        assert!(pawn.contains("// SF-USER-END hello_region"));
        let regions = extract_user_regions(&pawn);
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].0, "hello_region");
        assert!(regions[0].1.contains("UserHello"));
    }
    let first = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let first_src = first
        .file("gamemodes/sanforge.pwn")
        .unwrap()
        .content
        .clone();
    // Simulate the user editing directly in the generated region, then regen.
    let edited = first_src.replace("سلام", "درود کاربر");
    let second = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let second_src = second
        .file("gamemodes/sanforge.pwn")
        .unwrap()
        .content
        .clone();
    let merged = preserve_user_regions(&edited, &second_src);
    assert!(
        merged.contains("درود کاربر"),
        "previous user region content must win on regen"
    );
    assert!(merged.contains("// SF-USER-BEGIN hello_region"));
    assert!(merged.contains("// SF-USER-END hello_region"));
    assert!(!merged.contains("SendClientMessage(0, 0xFFFFFFFF, \"سلام\");"));
    // Regeneration with no previous file is deterministic.
    let third = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    assert_eq!(second.files, third.files);
}

#[test]
fn generated_symbol_conflict_is_detected_before_codegen() {
    for (i, bad) in [
        "new gSF_td1;",
        "public OnGameModeInit() { return 1; }",
        "stock SF_ObjectCount() { return 1; }",
        "#define SF_OBJECT_COUNT 5",
    ]
    .iter()
    .enumerate()
    {
        let mut bus = CommandBus::new(Ir::new("تداخل"));
        let res = bus.execute(Transaction::human(
            "قطعهٔ خراب",
            vec![Command::CodeFragmentSet {
                fragment: fragment(0x2700 + i as u128, "bad_region", bad),
            }],
        ));
        assert!(res.is_err(), "fragment should conflict: {bad}");
        let issues = res.unwrap_err();
        assert!(
            issues.iter().any(|x| x.code == "fragment_symbol_conflict"),
            "{bad}: {issues:?}"
        );
    }
    // A safe custom symbol is accepted and does not conflict with generated code.
    let mut bus = CommandBus::new(Ir::new("سالم"));
    bus.execute(Transaction::human(
        "قطعهٔ سالم",
        vec![Command::CodeFragmentSet {
            fragment: fragment(
                0x2799,
                "safe_region",
                "stock MyCustomHelper() { return 42; }",
            ),
        }],
    ))
    .unwrap();
    assert!(bus.ir().validate().is_empty());
    // Disabled fragment neither emits nor conflicts.
    let mut bus = CommandBus::new(Ir::new("خاموش"));
    let mut f = fragment(0x2798, "off_region", "new gSF_td1;");
    f.enabled = false;
    bus.execute(Transaction::human(
        "قطعهٔ خاموش",
        vec![Command::CodeFragmentSet { fragment: f }],
    ))
    .unwrap();
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    let src = pkg.file("gamemodes/sanforge.pwn").unwrap().content.clone();
    assert!(!src.contains("SF-USER-BEGIN off_region"));
}
