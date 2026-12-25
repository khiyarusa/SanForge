# PROGRESS — SanForge

Ledger of stage completion. A stage counts as done only with a pushed commit,
green CI, and evidence recorded here (plus screenshots for visual stages).

## Status

- Current stage: 02 (Map data pipeline)
- Visual gate: screenshots of the stage 00–09 slice are NOT yet approved by Amin.
  Deep work (stage 10+) is blocked until that approval.

## Stage log

| Stage | Title | Status | Commit | CI | Evidence |
|---|---|---|---|---|---|
| 00 | Repo, CI and toolchain pins | done | `03ce1c5` | green (run 51775680184) | Rust workspace (`crates/core`, `crates/server`), Tauri 2 skeleton (`src-tauri`), Svelte 5 + TS + Vite shell with narrow top/right bars and creator corner; tests 2 Rust + 2 frontend; dist 244.8 KiB / JS 41.2 KiB within budget; docs/07 pinned + licenses re-checked 2026-12-25 (open.mp v1.6.7.3218, pawncc 3.10.10, …); app shell screenshot verified locally |
| 01 | IR core and Command Bus | done | `751c179` | green (run 51777560860) | Typed IR nodes (Object/Vehicle/Spawn) with UUIDs, canonical JSON (sorted keys, normalized floats), typed Command enum with requires/ensure/apply→inverse, atomic transactions, undo/redo/history, SQLite save/load + autosave recovery; proptest: apply→inverse identity, transaction atomicity, canonical round-trip; 9 Rust tests + HTTP bridge smoke (422 out-of-range, undo restores) |
| 02–09 | Vertical slice (see docs/12-stage-plan.md) | pending | — | — | — |
| 10–59 | Deep build (blocked by visual gate) | pending | — | — | — |

## Notes

- Documentation set created by Moz before stage 00: `docs/00`–`docs/12`,
  `docs/stages/stage-00.md` … `stage-59.md`, skills in `.opencode/skills/`.
- Locked: open.mp is the primary target; SA-MP classic is the compatibility
  target. Output runs on both, open.mp first.
