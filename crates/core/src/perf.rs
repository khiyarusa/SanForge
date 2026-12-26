//! Stage 67: Rust core profiling for the hot paths (IR/command Bus, canonical
//! serialization, validation, codegen, map parsing/landuse raster, catalog
//! search) with the budgets from docs/09-performance-weak-pc.md.
//!
//! Exposed end-to-end via `GET /api/perf/profile`, the Help panel button and
//! `sanforge-export --perf`.

use crate::codegen::{self, ExportOptions};
use crate::mapdata::{self, Catalog};
use crate::templates::apply_template;
use crate::{canonical_json, from_canonical, Command, CommandBus, Ir, Target, Transaction, Vec3};
use serde::Serialize;
use std::time::Instant;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
pub struct PerfEntry {
    pub id: String,
    pub label_fa: String,
    pub label_en: String,
    pub ms: f64,
    pub budget_ms: f64,
    pub ok: bool,
    pub detail_fa: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PerfReport {
    pub ok: bool,
    pub entries: Vec<PerfEntry>,
    pub rss_mb: Option<f64>,
    pub memory_budget_mb: f64,
    pub memory_ok: bool,
    pub budget_doc: &'static str,
    pub version: &'static str,
}

fn avg_ms(iterations: u32, mut f: impl FnMut()) -> f64 {
    let iters = iterations.max(1);
    let t = Instant::now();
    for _ in 0..iters {
        f();
    }
    t.elapsed().as_secs_f64() * 1000.0 / iters as f64
}

fn one_shot_ms(mut f: impl FnMut()) -> f64 {
    let t = Instant::now();
    f();
    t.elapsed().as_secs_f64() * 1000.0
}

fn entry(
    id: &str,
    label_fa: &str,
    label_en: &str,
    ms: f64,
    budget_ms: f64,
    detail_fa: &str,
) -> PerfEntry {
    PerfEntry {
        id: id.to_string(),
        label_fa: label_fa.to_string(),
        label_en: label_en.to_string(),
        ms,
        budget_ms,
        ok: ms.is_finite() && ms <= budget_ms,
        detail_fa: detail_fa.to_string(),
    }
}

fn rss_mb() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb: f64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb / 1024.0);
        }
    }
    None
}

/// Deterministic synthetic scene used for command-apply timing (original
/// objects only — no Rockstar assets or map data).
fn bench_bus() -> CommandBus {
    CommandBus::new(Ir::new("SanForge Perf"))
}

fn full_rp_ir() -> Ir {
    let mut bus = bench_bus();
    let cmds = apply_template(bus.ir(), "full_rp").expect("full_rp template available");
    bus.execute(Transaction::human("قالب کامل", cmds))
        .expect("full_rp template applies");
    bus.ir().clone()
}

