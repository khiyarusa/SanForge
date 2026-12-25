# 06 — The AI agent inside SanForge

## What it is

An agent that lives in the tool and controls the environment visually and
through code/tools — like a Windows controller, but scoped to SanForge. It talks
with the user in Persian (or English), sees the scene and project state, builds
gamemodes, changes code, and — only with user approval — improves the tool
itself through sandboxed templates/extensions.

## Owner directive (Amin, 2026-12-25, locked)

SanForge has a **chat-and-build environment with the in-tool agent**, connected
through the user's own API. While it builds, the agent **applies its work live
on the map in front of the user** — visible cursor, camera flight to the work
area, a live task checklist ticking off steps, and one-step Undo for every
applied step. The agent can **test by itself**: compile the Pawn export, boot
a real test server (open.mp primary, SA-MP classic compatibility), read the
server log, fix the errors it finds, and re-test until clean. The tool is
complete and gives the agent **full access to every SanForge capability**
(scene, systems, code, validation, export, compile, boot test, logs,
templates) — full, but safe: deletion and broad/destructive changes require
explicit user confirmation, there is a per-session cost cap and an immediate
stop button, and everything the agent does is visible, logged and undoable.
Professional, complete, tidy — never a hidden background process mutating the
project unseen.

## Hard safety model (locked)

- **User's own API.** The user brings their API key; it is stored in the **OS
  keyring**, never in project files, never in exports, never logged.
- **Command Bus only.** The agent mutates the project exclusively by issuing
  the same typed commands a human issues. No direct IR writes, no shell, no
  arbitrary file access. Full access means full access to SanForge's own
  capabilities through typed tools — not to the user's disk, key or OS.
- **Live apply with guardrails:** inside a task the user asked for, ordinary
  additive/editing steps apply live on the map as visible transactions
  (cursor, camera, checklist), each one-step Undoable and marked in history.
  **Deletion, mass/broad changes, overwriting user code, and installing
  extensions always stop for explicit user confirmation** with a preview
  (what will change, shown on the map and as a list) the user can approve,
  edit, or reject. Nothing destructive applies silently.
- **Cost cap + immediate stop:** a per-session token/cost ceiling the user
  sets, live usage display, and a stop button that halts the agent mid-task;
  already-applied transactions remain undoable.
- **Tool self-improvement is sandboxed:** new templates/extensions run in a
  sandbox with a declared capability list (which command types, which data),
  require explicit user approval to install/enable, and can be removed with
  one click. Extensions cannot read the API key or the filesystem at large.
- **Context is scoped:** the agent receives project IR summaries, selection,
  validation issues and screenshots of the scene — not the user's whole disk,
  not other projects, not credentials.

## Agent tools (typed, auditable)

- `scene.view` — screenshot + camera + selection summary.
- `project.query` — search systems/placements/dialogs by name/type/area.
- `command.propose` — a transaction of typed commands with a Persian summary.
- `code.read` / `code.propose` — read generated/user code; propose fragment
  changes as transactions.
- `validate.run` — run IR validation, read issues.
- `export.compile` — compile the Pawn export for open.mp and SA-MP classic,
  read compiler output.
- `server.boot` / `server.stop` — start/stop a real local test server
  (open.mp primary, SA-MP classic compatibility) with the exported gamemode.
- `server.log` — read the test-server log; the agent fixes boot/runtime
  errors through new transactions and re-boots until the log is clean
  (bounded retries, every fix visible and undoable).
- `export.test` — the full loop in one call: compile + boot + log check on
  both targets, result summary in plain Persian.
- `template.propose` — propose a new template/extension for sandbox approval.
- `catalog.search` — objects/vehicles/skins/places with Persian aliases.

Every tool call is logged in the project history (who: human/AI, what, when),
and AI transactions are visually marked in undo history.

## Conversation design

- The agent explains its plan as a checklist, then works live: «یه گاراژ نزدیک
  گرو استریت می‌ذارم، سه تا ماشین شغل مکانیک هم کنارش» — camera flies
  there, cursor places each piece on the map, checklist ticks off, Undo always
  available. It stops for confirmation only before deletion or broad change.
- It asks when a choice is genuinely open (city, RP style, economy size) and
  decides the obvious itself.
- It reports validation/boot results in plain Persian, with fix proposals as
  new transactions.
- It never claims success without evidence: export claims require the boot
  test result, visual claims require the screenshot it actually saw.

## Provider abstraction

- OpenAI-compatible API shape as the base; provider presets (base URL + model)
  editable by the user. Streaming responses, tool calling, vision input for
  scene screenshots where the model supports it; graceful text-only fallback
  (structured scene summary instead of image).
- Token/cost awareness: context is summarized IR, not raw dumps; the UI shows
  approximate usage per session when the provider reports it.
- Offline: without a key the tool is fully functional for humans; AI is an
  accelerator, never a requirement. The finished gamemode needs no AI at all.

## Failure behavior

- Invalid command proposals are rejected by command validation with the issue
  list returned to the agent for self-correction (bounded retries).
- Provider errors (auth, rate limit, network) surface in human Persian with
  next steps; project state is never left half-applied (transactions atomic).
- The user can pause/stop the agent mid-task; applied transactions remain
  undoable.
