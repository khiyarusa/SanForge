# 12 — Stage plan (60 stages)

## Protocol (every stage)

- Earliest incomplete stage first. Load the skills named in the stage file from `.opencode/skills/`.
- Small steps, brief thinking, never wait for approval inside a stage. Stuck >20 min on one bug: skip, note in PROGRESS.md, continue.
- Stage done = pushed commit + green CI + PROGRESS.md evidence (+ screenshots for visual stages). Never claim done on your own word.
- Red CI: read the log, fix first, same run.
- **open.mp primary, SA-MP classic compatibility** in every codegen/export stage.
- No subagents. No secrets. No Rockstar assets.

## The gate

Stages 00–09 = beautiful vertical slice. After stage 09: screenshots + boot evidence, then **STOP** until Amin visually approves. Stage 10+ is blocked before that approval.

## Stages

| # | Title | Skills |
|---|---|---|
| 00 | Repo, CI and toolchain pins | tauri-rust-core |
| 01 | IR core and Command Bus | tauri-rust-core |
| 02 | Map data pipeline (public sources) | gta-asset-import-legal |
| 03 | Stylized San Andreas map in 3D | threejs-weak-pc |
| 04 | Placement editing on the map | threejs-weak-pc, visual-qa-gate |
| 05 | UI shell: menus, Persian copy, creator corner | visual-qa-gate |
| 06 | Pawn codegen v1 (open.mp primary) | pawn-codegen, samp-openmp-core |
| 07 | Classic SA-MP compatibility layer v1 | samp-openmp-core, pawn-codegen |
| 08 | Compile + boot test harness | samp-openmp-core |
| 09 | SLICE GATE: screenshots + stop for Amin | visual-qa-gate |
| 10 | Scene depth: layers, zones, interiors | threejs-weak-pc |
| 11 | Catalog depth and placement helpers | threejs-weak-pc |
| 12 | Accounts, characters, spawn flow | rp-systems-design, pawn-codegen |
| 13 | Dialogs and menus builder | textdraw-dialog-ui |
| 14 | Textdraw editor (640x448) | textdraw-dialog-ui |
| 15 | Jobs system | rp-systems-design |
| 16 | Factions system | rp-systems-design |
| 17 | Economy core | rp-systems-design |
| 18 | Shops and businesses | rp-systems-design |
| 19 | Houses and properties | rp-systems-design |
| 20 | Vehicles system | rp-systems-design |
| 21 | Inventory and items | rp-systems-design |
| 22 | Police and prison | rp-systems-design |
| 23 | Missions and events | rp-systems-design |
| 24 | Sentence builder for logic | rp-systems-design |
| 25 | Block builder for logic | rp-systems-design |
| 26 | Direct code editing | pawn-codegen |
| 27 | Templates library | rp-systems-design |
| 28 | AI agent: chat + scoped context | ai-tool-safety |
| 29 | AI agent: tools + transactions | ai-tool-safety |
| 30 | AI agent: vision + code changes | ai-tool-safety |
| 31 | AI templates/extensions sandbox | ai-tool-safety |
| 32 | Real-asset mode: GTA install reader | gta-asset-import-legal |
| 33 | Streamer and large-map performance | samp-openmp-core, threejs-weak-pc |
| 34 | MySQL option + database tooling | pawn-codegen |
| 35 | Admin, moderation, anti-cheat basics | rp-systems-design |
| 36 | World atmosphere and dynamic systems | rp-systems-design |
| 37 | Validation depth and fix-it actions | pawn-codegen |
| 38 | Export packaging polish | samp-openmp-core |
| 39 | Performance hardening (weak PC) | threejs-weak-pc, tauri-rust-core |
| 40 | Accessibility and i18n | visual-qa-gate |
| 41 | Project management: versions, backup, import | tauri-rust-core |
| 42 | Collaboration-ready project format | tauri-rust-core |
| 43 | More systems: medical, news, government | rp-systems-design |
| 44 | Gang wars, turfs, territory depth | rp-systems-design |
| 45 | Racing, derby, minigames pack | rp-systems-design |
| 46 | NPCs and actors | samp-openmp-core |
| 47 | Custom objects and art direction tools | threejs-weak-pc |
| 48 | Sound and ambience hooks | rp-systems-design |
| 49 | Server management from the tool | samp-openmp-core |
| 50 | Diagnostics: crashdetect + error translator | samp-openmp-core |
| 51 | Update channel and release pipeline | tauri-rust-core |
| 52 | Documentation inside the tool | visual-qa-gate |
| 53 | Hardening: fuzzing and edge cases | tauri-rust-core, pawn-codegen |
| 54 | Security audit pass | ai-tool-safety |
| 55 | Full RP golden server | rp-systems-design |
| 56 | Polish: animation and feel | visual-qa-gate |
| 57 | Beta packaging and user testing fixes | visual-qa-gate |
| 58 | Release candidate | samp-openmp-core, visual-qa-gate |
| 59 | v1.0 release | visual-qa-gate |

Stage files: `docs/stages/stage-00.md` … `stage-59.md`. Each is the exact work order for its stage.

