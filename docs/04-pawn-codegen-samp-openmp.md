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
