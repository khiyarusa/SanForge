//! Stage 76 — security + fuzz corpus hardening tests: committed synthetic
//! corpus runs panic-free and deterministic, export secret scan covers both
//! targets and detects injected secret markers, corpus files are labelled.

use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::pack::{export_pack, pack_pretty_json, PackMeta};
use sanforge_core::security::{
    export_security_scan, find_secret_markers, fuzz_corpus_report, BANNED_ASSET_EXTENSIONS,
    EXPORT_SCAN_SCHEMA, FUZZ_CORPUS_SCHEMA,
};
use sanforge_core::systems::CodeFragment;
use sanforge_core::templates::apply_template;
use sanforge_core::{Command, CommandBus, Ir, Transaction};
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

fn full_rp_bus() -> CommandBus {
    let mut bus = CommandBus::new(Ir::new("امنیت"));
    let cmds = apply_template(bus.ir(), "full_rp").unwrap();
    bus.execute(Transaction::human("full_rp", cmds)).unwrap();
    bus
}

#[test]
fn fuzz_corpus_runs_panic_free_and_deterministically() {
    let first = fuzz_corpus_report();
    let second = fuzz_corpus_report();
    assert_eq!(first, second, "corpus report must be deterministic");
    assert_eq!(first.schema, FUZZ_CORPUS_SCHEMA);
    assert!(first.ok, "corpus failures: {:?}", first.failures);
    assert!(first.fixture);
    assert_eq!(first.total_panics, 0);
    assert_eq!(first.failures.len(), 0);
    assert!(
        first.total_cases >= 60,
        "expected broad corpus, got {}",
        first.total_cases
    );
    let ids: Vec<&str> = first.parsers.iter().map(|p| p.id.as_str()).collect();
    for expected in [
        "dff",
        "txd",
        "col",
        "img",
        "ipl_text",
        "ipl_binary",
        "json",
        "command",
    ] {
        assert!(ids.contains(&expected), "missing parser row {expected}");
    }
    assert!(first.parsers.iter().all(|p| p.panics == 0 && p.fixture));
    assert!(first.parsers.iter().any(|p| p.accepted > 0));
    // Both valid-ish synthetic cases and malformed cases are present (parsers
    // reject malformed input cleanly rather than panicking).
    assert!(first.parsers.iter().any(|p| p.rejected > 0));
}

#[test]
fn committed_corpus_files_are_labelled_synthetic_json() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fuzz_corpus");
    let entries: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert!(entries.len() >= 8);
    for path in entries {
        let fname = path.file_name().unwrap().to_string_lossy().to_string();
        assert!(fname.ends_with(".json"), "corpus must be JSON, got {fname}");
        for ext in BANNED_ASSET_EXTENSIONS {
            assert!(
                !fname.to_ascii_lowercase().ends_with(ext),
                "banned extension in corpus filename: {fname}"
            );
        }
        let text = fs::read_to_string(&path).unwrap();
        let doc: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(doc["format"], "sanforge-fuzz-corpus/v1");
        assert_eq!(doc["fixture"], true, "{fname} must be labelled fixture");
        assert!(doc["note_fa"].as_str().unwrap_or("").contains("ساختگی"));
        assert!(doc["license"].as_str().unwrap_or("").contains("synthetic"));
        assert!(!doc["cases"].as_array().unwrap().is_empty());
    }
}

