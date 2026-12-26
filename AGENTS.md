# AGENTS.md — SanForge repository rules

You are the building agent. Moz supervises and writes documentation; you write
the product code. Read `MASTER-PROMPT.md` first — it says exactly where every
document lives (`docs/`, stage files in `docs/stages/`, skills in
`.opencode/skills/`).

## Locked decisions

- **open.mp primary, SA-MP classic compatibility.** New features target open.mp
  first (newer, stronger); the same project must also run on classic SA-MP via
  the compatibility layer or a clear user warning. Never break the classic
  export silently. Output runs on SAMP, both servers, open.mp first.
- Tauri 2 + Rust core, Svelte 5 + TypeScript, Three.js WebGL2, local SQLite,
  CodeMirror 6 lazy-loaded.
- One IR + Command Bus; every authoring method and the in-tool AI mutate only
  through commands. Undo/redo/history from commands.
- **In-tool AI = chat-and-build agent on the user's own API** (owner directive,
  Amin, 2026-12-25): applies work live on the map via the same Command Bus
  (visible cursor, camera flight, live checklist, Undo per transaction),
  compiles and boots a real test server itself (open.mp primary, SA-MP classic
  compatibility), reads the log, fixes and re-tests until clean. Full access
  to every SanForge capability through typed tools, but safe: deletion and
  broad/destructive changes need explicit user confirmation with preview,
  per-session cost cap + immediate stop button, everything visible/logged/
  undoable. Details: `docs/06-ai-agent-inside-tool.md`.
- No Rockstar assets in this repo, ever. **Never invent the map:** map data and
  coordinates are downloaded and extracted from open-source gamemodes and
  public open sources, source + license recorded per dataset (owner directive,
  Amin, 2026-12-25); real mode reads the user's own GTA install.
- Export = gamemode + includes + server config, standalone. Boot test on a real
  test server mandatory; compile alone is not done. SQLite default, MySQL option.
- UI: canvas ≥90% of the window, narrow top/right bars, lively animated modern
  menus, human Persian copy, no vertical letter-under-letter text (screenshot
  test), creator corner for Amin, weak-PC friendly, real graphics not mockups.

## Stage protocol

1. Earliest incomplete stage first (`docs/12-stage-plan.md`, `PROGRESS.md`).
2. Load the skills named in the stage file from `.opencode/skills/`.
3. Small steps, brief thinking, never wait for approval inside a stage.
4. Stage done = pushed commit + green CI + `PROGRESS.md` evidence
   (+ screenshots for visual stages). Never claim done without evidence.
5. Red CI: read the failure log and fix first, same run, before anything else.
6. Stuck >20 minutes on one bug: skip it, note it in `PROGRESS.md`, continue.

## Hard stop after the first slice

Stages 00–09 are the vertical slice (live 3D San Andreas map, place objects and
vehicles, Pawn export, boot test). After stage 09: commit screenshots to
`screenshots/`, record boot evidence, and STOP. No stage 10+ deep work until
Amin visually approves the screenshots.

## Never

- No subagents.
- No secrets/API keys in the repo. User AI keys live in the OS keyring only.
- No Rockstar models/textures/audio distributed.
- No AI-sounding Persian UI copy; write like a human.
- No heavy dependency without checking the performance budget doc.

## v2 (stages 60–79, ordered by Amin 2026-12-26)

v1.0.0 shipped (Linux-only unsigned tarball). v2 plan: `docs/14-v2-plan.md`,
stage files `docs/stages/stage-60.md` … `stage-79.md`. Windows + macOS
**unsigned** installers via GitHub Actions (signing only if Amin later
provides certs — never buy/start/fake signing), real-map polish (user GTA
folder read-only, labelled fixtures only), UI liveliness, Rust performance,
in-tool AI deepening, open.mp + classic parity. No visual gate, no
stage-boundary stops. All locked rules above still apply verbatim.
