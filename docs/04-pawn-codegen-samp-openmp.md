# 04 — Pawn codegen: open.mp primary, SA-MP classic compatibility

## Target policy (locked)

- **open.mp is the primary target.** New features are designed and tested for
  open.mp first; it is newer and stronger, and SanForge uses that strength
  (modern stdlib, components, better limits handling).
- **SA-MP classic is the compatibility target.** The same project must run on
  classic SA-MP. The compatibility layer provides fallbacks/polyfills or clear
  warnings; it never silently emits a broken gamemode.
- Overall: output runs on SAMP — both servers, open.mp first.

## Verified technical facts (re-check + pin at build time)

These were verified during research; the builder re-checks the latest release
on the day of the relevant stage and pins exact versions in
`07-tools-versions-licenses.md` and in the export manifest:

- open.mp server **v1.6.7.3218** (pin; re-check releases before pinning).
- Pawn compiler **pawncc 3.10.11**.
- **sampctl 1.17.0** for package/dependency management where used.
- Linux server is **32-bit**, default port **7777/UDP**, log `server_log.txt`.
- Runtime Error 19 = missing plugin/function; crashdetect is the standard
  diagnostic plugin and ships in the test-server profile.
- World coordinates **-3000 … +3000**.
- Catalogs: ~**15,702 objects**, **212 vehicles**, skins **0–311**.
- Limits: **1,000** simultaneous objects, **2,000** vehicles, **320** classes,
  **2,048** global textdraws, **256** per-player textdraws, dialog text
  **4,096** chars. Streamer is required for large maps beyond object limits.
- Textdraw canvas: **640×448**.

## Export package (complete, standalone)

An export is a folder/zip the user can run without SanForge:

```
export/
  gamemodes/<name>.pwn        (source, readable, commented in Persian/English)
  gamemodes/<name>.amx        (compiled)
  includes/                   (exactly the includes used, pinned versions)
  plugins/ or components/     (per target: classic plugins / open.mp components)
  server.cfg  (classic)  /  config.json (open.mp)
  database/                   (SQLite file + schema, or MySQL schema .sql)
  README-FA.md                (how to run, in human Persian)
  manifest.json               (target, pinned versions, feature warnings)
```

- Default database **SQLite**; **MySQL** is a user option (R41-4 plugin line
  for classic; open.mp equivalent component). Schema generated from IR.
- Config generation covers: hostname, port, maxplayers, gamemode, plugins/
  components, rcon password placeholder (never a real secret), announce/query
  settings, stream distance/rate tuned to map size.

## Codegen rules

- Codegen is a pure function: IR + target + options → files. Deterministic
  output (sorted, stable formatting) so golden tests diff cleanly.
- Generated Pawn is readable and sectioned (header, defines, enums, globals,
  callbacks, systems, commands, helpers). A human can take over the code.
- User code fragments live in marked regions; regeneration preserves them
  verbatim. If a fragment conflicts with generated symbols, validation warns
  before export with a jump-to-fix.
- Validation before codegen: limits (objects/vehicles/classes/textdraws/dialog
  length), dangling references, duplicate command names, economy sanity,
  coordinate range, interior IDs, skin/vehicle/object ID ranges. Issues are
  Persian, human, and actionable; errors block export, warnings don't.
- Large maps: automatically switch object emission to Streamer dynamic objects
  past safe thresholds, with per-area streaming settings from the Scene layers.
- Commands/dialogs/textdraws get generated dispatch tables; no hand-maintained
  giant switch statements in user space.
- String handling: Persian text in dialogs/chat is emitted with correct
  encoding for the target; length-checked against dialog/chat limits.

## Compatibility layer design

Each IR capability declares per-target support:

| Support | Meaning | Codegen behavior |
|---|---|---|
| native | exists on target | emit directly |
| fallback | equivalent exists | emit fallback, note in manifest |
| plugin | needs plugin/component | include pinned plugin, config entry |
| unsupported | no equivalent | classic export blocked for that feature with clear Persian explanation + suggested alternative |

Examples: open.mp-only natives get classic polyfills where semantics match;
where they don't, the user chooses: drop feature for classic, or export
open.mp-only. The choice is recorded in the project, not re-asked every export.

## Compile + boot test (mandatory)

Compiling is not done. Every export profile and every CI golden run:

1. Compile with pinned pawncc; warnings treated as issues to fix, not noise.
2. Boot the pinned server (open.mp primary; classic profile too) headless on a
   test port with the exported package.
3. Wait for the gamemode-loaded line in `server_log.txt`; fail on Runtime
   Error 19, crashdetect reports, or missing-plugin lines.
4. Run scripted smoke checks where possible (RCON queries, log assertions).
5. Record evidence (log excerpt + versions) in the export manifest / PROGRESS.

The in-app Export & Test area runs the same pipeline and shows the result in
plain Persian: «سرور بالا اومد، گیم‌مود لود شد» or exactly what failed.

## open.mp parity matrix (stage 70, updated 2026-12-26)

Every capability declares its per-target support (`native` / `fallback` /
`plugin` / `disabled` / `unsupported`); classic never silently degrades.
Rows are exposed live in the app's Export & Test panel (`GET /api/parity`)
and in `manifest.json` → `features`, `components`, `warnings`.

