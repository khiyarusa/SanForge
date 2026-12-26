# Stage 62 — Multi-platform release pipeline v2

> SanForge v2 (stages 60–79). Plan: `docs/14-v2-plan.md`. No visual gate,
> no stage-boundary stop: finish, evidence, move to the next stage.

## Skills to load first

- `.opencode/skills/tauri-rust-core/SKILL.md`

Also re-read: `MASTER-PROMPT.md`, `AGENTS.md`, `docs/14-v2-plan.md`, and
the docs named in the plan for this area.

## Focus

One tag-driven GitHub Actions release workflow producing Linux tar.gz + Windows NSIS/zip + macOS DMG, SHA256SUMS for every asset, one release-manifest.json (versions, signed:false, toolchain pins), draft-then-publish gate.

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

## Deliverables

- Multi-platform release pipeline v2 working end-to-end in the real app/export (not only unit tests).
- Re-running the workflow on the same tag is idempotent; checksums verify; no asset contains Rockstar data or secrets (secret-scan in release job).
- Screenshots in `screenshots/stage-62/` for any visual change (fa + en),
  labelled fixture evidence where no real GTA data exists.
- `PROGRESS.md` entry with commit, CI run, test/boot/screenshot evidence.

## Contracts (requires / ensures)

- requires: previous stage done with evidence in `PROGRESS.md`; skills above
  loaded; pinned versions in `docs/07-tools-versions-licenses.md` checked
  (re-check latest today if this stage first uses a tool, then pin it).
- ensures: deliverables above; IR referential integrity; new commands
  declare requires/ensures and have inverse/undo; validation before codegen.
- invariant: compile alone is never "done" where a boot test applies;
  Persian UI copy stays human; budgets in docs/09 respected.

## Tests

- Unit tests for new logic; property tests where docs/08 requires them.
- Golden + full RP gamemode still codegen; boot test open.mp + classic
  when export/codegen is touched.
- Visual: real screenshots checked against docs/08 visual checklist.

## Done criteria

Pushed commit + green CI + `PROGRESS.md` evidence (commit hash, CI result,
test/boot/screenshot evidence). Then the next stage immediately.
