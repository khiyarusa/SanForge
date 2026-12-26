//! Stage 32: real-asset mode importer guarantees — quaternion property tests,
//! read-only COL bounds, nothing derived from the user's GTA install is
//! included in exports, cache stays outside export.

use proptest::prelude::*;
use sanforge_core::codegen::{generate, ExportOptions};
use sanforge_core::realmap::{euler_deg_to_quat, quat_to_euler_deg};
use sanforge_core::{CommandBus, Ir, Target};
use std::fs;
use uuid::Uuid;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(80))]
    #[test]
    fn quaternion_euler_roundtrip_property(
        rx in -80.0f32..80.0,
        ry in -80.0f32..80.0,
        rz in -180.0f32..180.0,
    ) {
        let q1 = euler_deg_to_quat([rx, ry, rz]);
        let e2 = quat_to_euler_deg(q1);
        let q2 = euler_deg_to_quat(e2);
        let dot: f32 = (0..4).map(|i| q1[i] * q2[i]).sum();
        prop_assert!(dot.abs() > 0.999, "dot={dot} e1={:?} e2={:?}", [rx, ry, rz], e2);
        prop_assert!(q2.iter().all(|v| v.is_finite()));
    }
}

#[test]
fn export_never_contains_gta_assets_or_texture_cache() {
    let mut bus = CommandBus::new(Ir::new("بستهٔ خروجی"));
    bus.execute(sanforge_core::Transaction::human(
        "آبجکت",
        vec![sanforge_core::Command::PlaceObject {
            id: Uuid::from_u128(0x3201),
            name: "دیوار".into(),
            model: 2395,
            pos: sanforge_core::Vec3::new(1500.0, -1700.0, 15.0),
            rot: sanforge_core::Vec3::new(0.0, 0.0, 0.0),
        }],
    ))
    .unwrap();
    for target in [Target::OpenMp, Target::Classic] {
        let pkg = generate(bus.ir(), &ExportOptions::with_target(target)).unwrap();
        for f in &pkg.files {
            let lower = f.path.to_lowercase();
            assert!(
                !lower.ends_with(".dff")
                    && !lower.ends_with(".txd")
                    && !lower.ends_with(".col")
                    && !lower.ends_with(".img")
            );
            assert!(!lower.contains("cache") && !lower.contains("gta3"));
        }
    }
}

#[test]
fn col_bounds_read_read_only_and_reject_missing() {
    let dir = std::env::temp_dir().join(format!("sanforge-col-{}", Uuid::new_v4()));
    fs::create_dir_all(dir.join("models/collision")).unwrap();
    let mut col = vec![0u8; 80];
    col[0..4].copy_from_slice(b"COL2");
    col[4..8].copy_from_slice(&80u32.to_le_bytes());
    col[8..13].copy_from_slice(b"house");
    col[30..32].copy_from_slice(&42u16.to_le_bytes());
    for (i, v) in [-5.0f32, -4.0, 0.0, 5.0, 4.0, 8.0].iter().enumerate() {
        col[32 + i * 4..36 + i * 4].copy_from_slice(&v.to_le_bytes());
    }
    col[68..72].copy_from_slice(&7.0f32.to_le_bytes());
    let path = dir.join("models/collision/house.col");
    fs::write(&path, &col).unwrap();
    let before = fs::read_dir(&dir).unwrap().count();
    let bounds = sanforge_core::realgta::read_gta_col_bounds(&dir, "house").unwrap();
    assert_eq!(bounds.model_id, 42);
    assert_eq!(bounds.max, [5.0, 4.0, 8.0]);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), before);
    assert!(sanforge_core::realgta::read_gta_col_bounds(&dir, "missing").is_err());
    assert!(sanforge_core::realgta::read_gta_col_bounds(&dir, "../escape").is_err());
    let _ = fs::remove_dir_all(&dir);
}
