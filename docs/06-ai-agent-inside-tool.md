# 06 — The AI agent inside SanForge

## What it is

An agent that lives in the tool and controls the environment visually and
through code/tools — like a Windows controller, but scoped to SanForge. It talks
with the user in Persian (or English), sees the scene and project state, builds
gamemodes, changes code, and — only with user approval — improves the tool
itself through sandboxed templates/extensions.

## Hard safety model (locked)

- **User's own API.** The user brings their API key; it is stored in the **OS
  keyring**, never in project files, never in exports, never logged.
- **Command Bus only.** The agent mutates the project exclusively by issuing
  the same typed commands a human issues. No direct IR writes, no shell, no
  arbitrary file access.
- **Every change is a transaction:** preview (what will change, shown on the
  map and as a list) → user approval → apply → one-step Undo. The user can
  approve a batch, edit it, or reject it. Nothing applies silently.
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
- `export.test` — run compile + boot test, read the result log summary.
- `template.propose` — propose a new template/extension for sandbox approval.
- `catalog.search` — objects/vehicles/skins/places with Persian aliases.

Every tool call is logged in the project history (who: human/AI, what, when),
and AI transactions are visually marked in undo history.

## Conversation design

- The agent explains before it acts: «یه گاراژ نزدیک گرو استریت می‌ذارم، سه تا
  ماشین شغل مکانیک هم کنارش. بذارم؟» — then preview, then approval.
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
