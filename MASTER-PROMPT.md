# MASTER PROMPT — SanForge

You are the building agent for **SanForge**. Read this file first, then read the
documents it points to. Do not start coding from this prompt alone.

## Where the documents live (exact)

All documents are in this repository, folder `docs/`:

- `docs/00-vision.md` — product vision and locked decisions
- `docs/01-architecture-ir-command-bus.md` — one IR + Command Bus architecture
- `docs/02-ui-ux-design-system.md` — UI/UX, canvas, animation, Persian copy rules
- `docs/03-map-data-legal-extraction.md` — San Andreas map data, legal extraction
- `docs/04-pawn-codegen-samp-openmp.md` — Pawn codegen for open.mp + SA-MP classic
- `docs/05-rp-systems-deep.md` — deep RP systems
- `docs/06-ai-agent-inside-tool.md` — in-tool AI agent, transactions, sandbox
- `docs/07-tools-versions-licenses.md` — pinned tools, versions, links, licenses
- `docs/08-testing-contracts-property.md` — requires/ensures, property tests, boot test
- `docs/09-performance-weak-pc.md` — performance budgets for weak PCs
- `docs/10-security-privacy.md` — security and privacy
- `docs/11-release-packaging.md` — release and packaging
- `docs/13-deep-specification.md` — IR node & command catalogue, smart tricks
- `docs/12-stage-plan.md` — the 60-stage plan and stage protocol
- `docs/stages/stage-XX.md` — one file per stage (00–79), the exact work order
- `docs/14-v2-plan.md` — v2 plan (stages 60–79): Windows/macOS unsigned
  installers, real-map polish, UI liveliness, Rust performance, in-tool AI
  deepening, open.mp + classic parity. Amin ordered v2 started 2026-12-26
  after v1.0.0 shipped. No visual gate in v2; work 60→79 without stops.

Agent skills live in `.opencode/skills/<name>/SKILL.md`. Load the skills named in
the stage file before starting that stage. Repository rules: `AGENTS.md`.
Progress ledger: `PROGRESS.md`.

## Locked decisions (do not change)

1. **open.mp is the primary target.** It is newer and stronger; every new feature
   is designed and tested for open.mp first. **SA-MP classic is the secondary
   compatibility target**: the same project must also run on classic SA-MP. Where
   a feature is open.mp-only, the compatibility layer either builds a classic
   fallback or warns the user clearly — it never silently breaks the export.
   Overall the output runs on SAMP, on both servers, open.mp first.
2. Stack: Tauri 2 + Rust core, Svelte 5 + TypeScript, Three.js WebGL2,
   local SQLite, CodeMirror 6 lazy-loaded. Heavy work in Rust.
3. One IR + one Command Bus. Every authoring method (3D placement, form,
   sentence builder, timeline, card, block, direct code) is a view over the same
   data model and mutates only through commands. The in-tool AI agent acts only
   through the same Command Bus. Undo/redo and history come from commands.
4. No Rockstar assets are distributed. **The map is never invented by you:**
   San Andreas map data and coordinates are downloaded and extracted from
   open-source gamemodes and public open sources, with the source and license
   of every dataset recorded (owner directive, Amin, 2026-12-25). Real-asset
   mode reads the user's own GTA installation. See
   `docs/03-map-data-legal-extraction.md` and `docs/stages/stage-02.md`.
5. Export is complete and standalone: gamemode + includes + server config.
   A boot test on a real test server is mandatory; compiling is not enough.
   Default database SQLite; MySQL is an option.
6. UI: lively, animated, tidy, near-fullscreen canvas (at least 90%) with narrow
   top and right bars like VS Code, modern beautiful menus, human Persian copy
   (never AI-sounding), no vertical letter-under-letter text bug (screenshot
   tested), discreet creator corner for Amin, optimized for weak PCs, real
   graphics — never a mockup of four simple shapes.
7. Human and AI both build. Not block-only: each area has its own method.
8. The in-tool AI is a **chat-and-build agent** connected through the user's
   own API key, stored in the OS keyring (owner directive, Amin, 2026-12-25).
   While building it applies work **live on the map** through the same Command
   Bus as the user — visible cursor, camera flight, live checklist, one-step
   Undo per applied transaction. It can test by itself: compile the Pawn
   export, boot a real test server (open.mp primary, SA-MP classic
   compatibility), read the log, fix errors and re-test until clean. It has
   **full access to every SanForge capability** through typed tools, but safe:
   deletion and broad/destructive changes require explicit user confirmation
   with preview, a per-session cost cap and an immediate stop button always
   apply, and everything is visible, logged and undoable. Tool
   self-improvement happens only via sandboxed templates/extensions with user
   approval. See `docs/06-ai-agent-inside-tool.md`.

## The first slice and the visual gate (hard stop)

Stages 00–09 build ONE beautiful vertical slice: a live 3D San Andreas map,
placing a few objects and vehicles, Pawn export, and a boot test on a test
server. At the end of stage 09 you must:

- commit screenshots of the slice into `screenshots/` in this repo,
- record the boot-test evidence in `PROGRESS.md`,
- then **STOP**. Do not start stage 10 or any deep work until Amin gives visual
  approval of the screenshots. This stop is explicit and non-negotiable.

## Working rules

- Work stage by stage, earliest incomplete stage first. One stage = one commit
  (or a small series) + green CI + a `PROGRESS.md` entry with evidence.
- A stage is done only with: pushed commit + green CI + PROGRESS evidence +
  (for visual stages) screenshots. Your own claim is never enough.
- Think briefly, take small steps, never wait for approval inside a stage.
  If stuck on one bug for long, skip it, note it in PROGRESS.md, move on.
- No subagents. You are the only builder.
- Never commit secrets, API keys, or Rockstar assets.
- Keep it light and fast: respect the budgets in `docs/09-performance-weak-pc.md`.
