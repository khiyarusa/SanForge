# 17 — Accessibility + fa/en completeness (stage 77)

## Bilingual coverage

- `src/lib/messages.json` + `src/lib/i18n.ts`: central shell catalog (55
  keys, identical fa/en key sets, placeholder parity checked). Used by
  `App.svelte` for topbar, sidebar, drawer, scene budget, creator popover and
  export controls.
- All 18 Svelte components are language-aware: `lang` prop is passed from
  `App.svelte` to `MapView`, `SystemsPanel`, `ExportTools`, `DialogBuilder`,
  `TextdrawEditor`, `LogicBuilder`, `CodeEditor`, `AiPanel`, `HelpPanel`,
  `PackPanel`, `PluginManager`, `OpenMpParity`, `CompatMatrix`,
  `CodegenQuality`, `BalanceDashboard`; `Skeleton`/`EmptyState` are content-
  agnostic. Bilingual `tr(fa, en)` pairs: 447 in source, 26 frontend tests.
- Verified coverage: `scripts/i18n-audit.mjs` (CI frontend job) gates:
  catalog fa/en key parity/emptiness/placeholders; every component has a
  `lang` prop + bilingual markup; every simple `tr()` pair is non-empty
  fa→en; no hardcoded Persian `aria-label`/`placeholder`/`title`/`alt`
  attributes. Result: `screenshots/stage-77/i18n-audit.json` (ok, 55 catalog
  keys, 18/18 components, 447 pairs, 961 Persian content lines).
- Honest scope: project data names (`name_fa`) and backend `message_fa`
  diagnostics remain Persian by design (names are user/project data); the
  UI chrome, navigation, build panels, Help, Export/Test, Packs, Plugins,
  AI, Balance, Parity/Matrix/Quality panels are bilingual. `docs/copy-audit.md`
  tracks human phrasing.

## Keyboard, focus and screen-reader

- Skip link «پرش به نقشه» / “Skip to map” appears on first Tab and moves focus
  to the map canvas (`#viewport`, `tabindex=0`).
- `focus-visible` outline (2px solid accent, offset 2px) on buttons, inputs,
  selects, textareas and links (`src/app.css`, unit-tested in
  `a11y.test.ts`).
- Keys 1–6 switch areas; Esc closes drawer/creator/placement; Ctrl+Z /
  Ctrl+Shift+Z undo/redo. Sidebar buttons expose `aria-keyshortcuts`,
  `aria-current`, `aria-label`; drawer has labelled close; theme/language
  toggles have `aria-label` + `aria-pressed`; status/error/toasts use
  `role=status`/`role=alert` + `aria-live`.
- Canvas, minimap, search, inspector, navigation, GTA read-only panel and
  modals carry provincial `aria-label`s (26 labelled controls measured).
- Theme toggle (☀/☾, persisted in `localStorage`) switches dark/light; light
  tokens overridden in `src/app.css` with contrast test tokens added to
  `a11y.test.ts`; measured in-app contrast: dark 15.95/8.14, light
  17.73/9.81 (all ≥ WCAG AA 4.5, headings ≥ 7).
- RTL/LTR: `.shell` no longer forces `direction: rtl`; it follows the `dir`
  attribute. Verified sidebar mirrors from x=0 (RTL) to x=1384 (LTR) at
  1440×900, drawer/panels follow lang direction, labels stay horizontal-tb.

## Evidence

- `screenshots/stage-77/`: `01-skip-link-focus-dark-fa.png`,
  `02-help-dark-fa.png`, `03-help-dark-en.png`, `04-help-light-en.png`,
  `05-help-light-fa.png`, `i18n-audit.json`, `report.json` — all 14 checks
  true (skip link + keyboard focus, FA/EN dark, light theme active + FA/EN,
  contrast AA, RTL/LTR mirrored, focus-visible, screen-reader labels,
  i18n audit clean, canvas 91.84%, horizontal labels, creator, no page
  errors).
- Lazy-loaded Help/Parity/Compat/Quality chunks keep the entry at 334.8 KiB
  (perf-gate ≤350 KiB) and total 1753.4 KiB / JS 1463.3 KiB within budget.
