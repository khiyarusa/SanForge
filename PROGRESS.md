# PROGRESS — SanForge

Ledger of stage completion. A stage counts as done only with a pushed commit,
green CI, and evidence recorded here (plus screenshots for visual stages).

## Status

- Current stage: 09 — **HARD STOP / VISUAL GATE reached**.
- Visual gate: final screenshots of the stage 00–09 slice are committed in
  `screenshots/final/` and are **awaiting Amin's visual approval**.
  Deep work (stage 10+) is **blocked** until that approval — the builder stopped.

## Stage log

| Stage | Title | Status | Commit | CI | Evidence |
|---|---|---|---|---|---|
| 00 | Repo, CI and toolchain pins | done | `03ce1c5` | green (run 51775680184) | Rust workspace (`crates/core`, `crates/server`), Tauri 2 skeleton (`src-tauri`), Svelte 5 + TS + Vite shell with narrow top/right bars and creator corner; tests 2 Rust + 2 frontend; dist 244.8 KiB / JS 41.2 KiB within budget; docs/07 pinned + licenses re-checked 2026-12-25 (open.mp v1.6.7.3218, pawncc 3.10.10, …); app shell screenshot verified locally |
| 01 | IR core and Command Bus | done | `751c179` | green (run 51777560860) | Typed IR nodes (Object/Vehicle/Spawn) with UUIDs, canonical JSON (sorted keys, normalized floats), typed Command enum with requires/ensure/apply→inverse, atomic transactions, undo/redo/history, SQLite save/load + autosave recovery; proptest: apply→inverse identity, transaction atomicity, canonical round-trip; 9 Rust tests + HTTP bridge smoke (422 out-of-range, undo restores) |
| 02 | Map data pipeline (public sources) | done | `f595e82` | green (run 51786611917) | `scripts/fetch_map_data.py` downloads/normalizes public data; `data/provenance.json` records URL/license/date/transform/sha256 per dataset; vector map from Toliak/San-Andreas-vector-map (Apache-2.0) parsed to world coords (land 4 polys, roads 533+508 polys, offroad 22); terrain heightfield from MapAndreas SAmin.hmap resampled 512×512 cm (max 521.67 m at Mount Chiliad [-2436.4,-1614.5]); catalogs SQLite: 11,335 objects (Prineside 11,329 + 6 extra open.mp docs custom; baseline ~15,702 discrepancy noted — all entries unique in 0..19999), 212 vehicles (400–611), 311 skins (0–311 except nonexistent 74), 128 interiors, 110 places; Rust `height_at` bilinear lookup + catalog search tested (6 mapdata tests + 7 prior); HTTP smoke height/search/counts |
| 03 | Stylized San Andreas 3D map | done | `5ed4894` | green (run 51800638377) | Three.js WebGL2 stylized island from extracted data: terrain heightfield relief (512² source, 256/128 LOD), water shader, compound-path road texture overlay, 3,589 instanced city buildings, 1,672 instanced trees, clouds, city/landmark markers; camera orbit/pan/zoom/fly + WASD + double-click + minimap teleport + 5 bookmarks; weak-PC tiers low/medium/high with auto-detect, culling, instancing, capped pixelRatio, adaptive downgrade; Persian RTL HUD, canvas ~91%; screenshot set 1 committed (`screenshots/stage-03/01..05`); perf smoke (medium default: 28 draw calls, 133k tris, ~24-29 fps SwiftShader) + 10 Rust + 6 frontend tests |
| 04 | Placement editing on the map | done | `2168a0a` | green (run 51810777121) | Search-to-place panel (Persian+English aliases in Rust: درخت→tree, ماشین→vehicles, هلیکوپتر→Helicopters, …) places objects/vehicles via Command Bus transactions; 3D stylized nodes rendered from IR state; click-select, drag ground/axis gizmo, ground+grid snap, double-click fly, inspector form (name/X/Y/Z/rotation, snap, rotate 90°, ground snap, duplicate, delete), keyboard Del/Esc/R/Ctrl+D/Ctrl+Z/Y; undo/redo sync from IR; Persian error toast on validation; terrain heightfield post-process (7×7 median + urban >40m compression) removes MapAndreas skyscraper-roof spikes; screenshot set 2 (`screenshots/stage-04/01..03` + report.json: wall+tree+Infernus placed, rot 45°, X moved 1620); tests 13 Rust + 6 frontend; bundle 884.6 KiB |
| 05 | UI shell: menus, Persian copy, creator corner | done | `e66b15b` | green (run 51813042643) | Polished RTL shell: 40px top bar, 56px right sidebar with Scene/Systems/Build/Export switcher (keys 1–4), slide-over drawer with system/build cards and export target panel (open.mp primary badge, SA-MP classic compat, validation row), creator corner popover «ساختهٔ امین», hover/transition motion, reduced-motion media queries, focus rings, Esc/keys; screenshot QA script + `screenshots/qa-checklist.md`: canvas 91.84% (1440×900) / 90.62% (1024×640), horizontal Persian labels, fonts loaded, keyboard areas, reduced motion all pass; 6 UI screenshots committed |
| 06 | Pawn codegen v1 (open.mp primary) | done | `5a90bd6` | green (run 51822374993) | Pure deterministic `codegen::generate`: validation-before-codegen (coords/limits/names, Persian issues), sectioned Pawn gamemode with CreateObject/CreateVehicle/AddPlayerClass for open.mp + config.json/README-FA.md/database schema/manifest.json (pinned versions, counts, feature table, files), embedded pinned open.mp v1.6.7.3218 includes (MPL-2.0, 38 files); golden open.mp slice (`crates/core/tests/golden/openmp`) + classic golden + manifest/file-list invariants; proptest codegen determinism 32 cases + invalid-coordinate gate; 4 codegen tests + 13 existing Rust; POST `/api/export` returns 42 files; Export drawer buttons + file tabs + code preview wired; bundle 894.8 KiB |
| 07 | Classic SA-MP compatibility layer v1 | done | `614547a` | green (run 51834117280) | Classic target generated from same IR: `#include <a_samp>`, `AddStaticVehicleEx` fallback for vehicles, full weapon args for AddPlayerClass, `server.cfg` (rcon placeholder, gamemode0, port 7777), original `includes/a_samp.inc` compat v1 (#pragma rational Float, standard 0.3.7 natives), `README-FA.md`, `manifest.json`; feature support table in codegen (native/fallback/plugin per capability), warnings list populated (vehicle fallback + SQLite plugin note); golden classic snapshot; compile verified clean (0 errors/warnings) with pinned pawncc 3.10.10 and booted on real SA-MP 0.3.7-R2-2-1 server: log shows `[SanForge] gamemode initialized` + `gamemode starting`, 0 plugins needed; docs/07 updated with pinned classic server archive + sha256 + compat include license |
| 08 | Compile + boot test harness | done | `5edcc20` | green (run 51840436469, boot job success) | Rust `core::boot` harness: validation → codegen → pawncc 3.10.10 compile (fails on errors AND warnings) → real headless server boot with log polling & fail on Runtime Error/script error/missing plugin, temp runtime isolated under /tmp, cleanup; `sanforge-boot` CLI + `/api/boot-test` endpoint; `scripts/setup_toolchain.sh` downloads pinned open.mp v1.6.7.3218, pawncc 3.10.10, SA-MP 0.3.7-R2-2-1 (sha256 verified, codeload fallback); CI `boot` job runs both targets natively; local evidence (qemu-i386 in sandbox): open.mp `ok:true compile_ok:true compile_warnings:[] boot_ok:true` log `[SanForge] gamemode initialized` + `gamemode starting`, 2063 ms; classic `ok:true` log `SA-MP Dedicated Server v0.3.7-R2`, `[SanForge] gamemode initialized`, `Number of vehicle models: 2`, 489 ms; in-app Export & Test Persian result wired & screenshotted (`screenshots/stage-08/01-export-openmp-boot.png`, `02-export-classic-boot.png`, report.json) |
| 09 | SLICE GATE: screenshots + stop for Amin | done | `2106083` | green (run 51842197094, all 4 jobs incl. boot) | Final slice screenshot set committed to `screenshots/final/`: 01 whole island, 02 placement in Los Santos (tree+wall+Infernus via search-to-place, inspector rotation 35°, gizmo, 3 items on map), 03 San Fierro, 04 Las Venturas, 05 Mount Chiliad, 06 Export & Test open.mp real boot success in Persian, 07 Export & Test classic SA-MP boot success with warnings manifest, 08 Systems panel, 09 creator corner, 10 reduced-motion 1024×640; `screenshots/qa-checklist.md` final gate checks all pass + `final/qa-report.json` (canvas 91.84% / 90.62% small, horizontal Persian labels, creator present, no page errors); golden slice boot evidence JSON committed: `final/boot-golden-openmp.json` (ok, 0 warnings, `[SanForge] gamemode initialized`, 1928 ms) and `final/boot-golden-classic.json` (ok, `Number of vehicle models: 2`, 379 ms); in-app slice export (3 placed items) boot logs: open.mp `[SanForge] gamemode initialized` + `gamemode starting`, classic `[SanForge] gamemode initialized` + `Number of vehicle models: 1`. **STOP — awaiting Amin visual approval, stage 10+ blocked.** |
| 10–59 | Deep build (blocked by visual gate) | blocked | — | — | Do not start until Amin approves `screenshots/final/`. |

## Notes

- Documentation set created by Moz before stage 00: `docs/00`–`docs/12`,
  `docs/stages/stage-00.md` … `stage-59.md`, skills in `.opencode/skills/`.
- Locked: open.mp is the primary target; SA-MP classic is the compatibility
  target. Output runs on both, open.mp first.
- Locked owner directives respected: map data extracted from public open sources
  with provenance/license per dataset (`data/provenance.json`, no Rockstar
  assets); first-slice IR + Command Bus is the single mutation path for both
  human authoring and the future in-tool AI agent.

## Stage 09 slice gate — evidence (for Amin's approval)

- Stop state: stages 00–09 complete; **no stage 10+ work started**. Builder stopped.
- Final screenshots (committed, `screenshots/final/`):
  `01-whole-island.png`, `02-placement-los-santos.png`, `03-san-fierro.png`,
  `04-las-venturas.png`, `05-mount-chiliad.png`, `06-export-openmp-boot.png`,
  `07-export-classic-boot.png`, `08-systems-panel.png`, `09-creator-corner.png`,
  `10-small-window-1024.png`.
- Visual QA checklist: `screenshots/qa-checklist.md` — all pass
  (`screenshots/final/qa-report.json`: canvas 91.84% at 1440×900 / 90.62% at
  1024×640, fonts loaded, labels horizontal-tb, creator corner «ساختهٔ امین»,
  no page errors).
- Golden slice project (2 objects, 2 vehicles, 1 class) boot evidence:
  - open.mp **v1.6.7.3218** (primary): `compile_ok: true`, `compile_warnings: []`,
    `boot_ok: true`, log: `[SanForge] gamemode initialized` /
    `[SanForge] gamemode starting`, 1928 ms —
    `screenshots/final/boot-golden-openmp.json`.
  - SA-MP classic **0.3.7-R2-2-1** (compatibility): `compile_ok: true`,
    `compile_warnings: []`, `boot_ok: true`, log:
    `[SanForge] gamemode initialized` / `[SanForge] gamemode starting` /
    `Number of vehicle models: 2`, 379 ms —
    `screenshots/final/boot-golden-classic.json`.
- CI (pushed commits `2106083` + this ledger commit): all jobs green, including
  `boot` job that downloads the pinned toolchain and runs both boot tests.
- **Awaiting Amin's visual approval of `screenshots/final/` before any stage 10+ work.**