#[test]
fn secret_marker_detector_catches_common_token_shapes() {
    let openai = format!("{}{}", "sk-", "A1b2C3d4E5f6G7h8I9j0");
    let github = format!("{}{}", "github_pat_", "x".repeat(24));
    let aws = format!("{}{}", "AKIA", "IOSFODNN7EXAMPLE");
    let private_block = format!("{}{}", "-----BEGIN RSA ", "PRIVATE KEY-----");
    let slack = format!("{}{}", "xoxb-", "1234567890-abcdefghij");
    let google = format!("{}{}", "AIza", "SyA1234567890abcdefghij");
    let npm = format!("{}{}", "npm_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let bearer = format!("{}{}", "Authorization: Bearer ", "a".repeat(24));
    for (marker, expected) in [
        (&openai, "openai_style_key"),
        (&github, "github_fine_grained_token"),
        (&aws, "aws_access_key"),
        (&private_block, "private_key_block"),
        (&slack, "slack_token"),
        (&google, "google_api_key"),
        (&npm, "npm_token"),
        (&bearer, "bearer_header"),
    ] {
        let found = find_secret_markers(marker);
        assert!(
            found.contains(&expected),
            "expected {expected}, got {found:?}"
        );
    }
    assert!(find_secret_markers("a normal README with no tokens").is_empty());
    // The fake values are assembled at runtime and never stored in the repo.
    assert!(find_secret_markers("تشخیص: Authorization: Bearer abc.def-ghi").is_empty());
}

#[test]
fn export_security_scan_clean_for_both_targets_and_catches_injection() {
    let bus = full_rp_bus();
    let report = export_security_scan(bus.ir());
    assert_eq!(report.schema, EXPORT_SCAN_SCHEMA);
    assert!(report.ok, "issues: {:?}", report.issues);
    assert_eq!(
        report.targets,
        vec!["openmp".to_string(), "classic".to_string()]
    );
    assert!(report.files_scanned > 20);
    assert!(report.checks_fa.len() >= 4 && report.checks_en.len() >= 4);
    assert!(report.rules_fa.iter().any(|r| r.contains("npm_")));

    // Inject a user code fragment with a secret-like token; both open.mp and
    // classic export the user region, so the scan must flag it.
    let fake = format!("{}{}", "sk-", "Z9y8X7w6V5u4T3s2R1q0");
    let mut dirty = bus.ir().clone();
    dirty.systems.code_fragments.push(CodeFragment {
        id: Uuid::from_u128(0x76_01),
        name_fa: "قطعهٔ تست امنیت".into(),
        region_name: "security_fixture".into(),
        code: format!("// fixture only {}", fake),
        enabled: true,
    });
    let dirty_report = export_security_scan(&dirty);
    assert!(!dirty_report.ok);
    assert!(dirty_report
        .issues
        .iter()
        .any(|i| i.contains("openai_style_key")));

    // Pack export strips code fragments and the JSON contains no secret.
    let meta = PackMeta {
        kind: "template".into(),
        title_fa: "پک امن".into(),
        description_fa: "تست".into(),
        license: "MIT".into(),
        source: "تست واحد SanForge".into(),
        author_fa: "تیم تست".into(),
    };
    let pack = export_pack(&dirty, meta).unwrap();
    let pack_text = pack_pretty_json(&pack);
    assert!(find_secret_markers(&pack_text).is_empty());
    assert!(!pack_text.contains("security_fixture"));
}

#[test]
fn fuzz_corpus_commands_never_break_bus_invariants() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fuzz_corpus");
    let doc: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("command_cases.json")).unwrap()).unwrap();
    for case in doc["cases"].as_array().unwrap() {
        let text = case["text"].as_str().unwrap_or("");
        if let Ok(cmd) = serde_json::from_str::<Command>(text) {
            let mut bus = CommandBus::new(Ir::new("فاز"));
            let before = sanforge_core::canonical_json(bus.ir()).unwrap();
            let res = bus.execute(Transaction::human("فاز", vec![cmd]));
            if res.is_err() {
                assert_eq!(sanforge_core::canonical_json(bus.ir()).unwrap(), before);
            } else {
                assert!(bus.ir().validate().is_empty());
            }
        }
    }
    // Golden + full RP codegen still clean both targets.
    for opts in [ExportOptions::openmp(), ExportOptions::classic()] {
        assert!(generate(full_rp_bus().ir(), &opts).is_ok());
    }
}
