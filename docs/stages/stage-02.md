# Stage 02 — Map data pipeline (public sources)

## Skills to load first

- `.opencode/skills/gta-asset-import-legal/SKILL.md`

Also re-read: `MASTER-PROMPT.md`, `AGENTS.md`, and the docs named below.

## Focus

Fetch/normalize public catalog and coordinate data with provenance; heightfield, places, interiors, object/vehicle/skin catalogs.

**Owner directive (Amin, 2026-12-25, locked): do NOT invent or hand-author the
map.** Download open-source gamemodes and public open sources and extract the
San Andreas map data and coordinates from them. Record the source URL and
license of every dataset in the provenance file. No Rockstar assets are
distributed. See `docs/03-map-data-legal-extraction.md`.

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

- Provenance records for every dataset
- Catalog counts validated (~15702 objects, 212 vehicles, skins 0-311)
- Height lookup API in Rust with tests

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
