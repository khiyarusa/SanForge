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
