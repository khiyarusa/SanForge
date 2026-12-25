# Visual QA checklist — slice stages 03–05

Checked with the real app (`cargo build --release --bin sanforge-server` + built
`dist/`, headless Chromium WebGL2) via `scripts/screenshots-ui.mjs`; raw metrics
in `screenshots/stage-05/qa-report.json` and screenshots in `screenshots/stage-05/`.

| Item | Result | Evidence |
|---|---|---|
| Canvas ≥ 90% of window | pass | 1440×900: **91.84%**; 1024×640: **90.62%** (top bar 40px/34px, right bar 56px/44px, panels slide over the canvas) |
| Narrow top/right bars | pass | 40px top bar, 56px sidebar (responsive 34/44px below 1100px) |
| Persian shaping correct | pass | Vazirmatn woff2 loaded (`document.fonts.status = loaded`), RTL layout; screenshots 01–06 inspected |
| No vertical letter-under-letter text | pass | all `.area-label` computed `writing-mode: horizontal-tb`; heights ≤ 2× width; screenshots inspected |
| Modern, tidy menus | pass | glass panels, rounded cards, slide-over drawer, hover/focus states, animated status dot; 02-systems / 03-build / 04-export |
| Map alive, real graphics (not mockup) | pass | stylized San Andreas from extracted public data: terrain relief, water shader, roads, 3,600+ instanced buildings, 1,600+ trees, clouds, animated markers/clouds; 01-scene |
| Creator corner present | pass | discreet «ساختهٔ امین» top-left with popover (05-creator-corner.png) |
| No clipping/overlap | pass | screenshots 01–06 inspected; side panels overlay instead of shrinking canvas; labels hide at city zoom to avoid clutter |
| Keyboard navigation basics | pass | native buttons/inputs with focus-visible rings; keys 1–4 switch areas; Esc closes drawer/selection/placement; Del delete, R rotate, Ctrl+D duplicate, Ctrl+Z/Y undo/redo; automated check in qa-report.json |
| Reduced motion | pass | `prefers-reduced-motion: reduce` emulation boots and renders (`screenshots/stage-05/06-small-window-1024.png`); animations/transitions disabled |
| Human Persian copy | pass | reviewed manually: «بذار روی نقشه»، «خروجی بگیر»، «تست بوت سرور»، «چیزی پیدا نشد؛ اسم دیگه‌ای امتحان کن.» |

Screenshots:
- `01-scene.png` — full map view, search-to-place panel, HUD, minimap, bookmarks.
- `02-systems.png` — Systems area card grid.
- `03-build.png` — Build area card grid.
- `04-export.png` — Export & Test panel (open.mp primary + SA-MP classic compat).
- `05-creator-corner.png` — creator corner popover.
- `06-small-window-1024.png` — reduced-motion + small window (canvas 90.62%).

# Final slice gate checklist (stages 00–09)

Final set committed in `screenshots/final/`; generated from the real app with
`scripts/screenshots-final.mjs` (metrics in `screenshots/final/qa-report.json`).

| Item | Result | Evidence |
|---|---|---|
| Canvas ≥ 90% | pass | 1440×900: **91.84%**; 1024×640: **90.62%** |
| Narrow bars | pass | top bar 40px, right sidebar 56px (responsive 34/44px) |
| Persian shaping / no vertical letter-under-letter | pass | Vazirmatn loaded, RTL layout; all sidebar labels `horizontal-tb`; screenshots 01–10 inspected |
| Modern tidy menus | pass | glass panels, slide-over Export/Systems drawers, card grid, hover/focus states |
| Map alive (real extracted data, not mockup) | pass | terrain relief, water, real road network, instanced city blocks/trees, clouds, animated markers; data provenance in `data/provenance.json` |
| Creator corner | pass | «ساختهٔ امین» popover (`final/09-creator-corner.png`) |
| No clipping/overlap | pass | final screenshots inspected; overlay panels keep canvas full-size |
| Search-to-place objects + vehicles end-to-end | pass | placed 2 objects + 1 vehicle via Persian/English search → Command Bus → IR → 3D; `final/02-placement-los-santos.png`; inspector edit rotation 35°; `final/qa-report.json` → `placedTypes: [object, object, vehicle]` |
| Pawn export deterministic + validated | pass | golden open.mp/classic snapshots + proptest determinism; manifest/counts in export drawer |
| Boot test open.mp primary | pass | in-app: «سرور open.mp بالا اومد و گیم‌مود لود شد.» + log `[SanForge] gamemode initialized` (`final/06-export-openmp-boot.png`); golden slice CLI: `final/boot-golden-openmp.json` ok, 0 warnings, 1928 ms |
| Boot test SA-MP classic | pass | in-app: «سرور SA-MP کلاسیک بالا اومد و گیم‌مود لود شد.» + `Number of vehicle models: 1` (`final/07-export-classic-boot.png`); golden slice CLI: `final/boot-golden-classic.json` ok, `Number of vehicle models: 2`, 379 ms |
| Keyboard navigation basics | pass | Tab focus rings; keys 1–4 switch areas; Esc; Del/R/Ctrl+D/Ctrl+Z/Y in scene |
| Reduced motion | pass | emulated `prefers-reduced-motion`; app boots/renders (`final/10-small-window-1024.png`) |
| Human Persian copy | pass | reviewed manually across menus, errors, export/boot results |

Final screenshots:
- `final/01-whole-island.png` — entire stylized San Andreas from extracted public data.
- `final/02-placement-los-santos.png` — tree, wall and Infernus placed via search; inspector selected (rotation 35°), gizmo visible.
- `final/03-san-fierro.png`, `final/04-las-venturas.png`, `final/05-mount-chiliad.png` — city/landmark bookmarks.
- `final/06-export-openmp-boot.png` — export + real open.mp boot test success in Persian.
- `final/07-export-classic-boot.png` — classic SA-MP export + real boot test success with warnings manifest.
- `final/08-systems-panel.png` — Systems area card grid.
- `final/09-creator-corner.png` — creator corner popover.
- `final/10-small-window-1024.png` — reduced-motion 1024×640, canvas 90.62%.

**VISUAL GATE: waiting for Amin's approval of this final set. Stages 10+ blocked.**

