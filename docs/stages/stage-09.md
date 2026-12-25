# Stage 09 — SLICE GATE: screenshots + stop for Amin

## Skills to load first

- `.opencode/skills/visual-qa-gate/SKILL.md`

Also re-read: `MASTER-PROMPT.md`, `AGENTS.md`, and the docs named below.

## Focus

Polish slice, final screenshot set, boot evidence, then STOP. No stage 10+ until Amin visually approves.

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

- screenshots/ final set committed
- PROGRESS gate entry with evidence
- Agent stops and reports; deep work blocked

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

## HARD STOP

This stage ends the vertical slice. Commit final screenshots to `screenshots/`, record boot-test evidence in `PROGRESS.md`, report, and STOP. Do not start stage 10 or any deep work until Amin gives visual approval of the screenshots.
