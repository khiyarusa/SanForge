# Stage 30 — AI agent: vision + code changes

> Blocked until Amin approves the stage 00–09 slice screenshots (visual gate).

## Skills to load first

- `.opencode/skills/ai-tool-safety/SKILL.md`

Also re-read: `MASTER-PROMPT.md`, `AGENTS.md`, and the docs named below.

## Focus

Scene screenshots to model where supported, code read/propose, validate/export tools.

## Locked context

- **open.mp is the primary target** (newer, stronger; design/test for it first);
  **SA-MP classic is the compatibility target** (fallback or clear warning,
  never silent breakage). Output runs on SAMP, both servers, open.mp first.
- One IR + Command Bus: mutate only through typed commands; undo/redo/history
  from commands; AI (when it arrives) uses the same bus.
- Canvas ≥90%, narrow top/right bars, lively animated modern menus, human
  Persian copy, no vertical letter-under-letter text, creator corner for Amin,
  weak-PC budgets (`docs/09-performance-weak-pc.md`), real graphics not mockups.
- No Rockstar assets. No secrets in repo. No subagents.

## Deliverables

- Vision loop with text fallback
- Agent runs compile + real test-server boot itself (open.mp primary, SA-MP classic compatibility), reads the server log, fixes errors via new undoable transactions and re-boots until clean
- Boot-test result reporting in Persian
- Bounded self-correction retries; cost cap and immediate stop honored mid-loop

## Contracts (requires / ensures)

- requires: previous stage done with evidence in `PROGRESS.md`; skills above
  loaded; pinned tool versions checked in `docs/07-tools-versions-licenses.md`
  (re-check latest release today if this stage first uses a tool, then pin).
- ensures: deliverables above work end-to-end in the real app/export, not only
  in unit tests; IR referential integrity holds; limits from docs/07 respected;
  new commands declare requires/ensures and have inverse/undo.
- invariant: validation runs before codegen; compile alone is never "done"
  where a boot test applies; Persian UI copy stays human.

## Tests

- Unit tests for new logic; property tests where docs/08 requires them
  (command inverse, serialization, codegen determinism, boundaries).
- Golden gamemode still codegens; boot test both targets when export is touched.
- Visual stages: real screenshots committed to `screenshots/` and checked
  against the docs/08 visual checklist (canvas share, Persian shaping,
  no vertical-letter bug, alive look).

## Done criteria

Pushed commit + green CI + `PROGRESS.md` entry with evidence (commit hash, CI
result, test/boot/screenshot evidence). Then move to the next stage — except
after stage 09, where the hard stop applies.
