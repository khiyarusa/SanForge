//! Stage 67: core profiling + landuse mask moved to Rust.
//! Prints the benchmark table with `-- --nocapture` for PROGRESS evidence.

use sanforge_core::{mapdata, perf};

#[test]
fn stage67_profile_respects_docs09_budgets() {
    let report = perf::profile();
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
    assert!(report.entries.len() >= 9, "expected full hot-path suite");
    for id in [
        "command_apply",
        "ir_roundtrip",
        "validation_full_rp",
        "codegen_openmp",
        "codegen_classic",
        "map_parse_placements",
        "map_parse_vector",
        "landuse_mask",
        "terrain_height_sampling",
        "catalog_open",
        "catalog_search",
    ] {
        assert!(
            report.entries.iter().any(|e| e.id == id),
            "missing profile entry {id}"
        );
    }
    for entry in &report.entries {
        assert!(entry.ms.is_finite() && entry.ms >= 0.0);
        assert!(
            entry.ok,
            "budget exceeded: {} = {:.3} ms > {:.3} ms",
            entry.id, entry.ms, entry.budget_ms
        );
    }
    assert!(report.memory_ok, "core RSS over budget");
    assert!(report.ok);
}

#[test]
fn stage67_rust_landuse_mask_is_deterministic_and_real() {
    let mask = mapdata::rasterize_landuse_mask();
    assert_eq!(mask.len(), 256 * 256);
    let with_tint = mask.iter().filter(|c| **c > 0).count();
    assert!(
        with_tint > 1000,
        "expected real OSAM landuse polygons to tint cells, got {with_tint}"
    );
    assert!(mask
        .iter()
        .all(|c| (*c as usize) <= mapdata::LANDUSE_ORDER.len()));
    // Static cached copy served by /api/map/landuse-mask.bin matches exactly.
    assert_eq!(mask, mapdata::landuse_mask_bytes());
    assert_eq!(mask, mapdata::rasterize_landuse_mask());

    // Independent spot check: pick cells inside the first mapped polygon and
    // verify their tint code matches the polygon kind (same convention as TS).
    let placements: serde_json::Value =
        serde_json::from_str(mapdata::placements_json()).expect("placements json");
    let areas = placements["landuse"].as_array().expect("landuse array");
    let mut checked = 0usize;
    for area in areas {
        let kind = area["kind"].as_str().unwrap_or("");
        let Some(idx) = mapdata::LANDUSE_ORDER.iter().position(|k| *k == kind) else {
            continue;
        };
        let pts = area["pts"].as_array().cloned().unwrap_or_default();
        if pts.len() < 3 {
            continue;
        }
        // Try the polygon centroid and a few vertex midpoints until one lands
        // inside (simple average centroid works for most OSAM footprints).
        let mut sx = 0.0;
        let mut sy = 0.0;
        for p in &pts {
            sx += p[0].as_f64().unwrap_or(0.0);
            sy += p[1].as_f64().unwrap_or(0.0);
        }
        let cx = sx / pts.len() as f64;
        let cy = sy / pts.len() as f64;
        let ix = (((cx + 3000.0) / 6000.0) * 256.0).floor() as isize;
        let iy = (((3000.0 - cy) / 6000.0) * 256.0).floor() as isize;
        if (0..256).contains(&ix) && (0..256).contains(&iy) {
            let code = mask[iy as usize * 256 + ix as usize];
            if code > 0 {
                assert_eq!(
                    code,
                    idx as u8 + 1,
                    "cell tint code should match polygon kind {kind}"
                );
                checked += 1;
                if checked >= 5 {
                    break;
                }
            }
        }
    }
    assert!(
        checked >= 3,
        "expected to spot-check mapped landuse cells, got {checked}"
    );
}