| Capability | open.mp (primary, v1.6.7.3218) | SA-MP classic (0.3.7-R2-2-1) | Classic behavior / warning |
|---|---|---|---|
| Objects `CreateObject` + draw distance (8th arg) | native | fallback | 8th arg ignored; warning in manifest whenever objects exist |
| Per-player weather `SetPlayerWeather` | native (default on) | fallback | global `SetWeather`; warning when weather cycles/rules exist; option can be turned off so both use global weather |
| `SetWeather` / `SetWorldTime` | native | native | same natives |
| Vehicles | `CreateVehicle` native | fallback | `AddStaticVehicleEx`; manifest warning |
| Spawn classes | `AddPlayerClass` native | native | full weapon args on classic |
| Dynamic objects > 800 | Objects component native | plugin | requires Streamer v2.9.6; plugin listed in manifest components + warning |
| SQLite database | Databases component native | plugin | SQLite plugin needed for real persistence; in-memory boot still works; warning |
| MySQL database | legacy compat / R41-4 note | plugin | R41-4 plugin line + README; warning |
| Dialogs / menus | native (Dialogs/Menus components) | native | generated dispatch table |
| Textdraws (640×448) | native (TextDraws component) | native | British colour aliases mapped in compat include |
| Actors / pickups / checkpoints / gangzones / 3D labels | native components | native | declared in compat `a_samp.inc` |
| Component-aware `config.json` | native | fallback | open.mp emits documented `network` (stream_radius/rate, `allow_037_clients`), `game` (time/weather/use_zone_names), `pawn`, `logging`, `max_players`, `language`; classic maps to `server.cfg` |
| `network.allow_037_clients` | native | native | 0.3.7 clients accepted by open.mp; classic servers are 0.3.7 |

### Stage 70 verification

- `crates/core/tests/stage70_openmp_parity.rs`: validation + Command Bus
  `SetServerOptions` inverse/undo, open.mp modern natives + component config,
  classic fallback warnings + no open.mp-only natives, parity matrix rows,
  weather-off mode.
- Local real boot evidence (`screenshots/stage-70/boot-*.json`): golden slice
  and full RP fixtures compile clean and boot with `[SanForge] gamemode
  initialized` on open.mp v1.6.7.3218 (primary) and SA-MP classic
  0.3.7-R2-2-1 (`ok: true`, 0 compile warnings).

## Automated classic SA-MP compatibility matrix (stage 71, 2026-12-26)

The matrix is generated from codegen metadata, never hand-claimed:

- `codegen::compat_matrix(ir)` builds `sanforge-compat-matrix/v1` with every
  base capability, open.mp-specific row and every deep RP system (present or
  not), plus normalized target statuses (`works` / `fallback` / `warned` /
  `plugin` / `disabled`), raw codegen tag, Persian labels/notes, `present`
  flag for the current project and the exact warning strings emitted by the
  real classic export (`classic_export_warnings`). Summary counts are derived
  from rows. Deterministic for the same IR.
- Row data comes from the same `feature_table` + `systems_features` metadata
  used by export and from the real classic package `manifest.warnings`;
  tests assert these cross-links and the Streamer >800 threshold, weather
  toggle, SQLite/MySQL warnings and open.mp-only fallbacks.
- Served live at `GET /api/compat-matrix`; shown in-tool by
  `CompatMatrix.svelte` in Export & Test (FA + EN) with summary chips,
  All / Present / Fallback-warned filters, per-row open.mp + classic badges,
  classic warning text, and a JSON download button generated from the same
  payload.
- End-to-end evidence: `screenshots/stage-71/` (`compat-matrix.json` download,
  `report.json` 14 checks true) and `boot-fullrp-{openmp,classic}.json`
  (`ok: true`, 0 compile warnings, `[SanForge] gamemode initialized`).

## Codegen quality + determinism (stage 72, 2026-12-26)

- Determinism: `crates/core/tests/stage72_codegen_quality.rs` runs a proptest
  with **256 cases** (random object/vehicle/spawn placements + random RP
  template) for both targets, asserting byte-identical files, identical
  manifest, terminated newlines, section banners and unchanged canonical IR;
  the IR is never mutated by codegen.
- Readable output: generated Pawn keeps the section banner structure
  (`SanForge generated gamemode`, `Systems & helpers`, `Callbacks`, plus
  preserved user-region section when fragments exist), per-entity comments
  with names/positions, and Persian strings inside quoted literals or
  comments only. `codegen::quality_report` returns metrics (lines, comment
  lines/percent, sections, Persian string lines, user-region markers,
  deterministic fnv1a64 hash) and checks (validation, determinism, IR
  unchanged, include, sections, comments, Persian quoting, user regions,
  newline termination, no TODO/FIXME). Manifest carries a compact
  `codegen_quality` block (golden manifests re-blessed after review; Pawn
  golden files unchanged).
- End-to-end: `GET /api/codegen/quality?target=openmp|classic`; shown in-tool
  by `CodegenQuality.svelte` in Export & Test (FA + EN, target switcher,
  metrics, hash, pass/fail checks, section chips, classic warnings).
- Warning-free compile + boot: local evidence `screenshots/stage-72/boot-*.json`
  for golden slice + full RP on open.mp v1.6.7.3218 and SA-MP classic
  0.3.7-R2-2-1 — `compile_warnings: []`, `ok: true`, log has
  `[SanForge] gamemode initialized`. CI boot job runs the same fixtures.
