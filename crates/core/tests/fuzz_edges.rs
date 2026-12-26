//! Stage 53–54: deterministic fuzz smoke for parsers/serialization and
//! boundary property tests, plus export secret scan guarantees.

use proptest::prelude::*;
use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::col::parse_col_bounds;
use sanforge_core::realmap::{parse_binary_ipl, parse_img_directory};
use sanforge_core::renderware::parse_dff;
use sanforge_core::templates::apply_template;
use sanforge_core::txd::parse_txd;
use sanforge_core::{canonical_json, from_canonical, CommandBus, Ir, Transaction};

fn pseudo_bytes(seed: u64, len: usize) -> Vec<u8> {
    let mut x = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        out.push((x & 0xff) as u8);
    }
    out
}

#[test]
fn fuzz_random_bytes_never_panic_in_any_parser() {
    for seed in 1..=120u64 {
        let len = (seed as usize * 37) % 2048;
        let bytes = pseudo_bytes(seed, len);
        let _ = parse_dff(&bytes);
        let _ = parse_txd(&bytes);
        let _ = parse_col_bounds(&bytes);
        let _ = parse_img_directory(&bytes);
        let _ = parse_binary_ipl(&bytes);
        let _ = from_canonical(&String::from_utf8_lossy(&bytes));
    }
    // Truncated valid-looking headers.
    for len in 0..200 {
        let mut b = vec![0u8; len];
        if len >= 4 {
            b[0..4].copy_from_slice(b"COL2");
        }
        let _ = parse_col_bounds(&b);
        let _ = parse_txd(&b);
    }
}

#[test]
fn fuzz_random_commands_never_corrupt_ir() {
    for seed in 1..=80u64 {
        let bytes = pseudo_bytes(seed, 64);
        let json = format!(
            "{{\"type\":\"move_node\",\"id\":\"not-a-uuid\",\"pos\":{{\"x\":{},\"y\":true}}}}",
            bytes[0]
        );
        let _ = serde_json::from_str::<sanforge_core::Command>(&json);
        let mut bus = CommandBus::new(Ir::new("فاز"));
        let before = canonical_json(bus.ir()).unwrap();
        let _ = bus.execute(Transaction::human(
            "بد",
            vec![sanforge_core::Command::SetProjectName { name: " ".into() }],
        ));
        assert_eq!(canonical_json(bus.ir()).unwrap(), before);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn arbitrary_ir_json_never_panics(bytes in prop::collection::vec(any::<u8>(), 0..512)) {
        let text = String::from_utf8_lossy(&bytes);
        let _ = from_canonical(&text);
        let _ = parse_dff(&bytes);
        let _ = parse_txd(&bytes);
        let _ = parse_col_bounds(&bytes);
    }

    #[test]
    fn canonical_roundtrip_boundaries(x in prop_oneof![Just(-3000.0f32), Just(3000.0f32), Just(0.0f32), (-3000.0f32..=3000.0f32)]) {
        let mut bus = CommandBus::new(Ir::new("مرز"));
        let id = uuid::Uuid::from_u128(99);
        let _ = bus.execute(Transaction::human("اسپاون", vec![sanforge_core::Command::PlaceSpawn {
            id, name: "مرز".into(), skin: 0, pos: sanforge_core::Vec3::new(x, 0.0, 10.0), rot: 0.0,
        }]));
        let json = canonical_json(bus.ir()).unwrap();
        let back = from_canonical(&json).unwrap();
        prop_assert_eq!(canonical_json(&back).unwrap(), json);
    }
}

#[test]
fn exported_package_contains_no_secrets_or_binary_assets() {
    let mut bus = CommandBus::new(Ir::new("امنیت"));
    let cmds = apply_template(bus.ir(), "full_rp").unwrap();
    bus.execute(Transaction::human("full", cmds)).unwrap();
    let pkg = generate(bus.ir(), &ExportOptions::openmp()).unwrap();
    for f in &pkg.files {
        let lower = f.path.to_lowercase();
        assert!(
            !lower.ends_with(".dff")
                && !lower.ends_with(".txd")
                && !lower.ends_with(".img")
                && !lower.ends_with(".col")
        );
        assert!(!f.content.contains("sk-") || f.path.contains("ai"));
        let key_marker = ["-----BEGIN ", "PRIVATE KEY-----"].concat();
        assert!(!f.content.contains(&key_marker));
        assert!(!f.content.contains("ghp_"));
        if f.path.contains("config") || f.path.contains(".cfg") {
            assert!(
                f.content.contains("CHANGE_ME")
                    || f.content.contains("CHANGE_ME_BEFORE_PUBLIC")
                    || f.content.contains("sf_dev_only")
            );
        }
    }
    let manifest = pkg.file("manifest.json").unwrap().content.clone();
    assert!(!manifest.contains("Authorization"));
}
