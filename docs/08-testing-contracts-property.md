# 08 — Testing: contracts, property tests, boot test, visual gate

## Contract style (Rattle-style requires/ensures)

Every command, codegen pass, importer and AI tool declares:

- **requires** — preconditions; violation = typed error, no mutation.
- **ensures** — postconditions guaranteed on success.
- **invariant** — what always holds (IR referential integrity, limits,
  coordinate range, history consistency).

Contracts are written in the stage file, implemented as validation + assertions,
and tested. Example:

```
command PlaceVehicle
  requires: model in 400..=611, position in [-3000,3000]^2, vehicle count < 2000
  ensures:  node exists with given transform; inverse command removes exactly it;
            history length +1; validation issues unchanged or improved
```

## Property-based tests (mandatory areas)

- Command apply→inverse = identity on IR (random command sequences).
- Transaction atomicity: failing command mid-transaction leaves IR untouched.
- IR serialization round-trip: canonical JSON → IR → canonical JSON identical.
- Quaternion→Euler→quaternion round-trip within tolerance (IPL import).
- Codegen determinism: same IR + target → byte-identical files.
- Validation soundness: generated random valid IR exports and compiles;
  mutated invalid IR is caught by validation before codegen.
- Coordinate/limit boundaries: -3000/+3000 edges, 1000th object, 4096th dialog
  char, 256th per-player textdraw.
- Migration: old-version IR fixtures migrate without losing known fields.

Rust: proptest (or equivalent pinned). Frontend: property tests for command
construction from gestures where logic lives in TS.

## Golden gamemode

A reference project exercising placement + several systems, committed as IR
fixture. CI: codegen for open.mp (primary) and classic → compile with pinned
pawncc → boot both pinned servers headless → assert gamemode-loaded line in
`server_log.txt`, no Runtime Error 19, no crashdetect report. Golden diffs
reviewed like code changes.

## Boot test harness

- Downloads pinned server releases (never committed), runs on a test port,
  timeout-bounded, log captured as evidence.
- In-app Export & Test uses the same harness; result shown in plain Persian.
- Compile-only success is never reported as done, in CI or in the app.

## Visual QA gate

- Every visual stage commits real screenshots to `screenshots/`.
- Checklist per screenshot: canvas ≥90%, narrow bars, Persian shaping correct,
  **no vertical letter-under-letter text**, menus modern and tidy, map alive
  (not four simple shapes), creator corner present, no overlap/clipping.
- Stage 09 ends the slice: screenshots + boot evidence, then STOP for Amin's
  visual approval before stage 10. Later visual stages keep the same gate
  discipline at smaller scale.

## Test layers and CI

- Rust unit + property tests; frontend unit tests; codegen golden tests;
  boot tests (both targets); screenshot tests for key screens; performance
  smoke (frame budget on a synthetic heavy scene) from the stage that adds
  the 3D scene.
- CI red = fix first, same run, before new work. Stage done requires green CI
  + pushed commit + PROGRESS evidence.
