//! Stage 74: shareable project/template packs — SHA-256 hash signing,
//! provenance+license required, sandboxed preview (never executes code, no
//! assets), IR version migration, import via Command Bus with undo.

use proptest::prelude::*;
use sanforge_core::canonical::{canonical_json, normalize_value};
use sanforge_core::pack::{
    export_pack, import_pack, pack_pretty_json, parse_pack, preview_pack, sha256_hex, PackFile,
    PackMeta, PACK_FORMAT,
};
use sanforge_core::systems::CodeFragment;
use sanforge_core::templates::apply_template;
use sanforge_core::{Command, CommandBus, Ir, Transaction, Vec3};
use serde_json::{json, Value};
use uuid::Uuid;

fn full_ir() -> Ir {
    let mut bus = CommandBus::new(Ir::new("پک آزمایشی"));
    let cmds = apply_template(bus.ir(), "full_rp").unwrap();
    bus.execute(Transaction::human("قالب", cmds)).unwrap();
    bus.execute(Transaction::human(
        "آبجکت",
        vec![Command::PlaceObject {
            id: Uuid::from_u128(0x7401),
            name: "ستون".into(),
            model: 1225,
            pos: Vec3::new(1500.0, -1700.0, 15.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .unwrap();
    bus.ir().clone()
}

fn meta() -> PackMeta {
    PackMeta {
        kind: "template".into(),
        title_fa: "قالب تستی".into(),
        description_fa: "برای تست ایمنی پک".into(),
        license: "CC-BY-SA-4.0".into(),
        source: "تست واحد SanForge".into(),
        author_fa: "تست".into(),
    }
}

fn rehash(pack: &mut PackFile) {
    let mut canonical = pack.payload.clone();
    normalize_value(&mut canonical);
    let bytes = serde_json::to_string(&canonical).unwrap();
    pack.content_hash = sha256_hex(bytes.as_bytes());
}

#[test]
fn stage74_sha256_known_vectors_and_export_requirements() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );

    let ir = full_ir();
    let pack = export_pack(&ir, meta()).unwrap();
    assert_eq!(pack.format, PACK_FORMAT);
    assert_eq!(pack.hash_alg, "sha256");
    assert_eq!(pack.content_hash.len(), 64);
    assert!(pack.content_hash.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(pack.payload["license"], "CC-BY-SA-4.0");
    assert_eq!(pack.payload["source"], "تست واحد SanForge");
    // Deterministic: same IR + meta => identical pack + hash.
    let pack2 = export_pack(&ir, meta()).unwrap();
    assert_eq!(pack, pack2);
    let parsed = parse_pack(&pack_pretty_json(&pack)).unwrap();
    assert_eq!(parsed.content_hash, pack.content_hash);

    // Missing provenance/license/kind rejected with Persian issues.
    for (patch, code) in [
        ("license", "pack_license_required"),
        ("source", "pack_source_required"),
        ("title_fa", "pack_title_invalid"),
        ("kind", "pack_kind_invalid"),
    ] {
        let mut m = meta();
        match patch {
            "license" => m.license = "  ".into(),
            "source" => m.source = "".into(),
            "title_fa" => m.title_fa = "".into(),
            _ => m.kind = "plugin".into(),
        }
        let err = export_pack(&ir, m).unwrap_err();
        assert!(
            err.iter()
                .any(|i| i.code == code && !i.message_fa.is_empty()),
            "{patch}: {err:?}"
        );
    }
    assert!(parse_pack("not json").unwrap_err()[0].code == "pack_format_invalid");
}

#[test]
fn stage74_sandbox_preview_hash_tamper_and_blocks_code_assets() {
    let ir = full_ir();
    let mut pack = export_pack(&ir, meta()).unwrap();
    let blank = Ir::new("خالی");

    // Valid preview: hash ok, counts/diff from real IR, nothing mutated.
    let before = canonical_json(&blank).unwrap();
    let preview = preview_pack(&blank, &pack);
    assert!(preview.valid, "preview issues: {:?}", preview.issues);
    assert!(preview.hash_ok);
    assert_eq!(preview.expected_hash, preview.actual_hash);
    assert_eq!(preview.kind, "template");
    assert_eq!(preview.license, "CC-BY-SA-4.0");
    assert!(preview.counts.nodes >= 1);
    assert!(preview.diff["added"].as_u64().unwrap() >= 1);
    assert!(preview.requires_confirmation);
    assert!(preview
        .preview_fa
        .iter()
        .any(|l| l.contains("CC-BY-SA-4.0")));
    assert!(preview.security_checks_fa.len() >= 4);
    assert!(preview.migrated_ir.is_some());
    assert_eq!(
        canonical_json(&blank).unwrap(),
        before,
        "preview must not mutate current IR"
    );

    // Tamper with payload without updating hash -> rejected.
    let mut tampered = pack.clone();
    tampered.payload["title_fa"] = json!("عنوان دست‌کاری‌شده");
    let bad = preview_pack(&blank, &tampered);
    assert!(!bad.valid && !bad.hash_ok);
    assert!(bad.issues.iter().any(|i| i.code == "pack_hash_mismatch"));
    assert!(bad.issues[0].message_fa.contains("دست‌کاری"));

    // Code fragments are stripped on export and rejected if smuggled in.
    let mut with_code = ir.clone();
    with_code.systems.code_fragments.push(CodeFragment {
        id: Uuid::from_u128(0x7402),
        name_fa: "کد".into(),
        region_name: "evil".into(),
        code: "stock Evil() { return 1; }".into(),
        enabled: true,
    });
    with_code.systems.extensions.push(Default::default());
    let clean_pack = export_pack(&with_code, meta()).unwrap();
    assert!(clean_pack.payload["ir"]["systems"]["code_fragments"]
        .as_array()
        .unwrap()
        .is_empty());
    assert!(clean_pack.payload["ir"]["systems"]["extensions"]
        .as_array()
        .unwrap()
        .is_empty());

    // Smuggled code fragment with valid hash -> rejected as code.
    let mut code_pack = pack.clone();
    code_pack.payload["ir"]["systems"]["code_fragments"] = json!([{
        "id": "74027402-7402-4402-8402-740274027402",
        "name_fa": "کد", "region_name": "evil", "code": "stock Evil() { return 1; }", "enabled": true
    }]);
    rehash(&mut code_pack);
    let code_prev = preview_pack(&blank, &code_pack);
    assert!(!code_prev.valid);
    assert!(code_prev
        .issues
        .iter()
        .any(|i| i.code == "pack_code_not_allowed"));

    // Unsafe field / embedded asset / script-like field rejected.
    for (key, val, expected) in [
        ("script", json!("rm -rf /"), "pack_unsafe_field"),
        ("base64", json!("AAAA"), "pack_unsafe_field"),
        (
            "dff_path",
            json!("models/gta3.img"),
            "pack_asset_not_allowed",
        ),
        (
            "preview_image",
            json!("data:image/png;base64,AAAA"),
            "pack_asset_not_allowed",
        ),
    ] {
        let mut bad_pack = pack.clone();
        bad_pack.payload[key] = val;
        rehash(&mut bad_pack);
        let prev = preview_pack(&blank, &bad_pack);
        assert!(!prev.valid, "{key} should be rejected");
        assert!(
            prev.issues.iter().any(|i| i.code == expected),
            "{key}: {:?}",
            prev.issues
        );
    }
    // Unknown payload field (deny_unknown_fields) rejected.
    let mut unknown = pack.clone();
    unknown.payload["exec"] = json!("whoami");
    rehash(&mut unknown);
    assert!(!preview_pack(&blank, &unknown).valid);

    // Missing license after rehash -> rejected with license issue.
    pack.payload["license"] = json!("");
    rehash(&mut pack);
    let no_lic = preview_pack(&blank, &pack);
    assert!(!no_lic.valid);
    assert!(no_lic
        .issues
        .iter()
        .any(|i| i.code == "pack_license_required"));
}

#[test]
fn stage74_preview_then_confirm_import_is_undoable_through_command_bus() {
    let source = full_ir();
    let pack = export_pack(&source, meta()).unwrap();
    let mut bus = CommandBus::new(Ir::new("پروژهٔ فعلی"));
    bus.execute(Transaction::human(
        "آبجکت فعلی",
        vec![Command::PlaceObject {
            id: Uuid::from_u128(0x74aa),
            name: "فعلی".into(),
            model: 1337,
            pos: Vec3::new(1400.0, -1600.0, 15.0),
            rot: Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .unwrap();
    let before_ir = bus.ir().clone();
    let preview = preview_pack(bus.ir(), &pack);
    assert!(preview.valid);
    assert!(
        preview.diff["removed"].as_u64().unwrap() >= 1,
        "current-only node removed by import"
    );

    // No import without explicit confirmation; IR untouched.
    let err = import_pack(&mut bus, &pack, false).unwrap_err();
    assert_eq!(err[0].code, "pack_needs_confirmation");
    assert_eq!(bus.ir(), &before_ir);

    let changes = import_pack(&mut bus, &pack, true).unwrap();
    assert!(changes.label_fa.contains("قالب تستی"));
    assert!(bus.ir().nodes.contains_key(&Uuid::from_u128(0x7401)));
    assert!(!bus.ir().nodes.contains_key(&Uuid::from_u128(0x74aa)));
    assert!(bus.log().last().unwrap().label_fa.contains("قالب تستی"));
    // Undo restores the exact prior project (replace is atomic on the bus).
    bus.undo().unwrap();
    assert_eq!(bus.ir(), &before_ir);
    assert_eq!(
        canonical_json(bus.ir()).unwrap(),
        canonical_json(&before_ir).unwrap()
    );
    bus.redo().unwrap();
    assert!(bus.ir().nodes.contains_key(&Uuid::from_u128(0x7401)));
}

#[test]
fn stage74_ir_version_migration_and_future_rejected() {
    let mut source = Ir::new("پک مخصوص مهاجرت");
    source.nodes.insert(
        Uuid::from_u128(0x7601),
        sanforge_core::IrNode {
            id: Uuid::from_u128(0x7601),
            name: "ستون قدیمی".into(),
            layer: None,
            node: sanforge_core::Node::Object {
                model: 1225,
                pos: Vec3::new(1500.0, -1700.0, 15.0),
                rot: Vec3::new(0.0, 0.0, 0.0),
            },
        },
    );
    let pack = export_pack(&source, meta()).unwrap();
    // Build a v0-style pack: ir object without version/systems/project default.
    let mut v0_payload = pack.payload.clone();
    let mut ir_val: Value = v0_payload["ir"].clone();
    ir_val.as_object_mut().unwrap().remove("version");
    ir_val.as_object_mut().unwrap().remove("systems");
    v0_payload["ir"] = ir_val;
    v0_payload["ir_version"] = json!(0);
    let mut v0_pack = PackFile {
        format: pack.format.clone(),
        hash_alg: pack.hash_alg.clone(),
        content_hash: String::new(),
        exported_by: pack.exported_by.clone(),
        payload: v0_payload,
    };
    rehash(&mut v0_pack);
    let current = Ir::new("فعلی");
    let prev = preview_pack(&current, &v0_pack);
    assert!(prev.valid, "v0 pack must migrate: {:?}", prev.issues);
    assert!(prev.migrated);
    assert_eq!(prev.ir_version_from, 0);
    assert_eq!(prev.ir_version_to, 1);
    assert!(prev.migration_notes_fa.iter().any(|n| n.contains("مهاجرت")));
    let migrated = prev.migrated_ir.unwrap();
    assert_eq!(migrated.version, 1);
    assert_eq!(migrated.nodes.len(), source.nodes.len());
    assert_eq!(migrated.project.name, source.project.name);
    for (id, node) in &source.nodes {
        assert!(migrated.nodes.contains_key(id));
        assert_eq!(migrated.nodes[id].name, node.name);
    }
    // Future version rejected with clear Persian message.
    let mut future = pack.clone();
    future.payload["ir_version"] = json!(99);
    rehash(&mut future);
    let fp = preview_pack(&current, &future);
    assert!(!fp.valid);
    assert!(fp.issues.iter().any(|i| i.code == "pack_future_version"));
}

#[test]
fn stage74_too_large_and_malformed_rejected() {
    let ir = full_ir();
    let mut pack = export_pack(&ir, meta()).unwrap();
    let big = "x".repeat(2 * 1024 * 1024 + 10);
    pack.payload["description_fa"] = json!(big);
    rehash(&mut pack);
    let prev = preview_pack(&Ir::new("فعلی"), &pack);
    assert!(!prev.valid);
    assert!(prev.issues.iter().any(|i| i.code == "pack_too_large"));
    // Invalid IR structure inside payload with valid hash.
    let mut bad = export_pack(&ir, meta()).unwrap();
    bad.payload["ir"] = json!("not-an-object");
    rehash(&mut bad);
    let prev2 = preview_pack(&Ir::new("فعلی"), &bad);
    assert!(!prev2.valid);
    assert!(prev2
        .issues
        .iter()
        .any(|i| i.code == "pack_payload_invalid"));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]
    #[test]
    fn stage74_migration_preserves_nodes_property(
        names in prop::collection::vec("[a-zA-Z0-9_-]{2,12}", 1..8),
        x in -2000.0f32..2000.0f32,
        y in -2000.0f32..2000.0f32,
    ) {
        let mut source = Ir::new("قدیمی");
        for (i, name) in names.iter().enumerate() {
            let id = Uuid::from_u128(0x7500 + i as u128);
            source.nodes.insert(id, sanforge_core::IrNode {
                id,
                name: name.clone(),
                layer: None,
                node: sanforge_core::Node::Object {
                    model: 1337,
                    pos: Vec3::new(x + i as f32, y, 15.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                },
            });
        }
        let pack = export_pack(&source, meta()).unwrap();
        let mut payload = pack.payload.clone();
        let mut ir_val = payload["ir"].clone();
        ir_val.as_object_mut().unwrap().remove("version");
        ir_val.as_object_mut().unwrap().remove("systems");
        payload["ir"] = ir_val;
        payload["ir_version"] = json!(0);
        let mut v0 = PackFile {
            format: pack.format,
            hash_alg: pack.hash_alg,
            content_hash: String::new(),
            exported_by: pack.exported_by,
            payload,
        };
        rehash(&mut v0);
        let prev = preview_pack(&Ir::new("فعلی"), &v0);
        prop_assert!(prev.valid);
        prop_assert!(prev.migrated);
        let migrated = prev.migrated_ir.unwrap();
        prop_assert_eq!(migrated.version, 1);
        prop_assert_eq!(migrated.nodes.len(), source.nodes.len());
        prop_assert_eq!(migrated.project.name.as_str(), "قدیمی");
        for (id, node) in &source.nodes {
            let m = migrated.nodes.get(id).unwrap();
            prop_assert_eq!(m.name.as_str(), node.name.as_str());
            prop_assert_eq!(m.node.position(), node.node.position());
        }
    }
}
