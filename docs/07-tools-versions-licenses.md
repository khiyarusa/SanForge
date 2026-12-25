# 07 — Tools, pinned versions, links, licenses

Rule: on the day a stage first uses a tool, the builder re-checks the latest
release from the official source, pins the exact version here and in the export
manifest, and records the license. Versions below are the researched baseline.

## Server / Pawn toolchain

| Tool | Baseline | Use | Source | License note |
|---|---|---|---|---|
| open.mp server | v1.6.7.3218 (re-check + pin) | **primary target server**, boot tests | open.mp / GitHub openmultiplayer | check repo license at pin time |
| SA-MP classic server | 0.3.7 line (pin exact) | compatibility target, boot tests | sa-mp.com archive | proprietary freeware; user downloads, we don't redistribute binaries without checking terms |
| pawncc (Pawn compiler) | 3.10.11 | compile .pwn → .amx | GitHub pawn-lang/compiler | Apache-2.0 (verify at pin) |
| sampctl | 1.17.0 | package/dependency management | GitHub Southclaws/sampctl | MIT (verify) |
| omp-stdlib | pin with server | open.mp standard library includes | GitHub openmultiplayer | check at pin |
| Streamer plugin | v2.9.6 | dynamic objects for large maps | GitHub samp-incognito/samp-streamer-plugin | check at pin |
| sscanf | v2.13.8 | command parameter parsing | GitHub Y-Less/sscanf | check at pin |
| YSI | pin release | optional library features | GitHub pawn-lang/YSI-Includes | MPL-2.0 (verify) |
| MySQL plugin | R41-4 | optional MySQL database (classic) | GitHub pBlueG/SA-MP-MySQL | check at pin |
| crashdetect | pin release | crash diagnostics in test profile | GitHub Y-Less/samp-plugin-crashdetect | check at pin |

Server facts: Linux server 32-bit, port 7777/UDP default, `server_log.txt`,
Runtime Error 19 = missing plugin/function.

## App stack

| Tool | Baseline | Use | License |
|---|---|---|---|
| Tauri | 2.x (pin) | desktop shell | MIT/Apache-2.0 |
| Rust | stable (pin toolchain) | heavy core | MIT/Apache-2.0 |
| Svelte | 5.x (pin) | UI | MIT |
| TypeScript | pin | UI language | Apache-2.0 |
| Three.js | pin | WebGL2 3D | MIT |
| CodeMirror | 6.x, lazy-loaded | code editor | MIT |
| SQLite | bundled via Rust crate (pin) | local store | public domain |

## Map/catalog references (data, not assets)

| Source | Use | Rule |
|---|---|---|
| samp.directory | object/vehicle/skin catalog data | factual IDs/names; record provenance; no Rockstar files |
| Prineside catalog | object catalog cross-check | same |
| rwfury | RenderWare format reference (user-install reader) | reference only unless license allows code reuse with attribution |
| rw-parser | RenderWare format reference | same |
| open.mp docs/wiki | limits, natives, interiors | facts; cite in code comments where used |
| Sample gamemodes | placement/coordinate facts | only license-compatible sources; provenance per dataset |

Formats the user-install reader must understand: IPL, IDE, DFF, TXD, COL, IMG.
IPL rotation is quaternion; Pawn wants Euler degrees — conversion is ours,
property-tested.

## Limits reference (validation + codegen)

- World: -3000 … +3000 (X/Y).
- Objects simultaneous: 1,000 (Streamer beyond that). Vehicles: 2,000.
  Classes: 320. Global textdraws: 2,048. Per-player textdraws: 256.
  Dialog text: 4,096 chars. Textdraw canvas: 640×448.
- Catalogs: ~15,702 objects, 212 vehicles, skins 0–311.

## License discipline

- Every dependency and dataset: name, version, source URL, license, date
  pinned — recorded in this file in the same commit that introduces it.
- No Rockstar assets ever. No SA-MP/open.mp server binaries committed to this
  repo; boot-test harness downloads pinned releases in CI/local setup.
- Generated gamemode code belongs to the user; SanForge templates are licensed
  so users can ship servers built with them.
