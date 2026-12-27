# 07 — Tools, pinned versions, links, licenses

Rule: on the day a stage first uses a tool, the builder re-checks the latest
release from the official source, pins the exact version here and in the export
manifest, and records the license. Versions below were re-checked on
**2026-12-25** via the GitHub releases API (open.mp, pawn-lang, sampctl, …).

## Server / Pawn toolchain

| Tool | Pinned | Use | Source | License (checked 2026-12-25) |
|---|---|---|---|---|
| open.mp server | **v1.6.7.3218** (latest release 2026-10-14) | **primary target server**, boot tests | https://github.com/openmultiplayer/open.mp | MPL-2.0 |
| SA-MP classic server | **0.3.7-R2-2-1** (`samp037svr_R2-2-1.tar.gz`, sha256 `83b274c214aa42331fa147ded69278658816e8f4fdce6f285e3bcd0198e1e596`; local toolchain copy only, never committed) | compatibility target, boot tests | archive mirror https://raw.githubusercontent.com/zaleegans/SAMP037SVR.TAR.GZ/main/samp037svr_R2-2-1.tar.gz (original: sa-mp.com archive; fetched 2026-12-25) | proprietary freeware; not committed to this repo |
| pawncc (Pawn compiler) | **3.10.10** (latest release; docs baseline said 3.10.11 — no such release exists, pin corrected) | compile .pwn → .amx | https://github.com/pawn-lang/compiler | zlib/libpng-style (repo LICENSE "Other"; no code copied) |
| sampctl | **1.17.0** | package/dependency management | https://github.com/Southclaws/sampctl | GPL-3.0 (docs baseline said MIT — corrected; CLI used as a tool only, not linked) |
| omp-stdlib / open.mp includes | shipped inside pinned open.mp server tarball `qawno/include` | open.mp standard library includes | https://github.com/openmultiplayer/open.mp | MPL-2.0 |
| Streamer plugin | **v2.9.6** | dynamic objects for large maps | https://github.com/samp-incognito/samp-streamer-plugin | Apache-2.0 |
| sscanf | **v2.13.8** | command parameter parsing | https://github.com/Y-Less/sscanf | Other (permissive; verify LICENSE before bundling in stage 07) |
| YSI | **v5.10.0006** | optional library features | https://github.com/pawn-lang/YSI-Includes | MPL-2.0 (no license file at repo root; verify before bundling) |
| MySQL plugin | **R41-4** | optional MySQL database (classic) | https://github.com/pBlueG/SA-MP-MySQL | BSD-3-Clause |
| crashdetect | **v4.22** | crash diagnostics in test profile | https://github.com/Y-Less/samp-plugin-crashdetect | BSD-2-Clause |
| SA-MP classic includes (compat v1) | original SanForge `includes/a_samp.inc` emitted by classic codegen (declares the standard SA-MP 0.3.7 natives used in the slice) | classic `a_samp.inc` for v1 slice | SanForge original, expanded in later stages | MIT (project) |

Server facts: Linux server 32-bit, port 7777/UDP default, `server_log.txt`,
Runtime Error 19 = missing plugin/function.

## App stack (pinned 2026-12-25 in package.json / Cargo.toml)

