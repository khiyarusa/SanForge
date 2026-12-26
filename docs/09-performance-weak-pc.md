# 09 — Performance budgets (weak PC first)

SanForge must feel light and fast on a weak PC: integrated graphics, 4 GB RAM,
old dual-core. Rich graphics, small footprint. Budgets are tested, not hoped.

## Budgets

| Metric | Budget |
|---|---|
| Installer size | ≤ 60 MB (no game assets, ever) |
| Cold start to living map | ≤ 3 s on weak PC profile |
| Idle RAM | ≤ 350 MB |
| Editor FPS, typical scene | ≥ 30 on integrated graphics |
| Frame time p95 during camera move | ≤ 33 ms |
| Command apply (typical) | ≤ 5 ms; UI never blocks > 50 ms |
| Catalog search (15,702 objects) | ≤ 50 ms to first results |
| Codegen, medium gamemode | ≤ 2 s |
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
