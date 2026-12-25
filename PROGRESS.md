# PROGRESS — SanForge

Ledger of stage completion. A stage counts as done only with a pushed commit,
green CI, and evidence recorded here (plus screenshots for visual stages).

## Status

- Current stage: 07 (Classic SA-MP compatibility layer v1)
- Visual gate: screenshots of the stage 00–09 slice are NOT yet approved by Amin.
  Deep work (stage 10+) is blocked until that approval.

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
| 07–09 | Vertical slice (see docs/12-stage-plan.md) | pending | — | — | — |
| 10–59 | Deep build (blocked by visual gate) | pending | — | — | — |

## Notes

- Documentation set created by Moz before stage 00: `docs/00`–`docs/12`,
  `docs/stages/stage-00.md` … `stage-59.md`, skills in `.opencode/skills/`.
- Locked: open.mp is the primary target; SA-MP classic is the compatibility
  target. Output runs on both, open.mp first.