| Tool | Pinned | Use | License |
|---|---|---|---|
| Tauri | 2.2.5 (crate range `^2.2.5`; CLI `@tauri-apps/cli` **2.13.1** pinned 2026-12-26, MIT) | desktop shell + Windows NSIS / macOS DMG bundling | MIT/Apache-2.0 |
| Rust | 1.101.0 (stable toolchain, 2026-12-22) | heavy core | MIT/Apache-2.0 |
| Svelte | 5.63.0 | UI | MIT |
| Vite | 8.4.6 | frontend build | MIT |
| TypeScript | 5.9.3 | UI language | Apache-2.0 |
| Three.js | 0.188.0 | WebGL2 3D | MIT |
| CodeMirror | 6.x, lazy-loaded (added in stage 26) | code editor | MIT |
| SQLite | `rusqlite` 0.32.1 (bundled SQLite) | local store | public domain / MIT |
| serde / serde_json | 1.0.217 / 1.0.134 | serialization | MIT/Apache-2.0 |
| uuid | 1.11.0 | stable node IDs | MIT/Apache-2.0 |
| tiny_http (dev server only) | 0.12.0 | headless HTTP bridge for screenshots/tests | MIT/Apache-2.0 |
| proptest (dev) | 1.5.0 | property tests | MIT/Apache-2.0 |
| vitest (dev) | 5.1.2 | frontend tests | MIT |
| playwright-core (dev, screenshots only) | 1.66.1 | headless Chromium screenshots | Apache-2.0 |
| Vazirmatn font | v33.003 (specimen `public/fonts/Vazirmatn-*.woff2`) | Persian UI typography | SIL OFL-1.1 (https://github.com/rastikerdar/vazirmatn) |

## Map/catalog references (data, not assets)

| Source | Use | Rule |
|---|---|---|
| samp.directory | object/vehicle/skin catalog data | factual IDs/names; record provenance; no Rockstar files |
| Prineside catalog | object catalog cross-check | same |
| rwfury | RenderWare format reference (user-install reader) | reference only unless license allows code reuse with attribution |
| rw-parser | RenderWare format reference | same |
| open.mp docs/wiki | limits, natives, interiors | facts; cite in code comments where used |
| Toliak/San-Andreas-vector-map | land/coast outline, road casing/core, offroad polygons in world coords | Apache-2.0; pinned commit/date in `data/provenance.json`; parsed SVG only, no images |
| openmultiplayer/web data (`vehicles.ts`, `skins.ts`, `interiors.ts`, `samp_objects.md`) | vehicle/skin/interior catalogs + SA-MP custom object names | MPL-2.0; facts IDs/names; provenance recorded |
| Prineside object catalog (dev.prineside.com) | GTA SA / SA-MP object IDs, names, bounding sizes | public factual catalog; scraped 2026-12-25; no images/models stored |
| MapAndreas heightmap (`SAmin.hmap`, philip1337/samp-plugin-mapandreas) | terrain heightfield for ground snap + relief | public community height dataset; factual heights; resampled to 512×512 cm grid |
| ReinanHS/samp-rpg-gamemode `include/gl_spawns.inc` | city spawn/landmark coordinates | MIT; spawn credits krisk, Popz, Woet |
| OpenGameMaps/gtasagit `sanandreas.osm` (OpenSanAndreasMap) | real mapped building footprints (263), trees (14), landuse/beach/forest polygons (156), POI nodes (37) in `data/map/placements.json` | CC-BY-SA-3.0; attribution shown in creator corner; derived data file same license; no game files |
| Sample gamemodes | placement/coordinate facts | only license-compatible sources; provenance per dataset (see `data/provenance.json`) |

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

## Stage additions (34, 48, 51, 54)

- **MySQL export (stage 34):** `mysql_schema.sql` is generated from the same
  IR schema as SQLite (utf8mb4/InnoDB); classic guidance uses the BlueG R41-4
  plugin line (`plugins mysql`), open.mp guidance uses a compatible MySQL
  component/plugin entry in `config.json`. Generated account SQL uses `?`
  placeholders only. The pinned test servers boot without the plugin using the
  in-memory auth fallback; no plugin binary is bundled.
- **Audio (stage 48):** SanForge only accepts user-provided URLs/files for
  audio streams; no Rockstar audio is bundled, generated, or downloaded.
- **Extension sandbox (stage 31/54):** extensions are declarative typed
  command blueprints validated against a capability whitelist
  (`command.propose`, `template.apply`, `scene.inspect`, `catalog.search`).
  No filesystem, network, shell, or keyring capabilities exist.
- **NPM (stage 26):** `codemirror`, `@codemirror/view`, `@codemirror/state`,
  `@codemirror/lang-cpp` (MIT) added for lazy-loaded direct code editing;
  loaded as a separate chunk after user opens the Code tab.
- **Tauri icons (stage 60):** generated original brand icons in `src-tauri/icons/` (project-owned, not Rockstar art); NSIS/DMG bundler downloads only Tauri's own tooling, no game assets.
- **Signing (stage 51/60):** release builds are unsigned and labelled honestly;
  code signing certificates are an owner item. The Linux portable artifact is
  a tar.gz under the 60 MB installer budget; Tauri desktop bundling config is
  present (`src-tauri/`).
- **User datasets:** map/catalog provenance remains in `data/provenance.json`
  (OpenSanAndreasMap CC-BY-SA-3.0, Toliak Apache-2.0, MapAndreas, Prineside,
  open.mp docs MPL-2.0). No GTA install data is committed or exported.

## v2 format/reader notes (stages 63–64)

- **No new dependencies** in stage 63/64; only the existing Three.js scene and
  the project's own Rust parsers changed.
- **DFF reader (stage 64):** understands multi-material geometry (triangle
  material index → per-material triangle groups; out-of-range material index is
  rejected), prelit vertex colours (`flag 0x08`, BGRA8 stored after normals,
  before UVs — documented fixture subset), and validates material indices.
- **TXD reader (stage 64):** decodes all mip levels already; the HTTP endpoint
  now serves a requested `?level=N` (32×32 mip in fixture proof) and exposes
  `X-Texture-Levels` + Rust-classified `X-Texture-Alpha-Mode`
  (`opaque`/`cutout`/`blend`). Frontend uses GPU mipmaps + alpha mode handling.
- **COL preview (stage 64):** read-only `GET /api/gta/col` parses COL1–COL4
  bounds from the user's folder for wireframe preview; no collision mesh is
  copied, stored or shipped.
- **Fixtures:** all stage 63/64 meshes, textures (BGRA8 procedural patterns,
  cutout/blend alpha, mips) and COL files are generated by
  `scripts/fixture-gta.mjs` under TMPDIR and are clearly labelled synthetic —
  no Rockstar bytes are committed.

## v2 stage 76 dependency audit

- No new runtime/dev dependencies added in stages 68–76.
- `scripts/deps-audit.mjs` runs in CI and checks Cargo.lock/package-lock.json
  registry-only sources, checksums, lockfile v3 and direct dependency license
  records (cargo 93 packages / 6 direct; npm 127 packages / 15 direct). Offline
  lockfile audit only — no online CVE advisory database in CI; signing remains
  an owner item (`signed:false`).
