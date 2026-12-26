# 09 — Performance budgets (weak PC first)

SanForge must feel light and fast on a weak PC: integrated graphics, 4 GB RAM,
old dual-core. Rich graphics, small footprint. Budgets are tested, not hoped.

## Budgets

| Metric | Budget |
|---|---|
| Installer size | ≤ 60 MB (no game assets, ever) |
| Frontend bundle (stage 67, tightened) | ≤ 2 MiB total (excl. fonts), JS ≤ 1.5 MiB, entry chunk ≤ 350 KiB |
| Core RSS (server profile, stage 67) | ≤ 150 MB measured; measured ~12–13 MB |
| Cold start to living map | ≤ 3 s on weak PC profile |
| Idle RAM (desktop shell) | ≤ 350 MB |
| Editor FPS, typical scene | ≥ 30 on integrated graphics |
| Frame time p95 during camera move | ≤ 33 ms |
| Command apply (typical) | ≤ 5 ms; UI never blocks > 50 ms |
| Catalog search (15,702 objects) | ≤ 50 ms to first results |
| Codegen, medium gamemode | ≤ 2 s (full RP measured: open.mp 1.9 ms, classic 0.5 ms release) |
| Core map parse | placements ≤ 250 ms; vector ≤ 500 ms |
| Core landuse mask raster / height sampling | ≤ 150 ms / ≤ 50 ms per 10k lookups |
| Project file, medium project | ≤ 20 MB |

## How

- Rust core for IR/commands/validation/codegen/map data; frontend renders and
  sends commands. No heavy logic in the webview.
- Three.js WebGL2 with instancing for repeated props/blocks, LOD tiers,
  frustum + distance culling, merged static geometry per district, texture
  atlases for stylized map, capped pixel ratio on weak GPUs, quality tiers
  auto-detected and user-overridable.
- Streaming the stylized map by district; whole-island view uses low LOD.
- CodeMirror 6 lazy-loaded only when code view opens; dialogs/textdraw editors
  lazy too. Startup bundle stays small.
- SQLite with indexed catalog tables; search in Rust, results paged.
- Change events carry affected UUIDs; views update only what changed.
- Animations transform/opacity only; reduced-motion respected; no layout thrash.
- Background jobs (import, codegen, boot test) on bounded threads with
  progress; cancellation supported.

## Measurement

- Synthetic heavy scene fixture (dense city district + thousands of placements)
  with frame-time recording in CI smoke test; regressions fail the stage.
- Weak-PC profile documented (CPU/GPU/RAM) and used for manual screenshot/FPS
  evidence at visual gates.
- Bundle/installer size checked in CI against budget.

## Real-map streaming budgets (stage 63)

- Real-map instances are grouped per `(model, grid cell)` into `InstancedMesh`
  chunks; per-cell frustum culling + distance visibility runs in the frame loop
  (throttled 120 ms). Extraction caps are chosen by quality tier:

| Tier | Cell size | Stream distance | Max instances | Max models |
|---|---|---|---|---|
| low | 700 m | 1800 m | 600 | 32 |
| medium | 500 m | 3200 m | 1200 | 64 |
| high | 400 m | 5000 m | 2400 | 96 |

- Evidence (synthetic 121-instance building grid fixture, low tier, SwiftShader
  1440×900): 25 chunks; near camera 22 chunks / 110 instances visible,
  21 draw calls, ~23 fps; far camera 3 chunks / 21 instances visible,
  16 draw calls, ~21.3 fps. Stage-59 baseline low-tier map: 17 draw calls,
  24.9k triangles, ~21 fps. No real GTA data is used on CI.

## Stage 67 — Rust core profiling and tightened budgets (2026-12-26)

- Profiling harness: `crates/core/src/perf.rs` (`profile()` / `profile_json()`)
  times command apply, canonical IR round-trip, validation, open.mp + classic
  codegen, placements/vector JSON parse, landuse mask raster, terrain height
  sampling, catalog open/search and process RSS; exposed end-to-end at
  `GET /api/perf/profile`, the Help panel «پروفایل عملکرد هسته» card, and
  `sanforge-export --perf [--perf-out file]`.
- Heavy TS work moved to Rust: the 256×256 OSAM landuse mask is rasterized in
  `mapdata::rasterize_landuse_mask` and served from `/api/map/landuse-mask.bin`
  (previously Canvas2D in the webview during scene construction). Browser
  A/B measurement on the same real placements: old TS Canvas2D **~183–190 ms**
  → Rust **~3.8–4.0 ms** (~45–50× faster); map tints parity confirmed by Rust
  spot checks and the map screenshot.
- Tightened budgets enforced in CI:
  - `scripts/bundle-budget.mjs`: dist total 4 MiB → **2 MiB**, JS 2 MiB →
    **1.5 MiB**; `scripts/perf-gate.mjs`: entry 1.2 MiB → **350 KiB**, plus
    guards that `buildLanduseMask` stays out of `geometry.ts`, `MapView`
    fetches the Rust mask, and the Help profile card exists.
  - `crates/core/tests/stage67_perf.rs` runs `perf::profile()` in `cargo test`
    on every CI push and fails on any budget miss (RSS ≤ 150 MB included).
- Release-profile evidence (`screenshots/stage-67/profile-report.json` and
  `export-perf.json`, CLI `sanforge-export --perf`):

| Hot path | Measured (release) | Budget |
|---|---|---|
| Command apply (avg, 80 PlaceObject) | 0.148 ms | 5 ms |
| Canonical IR round-trip (full RP) | 8.52 ms | 100 ms |
| Validation (full RP) | 0.01 ms | 50 ms |
| Codegen open.mp / classic (full RP) | 1.94 / 0.55 ms | 2000 ms |
| placements.json / vector.json parse | 2.63 / 65.7 ms | 250 / 500 ms |
| Landuse mask raster (256²) | ~4.0 ms (was ~185 ms TS) | 150 ms |
| Terrain height sampling (10k points) | 0.55 ms | 50 ms |
| Catalog open / search avg (30 queries) | 39.0 / 2.34 ms | 300 / 50 ms |
| Core RSS | 12.0 MB (CLI 8.4 MB) | 150 MB |

- Bundle: stage 66 1627.5 KiB total / 1363.8 KiB JS / 270.2 KiB entry →
  stage 67 1630.4 KiB / 1365.7 KiB / 272.1 KiB (+profile card, landuse TS
  removed); well inside the tightened 2 MiB / 1.5 MiB / 350 KiB budgets.
- Startup: browser ready time recorded in `screenshots/stage-67/report.json`
  (no new runtime deps added; landuse work removed from startup path).