/// Runs the profiling suite and returns structured timings + budget verdicts.
pub fn profile() -> PerfReport {
    let mut entries = Vec::new();

    // 1) Command Bus: average PlaceObject transaction over 80 commands.
    let mut bus = bench_bus();
    let mut idx: u32 = 0;
    let command_ms = avg_ms(1, || {
        for _ in 0..80 {
            idx += 1;
            let x = 1450.0 + (idx % 40) as f32 * 3.0;
            let y = -1650.0 + (idx % 25) as f32 * 3.0;
            let id = Uuid::from_u128(0x6700_0000_0000_0000_0000_0000_0000_0000 + idx as u128);
            bus.execute(Transaction::human(
                "آبجکت پروفایل",
                vec![Command::PlaceObject {
                    id,
                    name: format!("آبجکت پروفایل {idx}"),
                    model: 1337,
                    pos: Vec3::new(x, y, 20.0),
                    rot: Vec3::new(0.0, 0.0, 0.0),
                }],
            ))
            .expect("valid benchmark object");
        }
    }) / 80.0;
    entries.push(entry(
        "command_apply",
        "اعمال فرمان (میانگین)",
        "Command apply (avg)",
        command_ms,
        5.0,
        "۸۰ فرمان PlaceObject روی Command Bus واقعی",
    ));

    // 2) Full RP IR built through the template + bus (also reused below).
    let full_ir = full_rp_ir();

    // 3) Canonical serialization round-trip.
    let roundtrip_ms = avg_ms(10, || {
        let json = canonical_json(&full_ir).expect("canonical json");
        let back = from_canonical(&json).expect("canonical roundtrip");
        std::hint::black_box(back);
    });
    entries.push(entry(
        "ir_roundtrip",
        "رفت‌وبرگشت JSON کانونیکال IR",
        "Canonical IR round-trip",
        roundtrip_ms,
        100.0,
        "IR کامل RP: serialize + parse",
    ));

    // 4) Validation on the full RP IR.
    let validation_ms = avg_ms(20, || {
        std::hint::black_box(full_ir.validate());
    });
    entries.push(entry(
        "validation_full_rp",
        "اعتبارسنجی IR کامل RP",
        "Full RP IR validation",
        validation_ms,
        50.0,
        "قوانین مختصات، ارجاع‌ها و سقف‌ها",
    ));

    // 5) Codegen open.mp (primary) and classic (compatibility).
    let mut openmp_ok = false;
    let mut classic_ok = false;
    let openmp_ms = one_shot_ms(|| {
        let pkg = codegen::generate(&full_ir, &ExportOptions::with_target(Target::OpenMp))
            .expect("full RP open.mp codegen");
        openmp_ok = pkg.files.len() > 20
            && pkg
                .files
                .iter()
                .any(|f| f.path.ends_with(".pwn") && f.content.contains("SF_"));
    });
    entries.push(entry(
        "codegen_openmp",
        "خروجی Pawn برای open.mp",
        "Pawn codegen (open.mp)",
        openmp_ms,
        2000.0,
        "IR کامل RP → گیم‌مود + اینکلودهای تازه",
    ));

    let classic_ms = one_shot_ms(|| {
        let pkg = codegen::generate(&full_ir, &ExportOptions::with_target(Target::Classic))
            .expect("full RP classic codegen");
        classic_ok = pkg
            .files
            .iter()
            .any(|f| f.path.ends_with(".pwn") && f.content.contains("SF_"));
    });
    entries.push(entry(
        "codegen_classic",
        "خروجی Pawn برای SA-MP کلاسیک",
        "Pawn codegen (SA-MP classic)",
        classic_ms,
        2000.0,
        "همان IR با لایهٔ سازگاری کلاسیک",
    ));

    // 6) Map JSON parsing (placements + vector).
    let placements_parse_ms = avg_ms(3, || {
        let parsed: serde_json::Value =
            serde_json::from_str(mapdata::placements_json()).expect("placements json");
        std::hint::black_box(parsed);
    });
    entries.push(entry(
        "map_parse_placements",
        "خواندن placements.json",
        "Parse placements.json",
        placements_parse_ms,
        250.0,
        "ساختمان‌ها، درخت‌ها و کاربری زمین از دادهٔ عمومی OSAM",
    ));
    let vector_parse_ms = avg_ms(3, || {
        let parsed: serde_json::Value =
            serde_json::from_str(mapdata::vector_json()).expect("vector json");
        std::hint::black_box(parsed);
    });
    entries.push(entry(
        "map_parse_vector",
        "خواندن vector.json",
        "Parse vector.json",
        vector_parse_ms,
        500.0,
        "جاده‌ها، زمین و خط ساحلی از دیتاست عمومی",
    ));

    // 7) Landuse mask rasterization (moved from TS Canvas2D to Rust in stage 67).
    let landuse_ms = one_shot_ms(|| {
        std::hint::black_box(mapdata::rasterize_landuse_mask());
    });
    entries.push(entry(
        "landuse_mask",
        "رستر ماسک کاربری زمین",
        "Landuse mask raster",
        landuse_ms,
        150.0,
        "۲۵۶×۲۵۶ سلول از پالیگون‌های واقعی OSAM",
    ));

    // 8) Terrain height sampling hot path: 10,000 bilinear lookups.
    let height_ms = one_shot_ms(|| {
        let mut acc = 0.0f32;
        for i in 0..100u32 {
            for j in 0..100u32 {
                let x = -2800.0 + i as f32 * 56.0;
                let y = -2800.0 + j as f32 * 56.0;
                acc += mapdata::height_at(x, y).unwrap_or(0.0);
            }
        }
        std::hint::black_box(acc);
    });
    entries.push(entry(
        "terrain_height_sampling",
        "نمونه‌گیری ارتفاع زمین (۱۰هزار نقطه)",
        "Terrain height sampling (10k)",
        height_ms,
        50.0,
        "درون‌یابی دوخطی روی هیت‌فیلد ۵۱۲×۵۱۲",
    ));

    // 9) Catalog open + search average over 30 queries (Persian + English).
    let catalog_open_ms = one_shot_ms(|| {
        let cat = Catalog::open().expect("catalog opens");
        std::hint::black_box(cat.counts().expect("catalog counts"));
    });
    entries.push(entry(
        "catalog_open",
        "باز کردن فهرست SQLite",
        "Catalog open",
        catalog_open_ms,
        300.0,
        "دیتابیس کاتالوگ امبدشده",
    ));
    if let Ok(cat) = Catalog::open() {
        let queries = [
            "Infernus",
            "tree",
            "ماشین",
            "police station",
            "درخت",
            "wall",
            "taxi",
            "خانه",
            "24/7",
            "دیوار",
        ];
        let mut qi = 0usize;
        let search_ms = avg_ms(3, || {
            for _ in 0..10 {
                let q = queries[qi % queries.len()];
                qi += 1;
                let kind = if q == "ماشین" || q == "taxi" || q == "Infernus" {
                    "vehicle"
                } else if q == "خانه" || q == "24/7" || q == "police station" {
                    "place"
                } else {
                    "object"
                };
                let hits = cat.search(q, kind, 20).expect("catalog search");
                std::hint::black_box(hits.len());
            }
        }) / 10.0;
        entries.push(entry(
            "catalog_search",
            "جستجوی کاتالوگ (میانگین)",
            "Catalog search (avg)",
            search_ms,
            50.0,
            "۳۰ کوئری فارسی و انگلیسی با حد ۲۰ نتیجه",
        ));
    }

    let rss = rss_mb();
    let memory_budget_mb = 150.0;
    let memory_ok = rss.map(|mb| mb <= memory_budget_mb).unwrap_or(true);
    let entries_ok = entries.iter().all(|e| e.ok) && openmp_ok && classic_ok;
    PerfReport {
        ok: entries_ok && memory_ok,
        entries,
        rss_mb: rss,
        memory_budget_mb,
        memory_ok,
        budget_doc: "docs/09-performance-weak-pc.md",
        version: crate::SANFORGE_VERSION,
    }
}

pub fn profile_json() -> String {
    serde_json::to_string_pretty(&profile())
        .unwrap_or_else(|e| format!("{{\"ok\":false,\"error\":\"{e}\"}}"))
}
