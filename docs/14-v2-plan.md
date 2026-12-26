# 14 — SanForge v2 plan (stages 60–79)

Owner Amin ordered the v2 roadmap started on 2026-12-26, right after
v1.0.0 shipped (stages 00–59, tag `v1.0.0`, CI green, GitHub Release with
only `sanforge-1.0.0-linux-x64.tar.gz` + sha256 + manifest, unsigned).

## Why v2 exists — v1 limits being closed

1. **Linux-only release.** No Windows/macOS installers. SAMP users are
   mostly on Windows → stages 60–62, 78–79.
2. **Unsigned.** Stays unsigned in v2, labelled honestly; signing only if
   Amin later provides certificates (owner item, never bought/started).
3. **Real map needs the user's own GTA folder** (read-only; TXD textures
   done in map-fix3). v2 polishes streaming/fidelity/navigation
   (63–65) with labelled synthetic fixtures only — no GTA on CI, no
   pirated GTA, no Rockstar assets, ever.
4. **Liveliness/performance headroom** (66–67): more animated, spacious UI;
   heavier Rust core, tighter weak-PC budgets.
5. **In-tool AI deepening** (68–69): plans, diff preview, cost/audit —
   same Command Bus, visible, confirmations, cap + instant stop.
6. **open.mp + classic parity proof** (70–72), systems balance (73),
   safe sharing/plugins (74–75), security/fuzz (76), a11y/i18n (77).

## Locked rules (verbatim, owner Amin — override every older doc)

- **open.mp is the primary target** (newer, stronger; design/test for it
  first); **SA-MP classic is the compatibility target** (fallback or clear
  warning, never silent breakage). Output runs on SAMP, both servers,
  open.mp first.
- **Never invent the map:** never invent map/buildings/trees/coords. Map data
  and coordinates come only from open-source gamemodes / public open sources
  with source + license recorded, or from the user's own GTA folder.
- **No pirated GTA. No Rockstar assets distributed** (models, textures,
  audio, IPL/IDE dumps) in repo, release, export, screenshots or fixtures.
  Synthetic fixtures must be clearly labelled as fixtures.
- **The user's GTA folder is read-only.** Real-map mode reads `gta.dat`,
  IDE/IPL and `gta3.img` locally, caches only outside repo/output, never
  writes into the GTA folder, never uploads anything.
- **In-tool AI agent** works on the user's own API through the **same
  Command Bus** as the human: visible cursor, camera flight, live checklist,
  Undo per transaction; it compiles and boots real open.mp (primary) and
  classic SA-MP test servers, reads logs, fixes and re-tests until clean.
- **Delete / broad / destructive changes need explicit user confirmation**
  with preview. Per-session **cost cap** and **instant stop** always apply.
  Everything the agent does is visible, logged and undoable.
- **Signing:** installers are **unsigned and labelled honestly** until Amin
  personally provides signing certificates. Never buy, start or fake
  signing; never claim a build is signed when it is not.
- One IR + Command Bus; mutate only through typed commands with
  requires/ensures contracts and inverse/undo.
- Canvas ≥90% of window, narrow top/right bars, lively animated modern
  menus, human Persian copy (never AI-sounding), no vertical
  letter-under-letter text (screenshot-tested), creator corner for Amin,
  weak-PC friendly, real graphics — never mockups.
- Fast/light languages: heavy work in the Rust core; Svelte/TypeScript is
  UI only. Respect `docs/09-performance-weak-pc.md` budgets.
- No subagents. No secrets/API keys in repo (user keys in OS keyring only).
- **Stage done = pushed commit + green CI + `PROGRESS.md` evidence**
  (+ screenshots for visual stages, + real server boot evidence where export
  is touched). The agent's own claim is never enough. Red CI: read the log,
  fix first, same run, before anything else.

## Stage list

| Stage | Title |
|---|---|
| 60 | Windows unsigned installer in CI |
| 61 | macOS unsigned app + DMG in CI |
| 62 | Multi-platform release pipeline v2 |
| 63 | Real-map streaming polish |
| 64 | DFF/TXD fidelity pass |
| 65 | Map editor navigation UX |
| 66 | UI liveliness pass 2 |
| 67 | Performance: Rust core profiling |
| 68 | In-tool AI: multi-step plans + diff preview |
| 69 | In-tool AI: cost, audit, provider tuning |
| 70 | open.mp parity deepening |
| 71 | Classic SA-MP compatibility matrix |
| 72 | Pawn codegen quality + determinism |
| 73 | Systems balance tools |
| 74 | Project packs: share/import templates safely |
| 75 | Plugin manager UI (sandboxed) |
| 76 | Security + fuzz corpus hardening |
| 77 | Accessibility + fa/en completeness |
| 78 | v2 beta packaging + user-testing fixes |
| 79 | v2.0.0 release |

Stage files: `docs/stages/stage-60.md` … `docs/stages/stage-79.md`.
Work earliest incomplete stage first, no stage-boundary stops, no visual
gate in v2 (Amin already approved the product; screenshots are evidence,
not a stop). Heavy builds run on GitHub Actions. Final gate: stage 79,
tag `v2.0.0` on a green-CI commit, public Release with Linux + Windows +
macOS assets, checksums, manifest, PROGRESS evidence pack.

## Testing gates (every stage)

- Rattle-style requires/ensures contracts on new commands/APIs; property
  tests (command inverse, serialization, codegen determinism, parser
  boundaries) per `docs/08-testing-contracts-property.md`.
- Screenshots per visual stage in `screenshots/stage-XX/`, fa + en where UI
  text changes, checked for canvas ≥90%, Persian shaping, no
  vertical-letter bug, alive look.
- Real server boot tests (open.mp primary + classic SA-MP) whenever export
  or codegen is touched; compile alone is never done.
- Secret + banned-asset scan green; bundle/perf budgets green.
