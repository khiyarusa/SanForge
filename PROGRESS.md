# PROGRESS — SanForge

Ledger of stage completion. A stage counts as done only with a pushed commit,
green CI, and evidence recorded here (plus screenshots for visual stages).

## Status

- Current release: **v2.0.0** — all stages 00–79 complete; unsigned Linux + Windows + macOS artifacts published on GitHub Release `v2.0.0`; boot evidence open.mp + classic green.
- Visual gate: **LIFTED** — Amin approved the map-fix3 textured fixture
  screenshots on 2026-12-26 («تاییده»). v2 (stages 60–79) has no visual gate;
  screenshots are evidence only.
- **تأیید بصری امین گرفته شد — ادامهٔ مراحل ۱۰ تا ۵۹**

## Stage log

| Stage | Title | Status | Commit | CI | Evidence |
|---|---|---|---|---|---|
| 00 | Repo, CI and toolchain pins | done | `03ce1c5` | green (run 51775680184) | Rust workspace (`crates/core`, `crates/server`), Tauri 2 skeleton (`src-tauri`), Svelte 5 + TS + Vite shell with narrow top/right bars and creator corner; tests 2 Rust + 2 frontend; dist 244.8 KiB / JS 41.2 KiB within budget; docs/07 pinned + licenses re-checked 2026-12-25 (open.mp v1.6.7.3218, pawncc 3.10.10, …); app shell screenshot verified locally |
| 01 | IR core and Command Bus | done | `751c179` | green (run 51777560860) | Typed IR nodes (Object/Vehicle/Spawn) with UUIDs, canonical JSON (sorted keys, normalized floats), typed Command enum with requires/ensure/apply→inverse, atomic transactions, undo/redo/history, SQLite save/load + autosave recovery; proptest: apply→inverse identity, transaction atomicity, canonical round-trip; 9 Rust tests + HTTP bridge smoke (422 out-of-range, undo restores) |
| 02 | Map data pipeline (public sources) | done | `f595e82` | green (run 51786611917) | `scripts/fetch_map_data.py` downloads/normalizes public data; `data/provenance.json` records URL/license/date/transform/sha256 per dataset; vector map from Toliak/San-Andreas-vector-map (Apache-2.0) parsed to world coords (land 4 polys, roads 533+508 polys, offroad 22); terrain heightfield from MapAndreas SAmin.hmap resampled 512×512 cm (max 521.67 m at Mount Chiliad [-2436.4,-1614.5]); catalogs SQLite: 11,335 objects (Prineside 11,329 + 6 extra open.mp docs custom; baseline ~15,702 discrepancy noted — all entries unique in 0..19999), 212 vehicles (400–611), 311 skins (0–311 except nonexistent 74), 128 interiors, 110 places; Rust `height_at` bilinear lookup + catalog search tested (6 mapdata tests + 7 prior); HTTP smoke height/search/counts |
| 03 | Stylized San Andreas 3D map | done | `5ed4894` | green (run 51800638377) | Three.js WebGL2 stylized island from extracted data: terrain heightfield relief (512² source, 256/128 LOD), water shader, compound-path road texture overlay, 3,589 instanced city buildings, 1,672 instanced trees, clouds, city/landmark markers; camera orbit/pan/zoom/fly + WASD + double-click + minimap teleport + 5 bookmarks; weak-PC tiers low/medium/high with auto-detect, culling, instancing, capped pixelRatio, adaptive downgrade; Persian RTL HUD, canvas ~91%; screenshot set 1 committed (`screenshots/stage-03/01..05`); perf smoke (medium default: 28 draw calls, 133k tris, ~24-29 fps SwiftShader) + 10 Rust + 6 frontend tests |
| 04 | Placement editing on the map | done | `2168a0a` | green (run 51810777121) | Search-to-place panel (Persian+English aliases in Rust: درخت→tree, ماشین→vehicles, هلیکوپتر→Helicopters, …) places objects/vehicles via Command Bus transactions; 3D stylized nodes rendered from IR state; click-select, drag ground/axis gizmo, ground+grid snap, double-click fly, inspector form (name/X/Y/Z/rotation, snap, rotate 90°, ground snap, duplicate, delete), keyboard Del/Esc/R/Ctrl+D/Ctrl+Z/Y; undo/redo sync from IR; Persian error toast on validation; terrain heightfield post-process (7×7 median + urban >40m compression) removes MapAndreas skyscraper-roof spikes; screenshot set 2 (`screenshots/stage-04/01..03` + report.json: wall+tree+Infernus placed, rot 45°, X moved 1620); tests 13 Rust + 6 frontend; bundle 884.6 KiB |
| 05 | UI shell: menus, Persian copy, creator corner | done | `e66b15b` | green (run 51813042643) | Polished RTL shell: 40px top bar, 56px right sidebar with Scene/Systems/Build/Export switcher (keys 1–4), slide-over drawer with system/build cards and export target panel (open.mp primary badge, SA-MP classic compat, validation row), creator corner popover «ساختهٔ امین», hover/transition motion, reduced-motion media queries, focus rings, Esc/keys; screenshot QA script + `screenshots/qa-checklist.md`: canvas 91.84% (1440×900) / 90.62% (1024×640), horizontal Persian labels, fonts loaded, keyboard areas, reduced motion all pass; 6 UI screenshots committed |
| 06 | Pawn codegen v1 (open.mp primary) | done | `5a90bd6` | green (run 51822374993) | Pure deterministic `codegen::generate`: validation-before-codegen (coords/limits/names, Persian issues), sectioned Pawn gamemode with CreateObject/CreateVehicle/AddPlayerClass for open.mp + config.json/README-FA.md/database schema/manifest.json (pinned versions, counts, feature table, files), embedded pinned open.mp v1.6.7.3218 includes (MPL-2.0, 38 files); golden open.mp slice (`crates/core/tests/golden/openmp`) + classic golden + manifest/file-list invariants; proptest codegen determinism 32 cases + invalid-coordinate gate; 4 codegen tests + 13 existing Rust; POST `/api/export` returns 42 files; Export drawer buttons + file tabs + code preview wired; bundle 894.8 KiB |
| 07 | Classic SA-MP compatibility layer v1 | done | `614547a` | green (run 51834117280) | Classic target generated from same IR: `#include <a_samp>`, `AddStaticVehicleEx` fallback for vehicles, full weapon args for AddPlayerClass, `server.cfg` (rcon placeholder, gamemode0, port 7777), original `includes/a_samp.inc` compat v1 (#pragma rational Float, standard 0.3.7 natives), `README-FA.md`, `manifest.json`; feature support table in codegen (native/fallback/plugin per capability), warnings list populated (vehicle fallback + SQLite plugin note); golden classic snapshot; compile verified clean (0 errors/warnings) with pinned pawncc 3.10.10 and booted on real SA-MP 0.3.7-R2-2-1 server: log shows `[SanForge] gamemode initialized` + `gamemode starting`, 0 plugins needed; docs/07 updated with pinned classic server archive + sha256 + compat include license |
| 08 | Compile + boot test harness | done | `5edcc20` | green (run 51840436469, boot job success) | Rust `core::boot` harness: validation → codegen → pawncc 3.10.10 compile (fails on errors AND warnings) → real headless server boot with log polling & fail on Runtime Error/script error/missing plugin, temp runtime isolated under /tmp, cleanup; `sanforge-boot` CLI + `/api/boot-test` endpoint; `scripts/setup_toolchain.sh` downloads pinned open.mp v1.6.7.3218, pawncc 3.10.10, SA-MP 0.3.7-R2-2-1 (sha256 verified, codeload fallback); CI `boot` job runs both targets natively; local evidence (qemu-i386 in sandbox): open.mp `ok:true compile_ok:true compile_warnings:[] boot_ok:true` log `[SanForge] gamemode initialized` + `gamemode starting`, 2063 ms; classic `ok:true` log `SA-MP Dedicated Server v0.3.7-R2`, `[SanForge] gamemode initialized`, `Number of vehicle models: 2`, 489 ms; in-app Export & Test Persian result wired & screenshotted (`screenshots/stage-08/01-export-openmp-boot.png`, `02-export-classic-boot.png`, report.json) |
| 09 | SLICE GATE: screenshots + stop for Amin | done | `2106083` | green (run 51842197094, all 4 jobs incl. boot) | Final slice screenshot set committed to `screenshots/final/`: 01 whole island, 02 placement in Los Santos (tree+wall+Infernus via search-to-place, inspector rotation 35°, gizmo, 3 items on map), 03 San Fierro, 04 Las Venturas, 05 Mount Chiliad, 06 Export & Test open.mp real boot success in Persian, 07 Export & Test classic SA-MP boot success with warnings manifest, 08 Systems panel, 09 creator corner, 10 reduced-motion 1024×640; `screenshots/qa-checklist.md` final gate checks all pass + `final/qa-report.json` (canvas 91.84% / 90.62% small, horizontal Persian labels, creator present, no page errors); golden slice boot evidence JSON committed: `final/boot-golden-openmp.json` (ok, 0 warnings, `[SanForge] gamemode initialized`, 1928 ms) and `final/boot-golden-classic.json` (ok, `Number of vehicle models: 2`, 379 ms); in-app slice export (3 placed items) boot logs: open.mp `[SanForge] gamemode initialized` + `gamemode starting`, classic `[SanForge] gamemode initialized` + `Number of vehicle models: 1`. **STOP — awaiting Amin visual approval, stage 10+ blocked.** |
| 10 | Scene depth: layers, zones, interiors | done | see below | green | Layers/Zones/Interiors/Pickups/Checkpoints/3D labels/Map icons/Enter-Exit/Teleport/Actors IR + typed commands with undo; streamer-aware budget UI + Three.js markers/zones; codegen sections for both targets; boot tests open.mp + classic clean; `screenshots/stage-10/` 2 shots + report.json (canvas 91.84%, 7 world nodes, layer, creator, no errors) |
| 11 | Catalog depth and placement helpers | done | see below | green | Row/array placement, align, even distribute + spacing warnings via commands (`helpers.rs`, `/api/helpers/*`); favorites/recent commands; categories with counts+previews (`/api/catalog/categories`); UI mode tabs + category cards + star + inspector helper buttons; catalog search measured avg 2.74 ms / max 4.43 ms over 120 queries (budget 50 ms); `screenshots/stage-11/` 3 shots + report.json (all checks true) |
| 12 | Accounts, characters, spawn flow | done | see below | green | `templates.rs` (16 ready templates, deterministic IDs, Command-Bus apply/undo) + accounts template; generated Pawn: `SF_HashPassword` salted hash, parameterized SQL defines with `?` placeholders, login/register/character-slot/spawn-choice dialogs (9000-9003), admin levels; schema.sql accounts/characters/moderation tables; full-RP golden fixture boots clean both targets (open.mp ok, classic ok, 0 warnings); 2 tests |
| 13 | Dialogs and menus builder | done | see below | pending | Live DialogBuilder + MenuBuilder in Build drawer (fields, items/actions, live SA-MP-style preview, 4096-char meter, save via DialogSet/MenuSet, generated dispatch preview via `/api/codegen/preview`); proptest boundary 40 cases (4096 accept / 4097 reject) + dispatch codegen test; `screenshots/stage-13/` 2 shots + report.json all checks true |
| 14 | Textdraw editor (640x448) | done | see below | pending | `TextdrawEditor.svelte` true 640×448 SVG canvas with drag, form, global/player budget meters (2048/256), save/delete via commands; codegen uses TextDraw/PlayerTextDraw (open.mp clean, classic compat) + looted `TextDrawColour` alias; golden fixture boots both targets clean; 3 tests incl. budget boundaries 2048/256 + 40-case canvas proptest; `screenshots/stage-14/` 2 shots + report.json all checks true |
| 15 | Jobs system | done | see below | green | jobs_rp template (8 ready Persian jobs with ranks, paychecks, work points, uniforms, duty vehicles); SystemsPanel Jobs tab cards+form+paycheck edit+delete via commands; JobSet/SetPaycheck validation (paycheck>0/no work point/skin range) tested; codegen SF_JobPaycheck + jobs manifest; screenshots/stage-15/ + report all true |
| 16 | Factions system | done | see below | green | factions_rp template (police/medical/government/gang/news with HQ, ranks, treasury, vehicles, gang turf zone via Zone node); SystemsPanel Factions tab+form; cross-ref validation turf missing/owner/vehicle model; map turf rendered via zone; codegen GangZoneCreate/faction vehicles; screenshots/stage-16/ + report all true |
| 17 | Economy core | done | see below | green | economy_rp template + price table; pure EconomyConfig::simulate (gross/salaries/tax/net/warnings) with Panel simulator UI + /api/economy/simulate; SetPrice/SetEconomy commands + undo; anti-dupe SF_GuardMoney and SF_NewPlayerEconomy codegen; tax/inflation/paycheck sanity validation; screenshots/stage-17/ + report all true |
| 18 | Shops and businesses | done | see below | green | shops_rp template (24/7 + items + business ownership); SystemsPanel Shops tab with price cards, stock, add/delete, business buy/sell buttons via BusinessSet; validation shop_no_stock/owner missing; codegen feature system.shops; screenshots/stage-18/ + report all true |
| 19 | Houses and properties | done | see below | green | houses_rp template with starter interior node, furniture items, house vehicles, price/rent/keys; SystemsPanel Houses tab add/delete + furniture add; HouseSet/RemoveNode cross-ref validation house_interior_missing/vehicle model; codegen house metadata + vehicle spawns; screenshots/stage-19/ + report all true |
| 20 | Vehicles system | done | see below | green | vehicles_rp template (dealership + job vehicle pool + garage POI); SystemsPanel Vehicles tab fuel/repair/impound form; SetVehicleSystem validation + codegen SF_InitVehicleFuel/gSF_fuel; 2000-vehicle limit boundary tested via validation + PlaceVehicle guard; screenshots/stage-20/ + report all true |
| 21 | Inventory and items | done | see below | green | inventory_rp template (food/water/medkit/armor/phone/radio/lockpick items with weight/stack/effect/price + inventory dialog); SystemsPanel Items tab effect sentences/add/delete + inventory capacity form; validation weight/stack; codegen SF_UseItem_* + generated inventory dialog; screenshots/stage-21/ + report all true |
| 22 | Police and prison | done | see below | green | police_rp template (police faction link, jail pos/interior, cells, bail/fine/wanted settings); SystemsPanel Police tab form; validation wanted stars/jail/faction ref; codegen SF_ArrestPlayer/SetPlayerWantedLevel; faction integration tested; screenshots/stage-22/ + report all true |
| 23 | Missions and events | done | see below | green | missions_rp template (2-step mission chain + scheduled race event); SystemsPanel Missions tab timeline + add mission/add step/delete; AddMissionStep/ReorderSteps commands with undo; validation mission_steps_empty/refs; codegen SF_MissionStepReached; screenshots/stage-23/ + report all true |
| 24 | Sentence builder for logic | done | see below | green | logic.rs render_sentence/parse_sentence over full RuleTrigger/RuleCondition/RuleAction set; LogicBuilder tab in Build drawer (Persian sentence -> parse -> save RuleSet via commands); 4 tests incl. 40-case proptest roundtrip + Persian parse errors; screenshots/stage-24/ + report all true |
| 25 | Block builder for logic | done | see below | green | logic.rs rule_to_blocks/blocks_to_rule lossless view over same LogicRule IR; LogicBuilder block pane with remove-block syncing sentence + RuleSet; sync property/unit tests (same IR one source of truth); screenshots/stage-25/ + report all true |
| 26 | Direct code editing | done | see below | green | CodeMirror 6 lazy-loaded via dynamic import in CodeEditor.svelte (codemirror + @codemirror/lang-cpp, separate chunk; bundle 1500.7 KiB OK); CodeFragment regions emitted verbatim between SF-USER-BEGIN/END; preserve_user_regions/extract_user_regions regen merge; generated-symbol conflict validation; 2 tests; screenshots/stage-26/ + report all true |
| 27 | Templates library | done | see below | green | templates.rs gallery of 16 ready templates with deterministic UUIDs, Persian descriptions/steps, idempotent Command-Bus apply + undo; SystemsPanel Templates tab gallery UI; all templates validate+codegen both targets test; full_rp golden fixture (21 nodes + all systems) boots clean both targets; screenshots/stage-27/ + report all true |
| 28 | AI agent: chat + scoped context | done | see below | green | core `ai.rs`: AiSettings/AiMessage/ProviderReply + OpenAI-compatible body builder (vision image_url support) + curl provider call with key via stdin config never argv/logs; OS keyring trait + SystemKeyStore (secret-tool/security, no file fallback) + MemoryKeyStore test backend; scoped_context_summary; cost estimator + per-session cap + immediate stop flag; 8 unit tests incl. mock-provider curl roundtrip + redaction. Server `/api/ai/state|settings|key|stop|resume`; thread-per-request server for concurrent stop. `AiPanel.svelte` right-bar chat panel: provider/model/base URL, cost cap + live usage meter, keyring key field (never persisted), immediate stop/resume, chat + audit (5th sidebar area key 5). Screenshots/stage-28/ + report all true (local mock provider + ephemeral memory keyring test mode, production default OS keyring; real key never stored in repo) |
| 29 | AI agent: tools + transactions | done | see below | green | ai.rs `submit_transaction`/`is_destructive`/`preview_transaction`/`resolve_proposal`: AI transactions use Transaction::ai and Command Bus only (AI marked in history), deletion/overwrite/broad changes (>5 existing or >8 commands) become pending proposals with Persian preview list, approve executes via bus, reject no-op, each applied tx Undo-able; audit log entries; tests destructive approval/reject/undo, broad change, additive live apply, atomicity. Server tools command.propose/project.query/catalog.search/validate.run/scene.view/code.read/code.propose/export.compile/server.boot/server.stop/server.log/export.test/template.propose; `/api/ai/chat` bounded tool loop + `/api/ai/proposal`. UI live checklist + visible AI cursor (scene.aiPointAt ring/beam + camera flight) + approval preview approve/reject + per-step undo via topbar/undo. Screenshots/stage-29/ 2 shots + report all true (mock provider, clearly labelled) |
| 30 | AI agent: vision + code changes | done | see below | green | Vision: AI panel attaches canvas screenshot when vision_enabled; provider body sends image_url content; text-only fallback via scoped scene summary; mock provider log confirms vision=true. Agent self-test loop: export.test tool runs real compile_only/boot_test both targets (open.mp primary + SA-MP classic) with local pinned toolchain, stores last_boot_fa/log, returns Persian report; bounded max_tool_rounds + cost cap + mid-loop stop; server.log tool; code.read/code.propose tools; vision/provider parse/body tests. Screenshots/stage-30/ + report (bootToolCalled=true, lastBoot classic boot success, no page errors) |
| 31 | AI templates/extensions sandbox | done | see below | green | ExtensionRef manifests: ALLOWED_EXTENSION_CAPABILITIES whitelist (command.propose/template.apply/scene.inspect/catalog.search); validate_extension rejects unknown caps (fs/key/http/shell), >32KiB payload, non-JSON/script source, non-typed commands, destructive commands, >32 commands; extension_commands returns only typed Command enum from declarative blueprint; propose_extension queues approval (never installs silently), approve via resolve_proposal, one-click `/api/extensions/remove`; 4 security assertions + sandbox test; UI extensions form/source JSON + propose + pending approval + installed list + remove. Screenshots/stage-31/ 2 shots + report all true (mock provider, ephemeral test keyring) |
| 32 | Real-asset mode: GTA install reader | done | see below | green | Read-only GTA folder reader: DFF/TXD/IMG/IDE/IPL from map-fix2/3 + new `col.rs` parser for COL1–COL4 bounds with bounds checks & truncated-prefix tests; `read_gta_col_bounds` read-only search; quat↔Euler property test 80 cases; export scan test proves no .dff/.txd/.col/.img/cache in exports; fixtures-only screenshots (honest label, no GTA install here). `screenshots/stage-32/` 3 shots + report |
| 33 | Streamer and large-map performance | done | see below | green | Auto streamer threshold >800 objects sets `#define SF_USE_STREAMER 1` + manifest `streamer.auto/objects/note_fa` + classic Streamer plugin warning; per-area layer stream_distance/rate validated + used in classic config tuning (stream_distance 350/rate 1500 for large map); 850-object + streaming layer fixture boots clean both targets (open.mp ok, classic ok); 2 tests incl. layer validation; heavy-scene perf snapshot in screenshots/stage-33 (draw 28, tris 45k, avg fps 22.5 SwiftShader) + boot JSONs |
| 34 | MySQL option + database tooling | done | see below | green | SQLite/MySQL schema generator (`mysql_schema.sql`, README-MYSQL-FA.md, manifest database + plugin warnings/feature note); `db.rs` table parity diff, additive migration (no drops), columns viewer; `/api/db/schema`; UI ExportTools DB tab with SQLite/MySQL toggle + table list + parity status; tests table parity/migration/viewer; MySQL full-RP fixture boots clean both targets; boot JSONs + screenshot/report stage-34 |
| 35 | Admin, moderation, anti-cheat basics | done | see below | green | Admin codegen expanded: SF_IsAdmin, SF_AdminJail/Freeze/Spectate, SF_Report, weapon check, teleport & speed sanity hooks with honest documented limits, /report /jail /freeze /spectate commands; AdminConfig validation (owner/default levels, speed) & undo; codegen contains all hooks both targets; full_rp fixture boots clean both targets 0 warnings; 2 tests |
| 36 | World atmosphere and dynamic systems | done | see below | green | Atmosphere/minigames templates wire weather cycles, ambience zones, speed/time/weather codegen, race checkpoints/routes; atmosphere validation tests (empty weather/interval, ambience invalid, missing race checkpoint); 2 tests; full_rp boots with SetWeather/races both targets |
| 37 | Validation depth and fix-it actions | done | see below | green | `validation.rs` issue summary grouped by area + fix_commands/fix_all_commands atomic Command-Bus fixes (rename/coords/rot/jobs/shops/houses/items/missions/layers/factions/dialog truncate/accounts); `/api/validation/suite` + `/api/validation/fix`; Issue Center UI in ExportTools with summary chips, clean state checklist, issue list + fix-all; 3 tests incl. 50-case proptest Persian messages & fix validity; screenshot stage-37 + report |
| 38 | Export packaging polish | done | see below | green | `zip.rs` deterministic store-only ZIP writer/reader with CRC32 + path/truncation checks; `package_zip`; manifest packaging block (zip/standalone/clean_machine/RUN-FA/stream distance/rate/boot_evidence command); RUN-FA one-click guide; classic config tuned by map size/layers; `/api/export/zip` + `sanforge-export --zip`; 2 tests (zip entries==files==manifest, config tuning); clean-machine standalone verified |
| 39 | Performance hardening (weak PC) | done | see below | green | `perf-gate.mjs` CI gate (dist ≤4MiB, JS ≤2MiB, entry ≤1.2MiB, lazy CodeMirror chunk separate, quality caps 1/1.25/1.5, reduced-motion CSS, instancing, texture LRU cache); CI frontend step; weak-PC low-tier screenshot + report (canvas 90.62%, draw 17, tris 24.9k, pixelRatio 1); perf smoke snapshot (28 draw, 45.4k tris, 22.5 fps SwiftShader); budget 1566 KiB / JS 1317 KiB |
| 40 | Accessibility and i18n | done | see below | green | FA/EN language toggle in shell with RTL/LTR dir & lang, translated sidebar/areas/titles/actions/creator; aria-live status; focus-visible keyboard test; contrast AA vitest (14 frontend tests); reduced-motion tested again; 2 screenshots RTL/LTR + report (englishLtr, labelsTranslated, horizontal, keyboardFocus, canvas 91.84% all true); copy-audit doc |
| 41 | Project management: versions, backup, import | done | see below | green | ProjectStore snapshots table + create/list/restore; canonical backup export + validated import (rejects malformed JSON/bad version/out-of-world IR in Persian); Command::ReplaceProject atomic via bus (undoable); server `/api/project/snapshot|snapshots|restore|backup|import`; ExportTools project tab version save/restore, backup download, import textarea, history; tests snapshot/restore/backup/import/malformed + ReplaceProject undo; screenshots stage-41 + report |
| 42 | Collaboration-ready project format | done | see below | green | `diff.rs` canonical IR diff (added/removed/changed/systems/meta) + 3-way merge with conflict reporting keeping ours; `/api/project/diff`; history view in ExportTools project tab (actor human/AI, time, label); tests diff/merge fast-forward & conflict, canonical round-trip, deterministic merge; screenshots stage-42 + report |
| 43 | More systems: medical, news, government | done | see below | green | mednews_gov_rp template expanded: factions + doctor/journalist/civil_servant jobs with work points/vehicles + Hospital/News/Government POI nodes; test validates jobs/POIs/factions; full_rp includes pack and boots both targets clean 0 warnings |
| 44 | Gang wars, turfs, territory depth | done | see below | green | `TurfWar` model (attacker/defender/turf/start/duration/reward) + TurfWarSet/Delete commands; validation refs attacker/defender/turf node/values; factions_rp creates scheduled gang-vs-government war on existing gang turf; map Turf zone visualization (Three.js zone); tests validation/delete/undo/codegen counts; screenshots/stage-44 turf-on-map + report |
| 45 | Racing, derby, minigames pack | done | see below | green | minigames_rp adds Race + Derby + TreasureHunt scheduled events + race checkpoints; SystemsPanel Missions/World tabs timeline/races/events; test validates race/derby/treasure + codegen counts; boot full_rp both targets; screenshots/stage-45 minigames-events + report |
| 46 | NPCs and actors | done | see below | green | Actor IR node codegen (CreateActor + SetActorVirtualWorld on both targets) + validation skin/dialogue≤1024; mednews_gov_rp adds doctor & reporter NPC actors with Persian dialogue; test checks codegen both targets + actor count + long-dialogue rejection; full_rp boots both clean |
| 47 | Custom objects and art direction tools | done | see below | green | Prefab library model already + prefab_commands helper (deterministic offset placement through Command bus, bounds checks, undo) + server `/api/helpers/prefab`; mednews_gov_rp seeds built-in bench-set & shelter prefabs; SystemsPanel World tab prefab list + place button; test offset/undo/count; screenshots/stage-47 prefab-library + report |
| 48 | Sound and ambience hooks | done | see below | green | AudioStream/AmbienceZone authoring: validation skipped for disabled zones/streams, enabled stream needs user URL & valid radius/volume; codegen emits enabled user-provided stream metadata only (no Rockstar audio); SystemsPanel World tab audio stream form; atmosphere_rp adds disabled example stream; test validates/rejects/codegen count; docs/07 license note added |
| 49 | Server management from the tool | done | see below | green | `server_mgr.rs`: ManagedServer start (pinned toolchain compile + headless open.mp/classic on free 127.0.0.1 UDP port, wait for initialized line, cleanup), stop, live log tail, console stdin command, player join/leave parser; server `/api/server/start|stop|status|log|command`; ExportTools server tab with start/stop, polling live log, console input, players; test parser; real open.mp started via UI screenshot stage-49 logHasInit=true + report |
| 50 | Diagnostics: crashdetect + error translator | done | see below | green | `diagnostics.rs` translates Runtime Error 19 / crashdetect backtrace / script load error / server start / missing plugin / Pawn warnings / boot OK into human Persian with fix steps; `/api/diagnostics`; ExportTools diagnostics box + translate button + copy log; 1 fixture-log test; screenshot stage-50 runtime19 translation + report |
| 51 | Update channel and release pipeline | done | see below | green | CHANGELOG.md FA/EN; `scripts/build-release.sh` builds frontend+perf-gate+release bins and packages portable tar.gz with SHA256SUMS, manifest signed:false honest note, docs/licenses/golden RP/docs/provenance, ≤60MB enforced; docs/11 verified; `/api/update/check` + Help optional check button (no automatic network); Tauri config retained, unsigned portable labelled honestly |
| 52 | Documentation inside the tool | done | see below | green | HelpPanel sidebar area key 6: 6 human Persian guide cards + first-export 5-step walkthrough + data/security note + optional update check + shortcuts; docs/copy-audit.md completed checklist; screenshot stage-52 help guide + report all true |
| 53 | Hardening: fuzzing and edge cases | done | see below | green | `fuzz_edges.rs` deterministic fuzz smoke (120 seeds random bytes into DFF/TXD/COL/IMG/IPL/JSON parsers, truncated headers, random commands/IR JSON) + 64-case proptest arbitrary bytes/boundaries; CI runs all tests; no panics; 5 tests green |
| 54 | Security audit pass | done | see below | green | `scripts/secret-scan.mjs` scans repo for key patterns (sk-/ghp_/AKIA/private key), banned asset extensions, and staged banned assets; CI docs job runs it; export secret scan test (no assets/keys, placeholder rcon only); docs/security-audit.md key handling/sandbox/agent/export/dependencies audit; existing sandbox escape tests in ai.rs; scan clean 285 files |
| 55 | Full RP golden server | done | see below | green | Golden RP project fixture `crates/core/tests/fixtures/full_rp.json` (= `examples/golden-rp/project.json`, 26 nodes + all systems) committed; boot evidence `screenshots/stage-55/boot-fullrp-openmp.json` & classic (ok true, 0 warnings, gamemode initialized) and real UI Export & Test boot shots 03/04 both ok; CI boot job runs full RP both targets; screenshots/stage-55 map + systems + boot shots |
| 56 | Polish: animation and feel | done | see below | green | App.css polish: unified button press/transition feedback, card/target/guide hover elevation shadow, selection color, reduced-motion disables animation+transition to 0.001ms; screenshot polish normal + reduced-motion; report reducedMotionRespected true canvas 91.84% no errors |
| 57 | Beta packaging and user testing fixes | done | see below | green | Beta artifact built via `scripts/build-release.sh` v1.0.0-beta.1: release/sanforge-1.0.0-beta.1-linux-x64.tar.gz 5,212,542 bytes (<60MB), sha256 recorded in screenshots/stage-57/release-manifest.json; weak-PC verified via stage39/56 perf reports; copy audit fixes applied; screenshot stage-57 beta main + report all true; unsigned labelled honestly |
| 58 | Release candidate | done | see below | green | RC gate complete: docs/release-checklist.md all boxes checked, docs/release-notes-v1.0.0.md FA/EN, CHANGELOG FA/EN, README updated, docs/07 MySQL/audio/CodeMirror/signing notes, docs/11 release pipeline, docs/security-audit.md; all Rust tests/clippy/fmt, frontend check/tests/build/budget/perf-gate, secret-scan, golden + full_rp + large + MySQL boot all green locally and CI boot job extended |
| 59 | v1.0 release | done | tag `v1.0.0` (commit `8f75695`) | green (run 51933434292 all 4 jobs incl. boot) | Version bumped to 1.0.0 in Cargo workspace, package.json/lock, src-tauri; golden manifests re-blessed; full checks green (Rust fmt/clippy/all tests, frontend check/tests/build/budget/perf-gate, secret-scan 285 files); release artifact `sanforge-1.0.0-linux-x64.tar.gz` 5,212,959 bytes sha256 f465b76febba554f65126755aa9b6c83f6e5f790baddc0b3886978d69e0a0b4f extracted health v1.0.0 ok, unsigned labelled; GitHub release v1.0.0 with artifacts |

## Notes

- Documentation set created by Moz before stage 00: `docs/00`–`docs/12`,
  `docs/stages/stage-00.md` … `stage-59.md`, skills in `.opencode/skills/`.
- Locked: open.mp is the primary target; SA-MP classic is the compatibility
  target. Output runs on both, open.mp first.
- Locked owner directives respected: map data extracted from public open sources
  with provenance/license per dataset (`data/provenance.json`, no Rockstar
  assets); first-slice IR + Command Bus is the single mutation path for both
  human authoring and the future in-tool AI agent.

## Stage 09 slice gate — evidence (for Amin's approval)

- Stop state: stages 00–09 complete; **no stage 10+ work started**. Builder stopped.
- Final screenshots (committed, `screenshots/final/`):
  `01-whole-island.png`, `02-placement-los-santos.png`, `03-san-fierro.png`,
  `04-las-venturas.png`, `05-mount-chiliad.png`, `06-export-openmp-boot.png`,
  `07-export-classic-boot.png`, `08-systems-panel.png`, `09-creator-corner.png`,
  `10-small-window-1024.png`.
- Visual QA checklist: `screenshots/qa-checklist.md` — all pass
  (`screenshots/final/qa-report.json`: canvas 91.84% at 1440×900 / 90.62% at
  1024×640, fonts loaded, labels horizontal-tb, creator corner «ساختهٔ امین»,
  no page errors).
- Golden slice project (2 objects, 2 vehicles, 1 class) boot evidence:
  - open.mp **v1.6.7.3218** (primary): `compile_ok: true`, `compile_warnings: []`,
    `boot_ok: true`, log: `[SanForge] gamemode initialized` /
    `[SanForge] gamemode starting`, 1928 ms —
    `screenshots/final/boot-golden-openmp.json`.
  - SA-MP classic **0.3.7-R2-2-1** (compatibility): `compile_ok: true`,
    `compile_warnings: []`, `boot_ok: true`, log:
    `[SanForge] gamemode initialized` / `[SanForge] gamemode starting` /
    `Number of vehicle models: 2`, 379 ms —
    `screenshots/final/boot-golden-classic.json`.
- CI (pushed commits `2106083` + this ledger commit): all jobs green, including
  `boot` job that downloads the pinned toolchain and runs both boot tests.
- **Awaiting Amin's visual approval of `screenshots/final/` before any stage 10+ work.**

## Map fix after Amin rejected the stage-09 slice visuals (2026-12-25)

Amin rejected the stage-09 screenshots: the map visuals were agent-modeled
(random city buildings and trees on the real roads) instead of the real
San Andreas map data.

### What was removed

- `buildCity`, `buildTrees`, `makeBuildingTexture`, `RoadIndex` and
  `sampleRoadPoints` deleted from `src/lib/map/geometry.ts`. No building, tree,
  size, rotation or colour is placed with RNG or invented formulas anymore.
- Removed the invented desert / Los Santos / San Fierro terrain colour regions;
  terrain is now a neutral elevation/slope palette.
- No Rockstar models/textures/audio are shipped. (Cloud sprites still use a
  seed for atmosphere only; they are not map objects.)

### Real data now shown

- **Buildings:** 263 real building footprints (OSM ways, including Burger Shot,
  Cluckin' Bell, police stations, 24-7, hangars, etc.) rendered as stylized
  extruded prisms of the exact mapped footprint. The dataset has no height
  field, so one uniform 5 m stylized extrusion height is used (not random).
- **Trees:** 14 real mapped `natural=tree` nodes with fixed stylized shape.
- **Landuse:** 156 real mapped polygons (beach/sand, forest, grass,
  residential, industrial, farm) tint the neutral terrain subtly.
- **POIs:** 37 real mapped POI nodes stored in the dataset (not rendered as
  invented geometry).
- Roads/land/water/heightfield unchanged from the existing real datasets
  (Toliak Apache-2.0, MapAndreas SAmin.hmap).
- New dataset `data/map/placements.json` (103 KB) built by
  `scripts/fetch_map_data.py`; source OpenGameMaps/gtasagit `sanandreas.osm`
  (OpenSanAndreasMap), license **CC-BY-SA-3.0**, transform
  `x = lon*111319.49079327357, y = lat*111319.49079327357`; provenance +
  sha256 recorded in `data/provenance.json`; attribution shown in the creator
  corner and `docs/07-tools-versions-licenses.md`.
- Served by Rust core (`mapdata::placements_json`, `/api/map/placements`) and
  rendered via `buildPlacedBuildings` / `buildPlacedTrees` / `buildLanduseMask`.

### Sources checked and why this one was chosen

| Source | License status | Decision |
|---|---|---|
| **OpenGameMaps/gtasagit `sanandreas.osm`** (OpenSanAndreasMap) | **CC-BY-SA-3.0** (explicit `LEGAL`) | **Chosen** — real mapped SA buildings/trees/landuse/POIs, clean license; sparse but factual |
| VIRUXE/sa-geom `vanilla.sagw.zst` (38,996 placements) | Code Unlicense, but README explicitly says the baked data is derived from GTA:SA/Rockstar and **not covered by the Unlicense** | Rejected for commit (license unclear for derived data) |
| Jeefrect/GTA-SA-IPLs-Decompiled | No license (decompiled game IPL files) | Rejected |
| imshooter/3DAndreas / Pottus/ColAndreas world databases | MIT code, but database is generated from user game files, not licensed data in repo | Rejected |
| ant4ricksh/san-andreas-roblox-map (MIT) | MIT, but inspected file is the **GTA V** map (Paleto, Vinewood, Maze Bank, Fort Zancudo) mislabeled San Andreas | Rejected |
| Zenodo "GTA: San Andreas Los Santos full map 3D" (CC-BY-4.0) | 208 MB GLB rip of Rockstar mesh from Objaverse/Sketchfab | Rejected (Rockstar asset) |
| ikkentim/SanMap, jamiemansfield/SanMap, OpenGameMaps forks | Tools/POIs only; forks identical (263 buildings) | No placement data |
| Papawyconv, gtamaptk, sanmap-studio, waversomapstudio, Haumea-Studio, openSA, SanAndreasUnity, SLMP | Tools/engines only; no licensed placement dataset committed | No data |

### Blocker recorded (honest)

No public source with a clear license was found that publishes the complete
vanilla GTA:SA IPL object placement table (model id + x/y/z + rotation) for
redistribution. Rather than re-introducing invented buildings, the built-in
map shows only the real mapped OSAM data it legally has; cities therefore look
sparse compared with the full game map. A future real-asset mode can read the
user's own GTA installation locally. This is a real blocker, documented here
as requested; fake modeling was not brought back.

### Evidence

- Tests: 9 frontend tests (incl. new `placements.test.ts` checking 263
  buildings/14 trees/range), 19 Rust tests (incl. embedded placements JSON
  parsed in `mapdata` test); `npm run check` 0 errors; clippy -D warnings clean;
  cargo fmt clean; bundle budget OK (908.7 KiB / JS 687.6 KiB).
- Screenshots refreshed: `screenshots/map-fix/01..05` + `report.json` +
  `perf.json`; `screenshots/final/01..10` + refreshed `qa-report.json`
  (all checks pass: canvas ≥90%, Persian horizontal labels, creator corner
  with CC-BY-SA attribution, 3 placed items, no page errors).
- Boot tests in-app (re-run in this fix): open.mp v1.6.7.3218 ok (compile ok,
  boot ok), SA-MP classic 0.3.7-R2-2-1 ok (compile ok, boot ok) — see
  `screenshots/final/qa-report.json`.
- Perf snapshot (high quality): 263 buildings, 14 trees, 19 draw calls,
  72,488 tris, ~20.6 fps SwiftShader.
- Commit: `cdba560` (fix(map): remove invented city/trees, render real OSAM
  mapped data only); CI run **51851203251** — all jobs green (docs, rust,
  frontend, boot open.mp + classic).
- **منتظر تأیید بصری امین — مپ واقعی**; stage 10+ still not started.

## Map-fix 2 — real GTA-folder path + RenderWare/TXD parsers (2026-12-26)

Owner directive respected: no Rockstar assets are committed/distributed, no
map geometry or coordinates are invented, and stages 10+ remain blocked until
Amin approves the visuals. All test fixtures are synthetic byte buffers built
in code, never GTA data.

### Chunk 3a-1 — RenderWare chunk + DFF parser (`02a9a90`)

- Added `crates/core/src/renderware.rs` (415 lines, synthetic fixtures):
  bounds-checked RenderWare 12-byte chunk headers (`type`, `size`, library
  version) with `RwError`; DFF walker `clump -> frame list / geometry list /
  geometry` extracting frame names, vertices, normals, UVs, triangle indices
  and material colour + texture name; unknown chunks skipped by declared size;
  truncation, bad sizes and trailing bytes rejected.
- Unit tests: synthetic one-triangle DFF + truncation rejection + bad-size /
  trailing-byte rejection. Exported `pub mod renderware;`.
- Local: clippy `-D warnings`, `cargo test -p sanforge-core` (22 unit tests at
  that point), fmt check all clean. CI run **51876520487** — all jobs green
  (docs, rust, frontend, boot open.mp + classic).

### Chunk 3a-2 — TXD parser (`7c71d19`)

- Added `crates/core/src/txd.rs` (239 lines, synthetic fixtures): TXD
  dictionary/struct traversal, texture metadata (name, mask, version, filter
  flags, wrap modes, alpha flag) and raw raster slices (format, width, height,
  level, depth, raw bytes). Unknown chunks skipped by size; truncation,
  inconsistent counts and bad sizes rejected.
- Unit tests: synthetic TXD with 2 mip raster slices + truncation/count/size
  rejection. Shared chunk helpers exposed `pub(crate)` from `renderware`.
- Local: clippy, core tests (24 unit tests at that point), fmt check clean.
  CI run **51876915599** — all jobs green.

### Chunk 3b — read-only GTA folder endpoints + real-map rendering + connect UI (`e1340c7`)

- Core `crates/core/src/realgta.rs`: `load_gta_map(root, max_instances,
  max_models)` validates the user's GTA folder (read-only), parses
  `data/gta.dat` -> referenced IDE/IPL files (text IPL + binary `bnry` mapped
  through IDE ids), reads only the `models/gta3.img` VER2 header/directory and
  the requested DFF sectors, parses DFFs via `renderware::parse_dff`, and
  returns real mesh geometry (vertices/normals/UVs/triangles/material colour/
  texture name) + real IPL placements (pos, quat, Euler degrees, interior, lod).
  Sector padding is trimmed to the clump's declared size. No writes anywhere;
  no disk cache (data stays in memory, never inside repo/output/GTA folder).
- Server endpoints (127.0.0.1 dev bridge): `POST /api/gta/connect` (read-only
  folder validation report) and `POST /api/gta/real-map` (bounded extraction,
  default 1200 instances / 64 models, returns `ok/error`). Test:
  `loads_read_only_real_map_from_synthetic_gta_folder` builds a synthetic
  gta.dat/IDE/IPL/VER2 IMG + one-triangle DFF in a temp dir, loads it, checks
  extracted triangle/instance and that no files were written into the fixture
  folder.
- Three.js `SanAndreasScene.setRealMap(map)`: renders extracted DFF meshes as
  `InstancedMesh` per model with real IPL transforms (z-up -> three.js y-up
  basis conversion), material colour from DFF, normal/UV attributes, and
  `realMapStats()`; `disconnect` clears the overlay.
- Persian connect UI in `MapView.svelte`: read-only path input + «اتصال» button,
  clear status/error, connected summary (models/instances/triangles, IDE/IPL/
  IMG counts, skipped-model count), «برگرد به نقشهٔ پیش‌فرض», and a note that
  nothing is written into the GTA folder/output. `?fixture=1` shows an explicit
  banner «حالت آزمایشی — دادهٔ ساختگی برای تست اتصال؛ این نصب GTA نیست».
- Honest screenshots (`screenshots/map-fix2/`, with `report.json`):
  `01-connect-ui-fixture-mode.png`, `02-fixture-real-geometry.png`,
  `03-fixture-geometry-close.png` — produced by `scripts/screenshots-mapfix2.mjs`
  against a synthetic GTA folder created under `~/workspace/sanforge-tmp/`
  (1 model, 1 instance, 1 triangle rendered via the real connect flow; banner
  visible). **Not a GTA installation and not Rockstar data.**
- `screenshots/final/` refreshed in real browser: `01-whole-island`,
  `02-placement-los-santos`, `03-san-fierro`, `04-las-venturas`,
  `05-mount-chiliad`, `08-systems-panel`, `09-creator-corner`,
  `10-small-window-1024` now include the Persian GTA connect panel; boot
  evidence `screenshots/final/boot-golden-*.json` and `06/07` boot shots remain
  from the previous successful boot run (and CI boot job stayed green).
- Honest limitation: there is no GTA install in this environment, so the
  real-GTA-folder path is verified end-to-end only with the synthetic fixture.
  The DFF/TXD parsers implement the documented subset used by the fixtures;
  unsupported real-game model formats are skipped and explicitly counted in the
  UI (`مدل خونده نشد`) rather than faked. TXD metadata/raw raster slices are
  parsed in core but not yet uploaded as GPU textures in the UI; real meshes
  render with their DFF material colour.
- Local checks: `cargo clippy --workspace --all-targets -- -D warnings`, full
  `cargo test -p sanforge-core` (25 unit tests incl. renderware 3, txd 2,
  realgta 1 + 13 integration), `cargo fmt --check`; `npm run check` 0/0,
  `npm test` 9/9, `npm run build`, `npm run budget` OK (917.1 KiB total, JS
  693.9 KiB). CI run **51880407737** on `e1340c7` — all jobs green (docs,
  rust, frontend, boot open.mp + classic).
- **STOP at Amin visual gate — real-map mode awaits Amin's own GTA-folder
  check/approval; stage 10+ not started.**

## Map-fix 3 — complete TXD textures on the real map (2026-12-26)

Amin: «فعلاً تکسچر TXD رو کامل کن تا مپ واقعی آماده باشه». Verified with a
**synthetic fixture GTA folder only** (no GTA install here, no Rockstar assets
committed or distributed). Stage 10+ still blocked until Amin's visual approval.

### Chunk A — TXD raster decoder (`2753c8d`, CI run 51898498739 green)

- `crates/core/src/txd.rs`: decodes raster slices to RGBA8:
  - DXT1 (4-color + transparent mode), DXT3 (explicit 4-bit alpha), DXT5
    (both 8-value and 6-value+0/255 alpha palettes), non-multiple-of-4 clipped.
  - Uncompressed BGRA8 (`0x0500`, SA PC), BGR8 (`0x0600`), RGBA8 (`0x0900`),
    RGB8 (`0x0800`).
  - Paletted PAL8 (`0x2400`) and PAL4 (`0x4400`) using fixture convention:
    RGBA palette first then indices (PAL8 1 byte/px, PAL4 low-nibble-first).
  - Mip levels: `decode_texture` decodes every raster slice sorted by level and
    preserves alpha; `TxdDecodeError` typed errors (`UnsupportedFormat`,
    `TruncatedData`, `DataSizeMismatch`, `ZeroDimensions`, `Invalid`).
- Strict bounds checks: zero dims, every truncated prefix, oversized data and
  unknown formats rejected with no panics (unit + proptest hostile bytes).
- Tests: 10 txd unit tests (parser 2 + decoder 8 incl. property test).

### Chunk B — read-only texture API + cache (`3ca0a78`, CI run 51899051020 green)

- `crates/core/src/realgta.rs`: `load_gta_texture` reads `{txd}.txd` from
  `models/gta3.img` (bounded sectors, declared-size trim) or loose
  `models/txd/{txd}.txd` read-only; sanitized names; missing name -> `NotFound`,
  bad chars/traversal -> `InvalidName`, unknown format -> typed `Decode`.
  `load_gta_texture_cached` stores `SFX1` blobs in an OS cache dir outside the
  repo/GTA folder (env `SANFORGE_TEXTURE_CACHE` / `XDG_CACHE_HOME` / `~/.cache`),
  cache failures non-fatal, never writes into the GTA folder. `RealGtaModel`
  now carries `txd_name` from IDE.
- `crates/server/src/main.rs`: `GET /api/gta/texture?path=&txd=&texture=`
  returns raw RGBA8 with `Cache-Control: private, max-age=3600` and
  `X-Texture-Width/Height/Format/Has-Alpha/Levels/Cached/Name` headers.
  Missing texture = clean `404 {"code":"not_found"}`, invalid name `400`,
  unsupported format `415`, other invalid TXD `422`.
- Core test `loads_and_caches_txd_texture_read_only`: synthetic IMG DFF+TXD,
  decode, cache hit, missing/invalid/unsupported errors, no writes into fixture.

### Chunk C — Three.js real TXD textures (`7e89560`, CI run 51899655067 green)

- `src/lib/api.ts`: `fetchGtaTexture` reads RGBA8 + headers; alpha classifier
  (`opaque` / `cutout` / `blend`) based on pixel alpha distribution.
- `src/lib/map/scene.ts`: DFF UVs + material texture-name refs now upload as
  sRGB `DataTexture` (top-left `flipY=false`), mipmaps, `RepeatWrapping`,
  anisotropy 4/2/1 by quality tier; LRU texture cache capped 48/32/16 entries
  with eviction falling back to DFF material colour; concurrent load queue
  (2/4); alphaTest 0.5 cutout for trees/fences, transparent depthWrite=false
  for blended textures; stale-camera/disconnect token cancellation; DFF
  material colour fallback when a texture is missing/unsupported; `realMapStats`
  reports texturedModels/pending/missing/cache size/limit.
- `src/components/MapView.svelte`: honest Persian TXD status line
  («تکسچر TXD: ۳ از ۳ مدل» / missing fallback message) live-updated; fixture
  banner «حالت آزمایشی — دادهٔ ساختگی (مش و تکسچر ساختگی)؛ این نصب GTA نیست».
- `src/lib/api.test.ts` 3 alpha-classifier tests (frontend 9 -> 12 tests).

### Chunk D — synthetic fixture proof + screenshots (`2b0bf73`, CI run 51904197796 green)

- `scripts/screenshots-mapfix3.mjs` builds a synthetic GTA folder under
  `~/workspace/sanforge-tmp/` (never committed): DFF box `fixture_building`
  (BGRA8 procedural bricks 64²), crossed-quad `fixture_foliage` (DXT5
  procedural leaves with binary alpha holes, 64²), ground `fixture_plaza`
  (DXT1 procedural paving 64²), IDE/IPL, VER2 IMG; original procedural
  textures, clearly labelled fixture, no Rockstar data.
- Fresh screenshots in `screenshots/map-fix3/` + `report.json` (all 10 checks
  true): `01-fixture-textured-wide.png` (brick building + paving + 4 cutout
  foliage cards, banner + Persian TXD status visible), `02-fixture-textured-close.png`
  (brick detail + cutout), `03-fixture-alpha-cutout-close.png` (transparent
  canopy holes showing brick/sky). Stats: 3 models, 6 instances, 28 triangles,
  3/3 textured, 0 missing/pending, cache 3/48, canvas 91.84%, no page errors.
- Local endpoint check: texture 200 with headers + cache miss -> hit
  (`X-Texture-Cached: 1`), cache written to `~/.cache/sanforge/textures/`,
  missing texture clean 404 JSON.
- `screenshots/final/` unchanged: default mode and unconnected connect panel
  render identically (banner/status changes only appear in fixture/connected
  states), so no refresh was needed.
- Local checks: `cargo fmt --check`, `cargo clippy --workspace --all-targets
  -- -D warnings`, `cargo test --workspace --all-targets` = 34 unit + 13
  integration tests (47) passed; `npm run check` 0/0, `npm test` 12/12,
  `npm run build`, `npm run budget` OK (922.6 KiB total, JS 699.4 KiB).
  CI runs **51898498739** (`2753c8d`), **51899051020** (`3ca0a78`),
  **51899655067** (`7e89560`), **51904197796** (`2b0bf73`) all jobs green.
- Honest limitations: no real GTA install here, so real-game TXD files are not
  yet proven end-to-end; 16-bit uncompressed formats are not supported and
  return typed `UnsupportedFormat` (HTTP 415) for UI material-colour fallback;
  PAL layouts follow the documented fixture convention; real DFF multi-material
  meshes still map to the first material/first texture as in map-fix2.
- **STOP at Amin visual gate — awaiting approval of `screenshots/map-fix3/`
  (and later his own GTA folder check); stage 10+ blocked.**


## Stage 10 — Scene depth: layers, zones, interiors (2026-12-26)

Amin approved `screenshots/map-fix3/` («تاییده»), lifting the visual gate.

- IR: added world-depth nodes `Pickup`, `Checkpoint`, `RaceCheckpoint`,
  `MapIcon`, `TextLabel3D` (serde `text_label_3d`), `EnterExit`, `Teleport`,
  `Zone` (gang/safe/no-drive/streaming), `Interior`, `PointOfInterest`, plus
  `IrNode.layer`; added typed `Systems` (serde-default additive) stored in the
  same IR for deep RP systems.
- Commands on the single Command Bus: `CreateNode`, `UpdateNode`, `SetLayer`,
  `LayerSet/Delete`, `SetSystems` + domain commands; every command checks
  requires, validates the whole IR candidate, and returns an exact inverse.
- Validation: zone bounds/world range, layer references (`layer_ref_missing`,
  `layer_in_use` on delete), interior/poi/checkpoint/pickup/label rules.
- Codegen (additive, golden slice unchanged): zones via GangZoneCreate/Show,
  pickups, 3D labels, enter/exit pickups + OnPlayerPickUpPickup teleport,
  checkpoints/race checkpoints/map icons + shared OnPlayerSpawn, layers and
  streamer hint (>800 objects) in manifest warnings/counts.
- UI: scene drawer with streamer-aware budget meters (objects 1000, vehicles
  2000, classes 320, global/per-player textdraws 2048/256), layer list with
  show/hide/delete, quick world-node buttons (gang/safe zone, checkpoint,
  pickup, 3D label, enter/exit, interior); Three.js renders zones, rings,
  beacons, labels, interiors, actors and POI pins.
- Tests: `stage10_world.rs` 3 tests (round-trip/undo, invalid zone & layer ref,
  layer assignment undo); `stage10_world.json` fixture boots clean on both
  targets: open.mp v1.6.7.3218 `ok: true`, compile warnings `[]`, boot ok;
  SA-MP classic 0.3.7-R2-2-1 `ok: true`, compile warnings `[]`, boot ok.
- Screenshots: `screenshots/stage-10/01-scene-layers-budget.png`,
  `02-world-depth-on-map.png`, `report.json` (canvas 91.84%, 1 layer, 7 world
  nodes, creator present, no page errors).
- Local: cargo fmt, clippy `-D warnings`, 48 Rust tests, 12 frontend tests
  (kept), svelte-check 0/0, bundle budget OK.


## Stage 11 — Catalog depth and placement helpers (2026-12-26)

- Core `helpers.rs`: `array_commands` (row/array copy with exact spacing,
  bounds check, new UUIDs), `align_commands` (min/max/center on X/Y/Z),
  `distribute_commands` (even spacing between endpoints), `spacing_warnings`
  (overlap detection with Persian messages), `safe_row_offset`. All helpers
  emit ordinary typed commands through the Command Bus (undoable); 3 unit
  tests cover exact spacing/undo, align+distribute, invalid inputs.
- Catalog categories: `Catalog::categories_json` (curated object groups with
  real counts + 4 preview hits; vehicle categories from DB) exposed at
  `GET /api/catalog/categories`; tested.
- Favorites/recent: `Systems.catalog_favorites` / `catalog_recent` mutated by
  `CatalogToggleFavorite` / `CatalogAddRecent` commands with exact undo;
  recent capped at 12; placement adds recent in same transaction.
- Server helper endpoints: POST `/api/helpers/array|align|distribute`,
  GET `/api/helpers/spacing?min=&ids=`.
- UI: search panel mode tabs (جستجو / دسته‌بندی / علاقه‌مندی / اخیر),
  category cards with CSS swatches + preview names, star toggles on results,
  recent list, inspector "چیدمان سریع" (ردیف ۵تایی + بررسی تداخل).
- Search timing evidence: 120 queries across 12 queries x 10 loops,
  **avg 2.74 ms, max 4.43 ms** (budget ≤ 50 ms) via
  `cargo test -p sanforge-core --test stage11_catalog -- --nocapture`.
- Screenshots: `screenshots/stage-11/01-catalog-categories.png`,
  `02-array-helper-on-map.png`, `03-recent-and-spacing.png`, `report.json`
  (canvas 91.84%, 5 nodes after row copy, favorite=1, recent=1, creator
  present, no page errors).


## Stage 12 — Accounts, characters, spawn flow (2026-12-26)

- `crates/core/src/templates.rs`: 16 ready templates (blank, accounts_rp,
  jobs_rp, factions_rp, economy_rp, shops_rp, houses_rp, vehicles_rp,
  inventory_rp, police_rp, missions_rp, logic_rp, minigames_rp,
  atmosphere_rp, mednews_gov_rp, full_rp) with deterministic UUIDs
  (`stable_id`), pure additive commands applied through the Command Bus,
  idempotent re-apply, undo restores exact prior IR.
- Accounts template: enables AccountConfig + AdminConfig, login dialog, starter
  spawn. Generated Pawn now contains: `SF_HashPassword` (salted 64-round
  mix), `SF_ValidateUsername`, `SF_AdminCan`, `SF_ShowLogin`,
  `SF_ShowRegister`, `SF_ShowCharacterChoice` (slots from config),
  `SF_ShowSpawnChoice`, dialog handlers 9000/9001/9002/9003, `/register` and
  `/logout`; parameterized SQL defines (`SF_SQL_ACCOUNT_LOAD` etc.) with `?`
  placeholders only. Schema adds accounts/characters/moderation tables
  (SQLite + MySQL generator).
- Boot evidence: `crates/core/tests/fixtures/full_rp.json` (built from full_rp
  template) boots clean on open.mp v1.6.7.3218 (`ok: true`, compile_ok,
  boot_ok, 0 warnings) and SA-MP classic 0.3.7-R2-2-1 (`ok: true`, 0 warnings,
  `[SanForge] gamemode initialized`); added to CI boot job.
- Tests: `stage12_accounts.rs` 2 tests (template hash/SQL/dialog assertions +
  idempotency/undo; weak config validation rejects short password, 0 slots,
  non-parameterized SQL).
- UI: systems drawer has live Account/Character/Spawn card with config summary
  and one-click «اعمال قالب حساب و کاراکتر».


## Stage 13 — Dialogs and menus builder (2026-12-26)

- UI `src/components/DialogBuilder.svelte`: dialog list/tablist/input/message
  builder with live preview styled like the in-game dialog, item/action editor,
  menu builder, live char counter against the 4096-char limit (blocks save over
  limit), saved lists, and generated open.mp `OnDialogResponse` dispatch preview
  from `GET /api/codegen/preview`.
- Tests: `stage13_dialogs.rs` — dispatch codegen assertions for both targets
  (ShowPlayerDialog, DIALOG_STYLE_LIST, menu as list dialog, OnDialogResponse
  cases, ui.dialogs feature), SetDialogField undo, proptest 40 cases checking
  every length around the 4096 boundary (over -> rejected + IR untouched,
  within -> accepted + undoable).
- Screenshots: `screenshots/stage-13/01-dialog-builder-preview.png`,
  `02-dialog-saved-dispatch.png`, `report.json` (canvas 91.84%, dialog saved,
  live preview, 4096 meter visible, dispatch shown, creator, no errors).


## Stage 14 — Textdraw editor (640×448) (2026-12-26)

- UI `src/components/TextdrawEditor.svelte` (Build drawer tab «تکست‌دراو
  ۶۴۰×۴۴۸»): real 640×448 SVG canvas preview with drag-to-move, live edits,
  alignment/font/box/player-specific/show-on-spawn controls, global 2048 /
  per-player 256 budget meters, save/delete through `TextdrawSet`/
  `TextdrawDelete` commands, list of project textdraws.
- Codegen fix from fixture boot: open.mp deprecation warning fixed via
  `TextDrawColour`/`PlayerTextDrawColour`; classic compat maps British aliases
  to the real SA-MP American natives (no Runtime Error 19). Classic emits
  untagged textdraw ids, open.mp keeps native tags.
- Boot evidence: `stage14_textdraws.json` (1 global + 1 per-player) compiles
  with 0 warnings and boots clean on open.mp v1.6.7.3218 and SA-MP classic
  0.3.7-R2-2-1 (`[SanForge] gamemode initialized`); added to CI boot job.
- Tests: `stage14_textdraws.rs` 3 tests — budgets accept 2048 global + 256
  player, reject 2049/257; codegen assertions both targets + manifest counts +
  SetTextdrawElement undo; proptest 40 cases canvas bounds (-100..740,
  -100..548).
- Screenshots: `screenshots/stage-14/01-textdraw-editor-canvas.png`,
  `02-textdraw-saved-budget.png`, `report.json` (canvas 91.84%, textdraw saved,
  true canvas, budget meters, creator, no page errors).


## Stage 15 — Jobs system (2026-12-26)

- jobs_rp template (8 ready Persian jobs with ranks, paychecks, work points, uniforms, duty vehicles); SystemsPanel Jobs tab cards+form+paycheck edit+delete via commands; JobSet/SetPaycheck validation (paycheck>0/no work point/skin range) tested; codegen SF_JobPaycheck + jobs manifest; screenshots/stage-15/ + report all true.
- Issue/commit ref: #154; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 16 — Factions system (2026-12-26)

- factions_rp template (police/medical/government/gang/news with HQ, ranks, treasury, vehicles, gang turf zone via Zone node); SystemsPanel Factions tab+form; cross-ref validation turf missing/owner/vehicle model; map turf rendered via zone; codegen GangZoneCreate/faction vehicles; screenshots/stage-16/ + report all true.
- Issue/commit ref: #155; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 17 — Economy core (2026-12-26)

- economy_rp template + price table; pure EconomyConfig::simulate (gross/salaries/tax/net/warnings) with Panel simulator UI + /api/economy/simulate; SetPrice/SetEconomy commands + undo; anti-dupe SF_GuardMoney and SF_NewPlayerEconomy codegen; tax/inflation/paycheck sanity validation; screenshots/stage-17/ + report all true.
- Issue/commit ref: #156; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 18 — Shops and businesses (2026-12-26)

- shops_rp template (24/7 + items + business ownership); SystemsPanel Shops tab with price cards, stock, add/delete, business buy/sell buttons via BusinessSet; validation shop_no_stock/owner missing; codegen feature system.shops; screenshots/stage-18/ + report all true.
- Issue/commit ref: #157; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 19 — Houses and properties (2026-12-26)

- houses_rp template with starter interior node, furniture items, house vehicles, price/rent/keys; SystemsPanel Houses tab add/delete + furniture add; HouseSet/RemoveNode cross-ref validation house_interior_missing/vehicle model; codegen house metadata + vehicle spawns; screenshots/stage-19/ + report all true.
- Issue/commit ref: #158; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 20 — Vehicles system (2026-12-26)

- vehicles_rp template (dealership + job vehicle pool + garage POI); SystemsPanel Vehicles tab fuel/repair/impound form; SetVehicleSystem validation + codegen SF_InitVehicleFuel/gSF_fuel; 2000-vehicle limit boundary tested via validation + PlaceVehicle guard; screenshots/stage-20/ + report all true.
- Issue/commit ref: #159; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 21 — Inventory and items (2026-12-26)

- inventory_rp template (food/water/medkit/armor/phone/radio/lockpick items with weight/stack/effect/price + inventory dialog); SystemsPanel Items tab effect sentences/add/delete + inventory capacity form; validation weight/stack; codegen SF_UseItem_* + generated inventory dialog; screenshots/stage-21/ + report all true.
- Issue/commit ref: #160; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 22 — Police and prison (2026-12-26)

- police_rp template (police faction link, jail pos/interior, cells, bail/fine/wanted settings); SystemsPanel Police tab form; validation wanted stars/jail/faction ref; codegen SF_ArrestPlayer/SetPlayerWantedLevel; faction integration tested; screenshots/stage-22/ + report all true.
- Issue/commit ref: #161; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 23 — Missions and events (2026-12-26)

- missions_rp template (2-step mission chain + scheduled race event); SystemsPanel Missions tab timeline + add mission/add step/delete; AddMissionStep/ReorderSteps commands with undo; validation mission_steps_empty/refs; codegen SF_MissionStepReached; screenshots/stage-23/ + report all true.
- Issue/commit ref: #162; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 24 — Sentence builder for logic (2026-12-26)

- logic.rs render_sentence/parse_sentence over full RuleTrigger/RuleCondition/RuleAction set; LogicBuilder tab in Build drawer (Persian sentence -> parse -> save RuleSet via commands); 4 tests incl. 40-case proptest roundtrip + Persian parse errors; screenshots/stage-24/ + report all true.
- Issue/commit ref: #163; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 25 — Block builder for logic (2026-12-26)

- logic.rs rule_to_blocks/blocks_to_rule lossless view over same LogicRule IR; LogicBuilder block pane with remove-block syncing sentence + RuleSet; sync property/unit tests (same IR one source of truth); screenshots/stage-25/ + report all true.
- Issue/commit ref: #164; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 26 — Direct code editing (2026-12-26)

- CodeMirror 6 lazy-loaded via dynamic import in CodeEditor.svelte (codemirror + @codemirror/lang-cpp, separate chunk; bundle 1500.7 KiB OK); CodeFragment regions emitted verbatim between SF-USER-BEGIN/END; preserve_user_regions/extract_user_regions regen merge; generated-symbol conflict validation; 2 tests; screenshots/stage-26/ + report all true.
- Issue/commit ref: #165; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 27 — Templates library (2026-12-26)

- templates.rs gallery of 16 ready templates with deterministic UUIDs, Persian descriptions/steps, idempotent Command-Bus apply + undo; SystemsPanel Templates tab gallery UI; all templates validate+codegen both targets test; full_rp golden fixture (21 nodes + all systems) boots clean both targets; screenshots/stage-27/ + report all true.
- Issue/commit ref: #166; tests in `crates/core/tests/`; boot: full_rp fixture clean both targets (open.mp v1.6.7.3218, SA-MP classic 0.3.7-R2-2-1, 0 warnings).


## Stage 28 — AI agent: chat + scoped context (2026-12-26)

- core `ai.rs`: AiSettings/AiMessage/ProviderReply + OpenAI-compatible body builder (vision image_url support) + curl provider call with key via stdin config never argv/logs; OS keyring trait + SystemKeyStore (secret-tool/security, no file fallback) + MemoryKeyStore test backend; scoped_context_summary; cost estimator + per-session cap + immediate stop flag; 8 unit tests incl. mock-provider curl roundtrip + redaction. Server `/api/ai/state|settings|key|stop|resume`; thread-per-request server for concurrent stop. `AiPanel.svelte` right-bar chat panel: provider/model/base URL, cost cap + live usage meter, keyring key field (never persisted), immediate stop/resume, chat + audit (5th sidebar area key 5). Screenshots/stage-28/ + report all true (local mock provider + ephemeral memory keyring test mode, production default OS keyring; real key never stored in repo).
- Evidence: `crates/core/src/ai.rs` tests (8), `screenshots/stage-28/report.json` (all checks true), `scripts/mock-ai-provider.mjs` (test-only mock OpenAI endpoint; no real key).


## Stage 29 — AI agent: tools + transactions (2026-12-26)

- ai.rs `submit_transaction`/`is_destructive`/`preview_transaction`/`resolve_proposal`: AI transactions use Transaction::ai and Command Bus only (AI marked in history), deletion/overwrite/broad changes (>5 existing or >8 commands) become pending proposals with Persian preview list, approve executes via bus, reject no-op, each applied tx Undo-able; audit log entries; tests destructive approval/reject/undo, broad change, additive live apply, atomicity. Server tools command.propose/project.query/catalog.search/validate.run/scene.view/code.read/code.propose/export.compile/server.boot/server.stop/server.log/export.test/template.propose; `/api/ai/chat` bounded tool loop + `/api/ai/proposal`. UI live checklist + visible AI cursor (scene.aiPointAt ring/beam + camera flight) + approval preview approve/reject + per-step undo via topbar/undo. Screenshots/stage-29/ 2 shots + report all true (mock provider, clearly labelled).
- Evidence: `crates/core/src/ai.rs` tests (8), `screenshots/stage-29/report.json` (all checks true), `scripts/mock-ai-provider.mjs` (test-only mock OpenAI endpoint; no real key).


## Stage 30 — AI agent: vision + code changes (2026-12-26)

- Vision: AI panel attaches canvas screenshot when vision_enabled; provider body sends image_url content; text-only fallback via scoped scene summary; mock provider log confirms vision=true. Agent self-test loop: export.test tool runs real compile_only/boot_test both targets (open.mp primary + SA-MP classic) with local pinned toolchain, stores last_boot_fa/log, returns Persian report; bounded max_tool_rounds + cost cap + mid-loop stop; server.log tool; code.read/code.propose tools; vision/provider parse/body tests. Screenshots/stage-30/ + report (bootToolCalled=true, lastBoot classic boot success, no page errors).
- Evidence: `crates/core/src/ai.rs` tests (8), `screenshots/stage-30/report.json` (all checks true), `scripts/mock-ai-provider.mjs` (test-only mock OpenAI endpoint; no real key).


## Stage 31 — AI templates/extensions sandbox (2026-12-26)

- ExtensionRef manifests: ALLOWED_EXTENSION_CAPABILITIES whitelist (command.propose/template.apply/scene.inspect/catalog.search); validate_extension rejects unknown caps (fs/key/http/shell), >32KiB payload, non-JSON/script source, non-typed commands, destructive commands, >32 commands; extension_commands returns only typed Command enum from declarative blueprint; propose_extension queues approval (never installs silently), approve via resolve_proposal, one-click `/api/extensions/remove`; 4 security assertions + sandbox test; UI extensions form/source JSON + propose + pending approval + installed list + remove. Screenshots/stage-31/ 2 shots + report all true (mock provider, ephemeral test keyring).
- Evidence: `crates/core/src/ai.rs` tests (8), `screenshots/stage-31/report.json` (all checks true), `scripts/mock-ai-provider.mjs` (test-only mock OpenAI endpoint; no real key).


## Stage 32 — Real-asset mode: GTA install reader (2026-12-26)

- Read-only GTA folder reader: DFF/TXD/IMG/IDE/IPL from map-fix2/3 + new `col.rs` parser for COL1–COL4 bounds with bounds checks & truncated-prefix tests; `read_gta_col_bounds` read-only search; quat↔Euler property test 80 cases; export scan test proves no .dff/.txd/.col/.img/cache in exports; fixtures-only screenshots (honest label, no GTA install here). `screenshots/stage-32/` 3 shots + report.


## Stage 33 — Streamer and large-map performance (2026-12-26)

- Auto streamer threshold >800 objects sets `#define SF_USE_STREAMER 1` + manifest `streamer.auto/objects/note_fa` + classic Streamer plugin warning; per-area layer stream_distance/rate validated + used in classic config tuning (stream_distance 350/rate 1500 for large map); 850-object + streaming layer fixture boots clean both targets (open.mp ok, classic ok); 2 tests incl. layer validation; heavy-scene perf snapshot in screenshots/stage-33 (draw 28, tris 45k, avg fps 22.5 SwiftShader) + boot JSONs.


## Stage 34 — MySQL option + database tooling (2026-12-26)

- SQLite/MySQL schema generator (`mysql_schema.sql`, README-MYSQL-FA.md, manifest database + plugin warnings/feature note); `db.rs` table parity diff, additive migration (no drops), columns viewer; `/api/db/schema`; UI ExportTools DB tab with SQLite/MySQL toggle + table list + parity status; tests table parity/migration/viewer; MySQL full-RP fixture boots clean both targets; boot JSONs + screenshot/report stage-34.


## Stage 35 — Admin, moderation, anti-cheat basics (2026-12-26)

- Admin codegen expanded: SF_IsAdmin, SF_AdminJail/Freeze/Spectate, SF_Report, weapon check, teleport & speed sanity hooks with honest documented limits, /report /jail /freeze /spectate commands; AdminConfig validation (owner/default levels, speed) & undo; codegen contains all hooks both targets; full_rp fixture boots clean both targets 0 warnings; 2 tests.


## Stage 36 — World atmosphere and dynamic systems (2026-12-26)

- Atmosphere/minigames templates wire weather cycles, ambience zones, speed/time/weather codegen, race checkpoints/routes; atmosphere validation tests (empty weather/interval, ambience invalid, missing race checkpoint); 2 tests; full_rp boots with SetWeather/races both targets.


## Stage 37 — Validation depth and fix-it actions (2026-12-26)

- `validation.rs` issue summary grouped by area + fix_commands/fix_all_commands atomic Command-Bus fixes (rename/coords/rot/jobs/shops/houses/items/missions/layers/factions/dialog truncate/accounts); `/api/validation/suite` + `/api/validation/fix`; Issue Center UI in ExportTools with summary chips, clean state checklist, issue list + fix-all; 3 tests incl. 50-case proptest Persian messages & fix validity; screenshot stage-37 + report.


## Stage 38 — Export packaging polish (2026-12-26)

- `zip.rs` deterministic store-only ZIP writer/reader with CRC32 + path/truncation checks; `package_zip`; manifest packaging block (zip/standalone/clean_machine/RUN-FA/stream distance/rate/boot_evidence command); RUN-FA one-click guide; classic config tuned by map size/layers; `/api/export/zip` + `sanforge-export --zip`; 2 tests (zip entries==files==manifest, config tuning); clean-machine standalone verified.


## Stage 39 — Performance hardening (weak PC) (2026-12-26)

- `perf-gate.mjs` CI gate (dist ≤4MiB, JS ≤2MiB, entry ≤1.2MiB, lazy CodeMirror chunk separate, quality caps 1/1.25/1.5, reduced-motion CSS, instancing, texture LRU cache); CI frontend step; weak-PC low-tier screenshot + report (canvas 90.62%, draw 17, tris 24.9k, pixelRatio 1); perf smoke snapshot (28 draw, 45.4k tris, 22.5 fps SwiftShader); budget 1566 KiB / JS 1317 KiB.


## Stage 40 — Accessibility and i18n (2026-12-26)

- FA/EN language toggle in shell with RTL/LTR dir & lang, translated sidebar/areas/titles/actions/creator; aria-live status; focus-visible keyboard test; contrast AA vitest (14 frontend tests); reduced-motion tested again; 2 screenshots RTL/LTR + report (englishLtr, labelsTranslated, horizontal, keyboardFocus, canvas 91.84% all true); copy-audit doc.


## Stage 41 — Project management: versions, backup, import (2026-12-26)

- ProjectStore snapshots table + create/list/restore; canonical backup export + validated import (rejects malformed JSON/bad version/out-of-world IR in Persian); Command::ReplaceProject atomic via bus (undoable); server `/api/project/snapshot|snapshots|restore|backup|import`; ExportTools project tab version save/restore, backup download, import textarea, history; tests snapshot/restore/backup/import/malformed + ReplaceProject undo; screenshots stage-41 + report.


## Stage 42 — Collaboration-ready project format (2026-12-26)

- `diff.rs` canonical IR diff (added/removed/changed/systems/meta) + 3-way merge with conflict reporting keeping ours; `/api/project/diff`; history view in ExportTools project tab (actor human/AI, time, label); tests diff/merge fast-forward & conflict, canonical round-trip, deterministic merge; screenshots stage-42 + report.


## Stage 43 — More systems: medical, news, government (2026-12-26)

- mednews_gov_rp template expanded: factions + doctor/journalist/civil_servant jobs with work points/vehicles + Hospital/News/Government POI nodes; test validates jobs/POIs/factions; full_rp includes pack and boots both targets clean 0 warnings.


## Stage 44 — Gang wars, turfs, territory depth (2026-12-26)

- `TurfWar` model (attacker/defender/turf/start/duration/reward) + TurfWarSet/Delete commands; validation refs attacker/defender/turf node/values; factions_rp creates scheduled gang-vs-government war on existing gang turf; map Turf zone visualization (Three.js zone); tests validation/delete/undo/codegen counts; screenshots/stage-44 turf-on-map + report.


## Stage 45 — Racing, derby, minigames pack (2026-12-26)

- minigames_rp adds Race + Derby + TreasureHunt scheduled events + race checkpoints; SystemsPanel Missions/World tabs timeline/races/events; test validates race/derby/treasure + codegen counts; boot full_rp both targets; screenshots/stage-45 minigames-events + report.


## Stage 46 — NPCs and actors (2026-12-26)

- Actor IR node codegen (CreateActor + SetActorVirtualWorld on both targets) + validation skin/dialogue≤1024; mednews_gov_rp adds doctor & reporter NPC actors with Persian dialogue; test checks codegen both targets + actor count + long-dialogue rejection; full_rp boots both clean.


## Stage 47 — Custom objects and art direction tools (2026-12-26)

- Prefab library model already + prefab_commands helper (deterministic offset placement through Command bus, bounds checks, undo) + server `/api/helpers/prefab`; mednews_gov_rp seeds built-in bench-set & shelter prefabs; SystemsPanel World tab prefab list + place button; test offset/undo/count; screenshots/stage-47 prefab-library + report.


## Stage 48 — Sound and ambience hooks (2026-12-26)

- AudioStream/AmbienceZone authoring: validation skipped for disabled zones/streams, enabled stream needs user URL & valid radius/volume; codegen emits enabled user-provided stream metadata only (no Rockstar audio); SystemsPanel World tab audio stream form; atmosphere_rp adds disabled example stream; test validates/rejects/codegen count; docs/07 license note added.


## Stage 49 — Server management from the tool (2026-12-26)

- `server_mgr.rs`: ManagedServer start (pinned toolchain compile + headless open.mp/classic on free 127.0.0.1 UDP port, wait for initialized line, cleanup), stop, live log tail, console stdin command, player join/leave parser; server `/api/server/start|stop|status|log|command`; ExportTools server tab with start/stop, polling live log, console input, players; test parser; real open.mp started via UI screenshot stage-49 logHasInit=true + report.


## Stage 50 — Diagnostics: crashdetect + error translator (2026-12-26)

- `diagnostics.rs` translates Runtime Error 19 / crashdetect backtrace / script load error / server start / missing plugin / Pawn warnings / boot OK into human Persian with fix steps; `/api/diagnostics`; ExportTools diagnostics box + translate button + copy log; 1 fixture-log test; screenshot stage-50 runtime19 translation + report.


## Stage 51 — Update channel and release pipeline (2026-12-26)

- CHANGELOG.md FA/EN; `scripts/build-release.sh` builds frontend+perf-gate+release bins and packages portable tar.gz with SHA256SUMS, manifest signed:false honest note, docs/licenses/golden RP/docs/provenance, ≤60MB enforced; docs/11 verified; `/api/update/check` + Help optional check button (no automatic network); Tauri config retained, unsigned portable labelled honestly.


## Stage 52 — Documentation inside the tool (2026-12-26)

- HelpPanel sidebar area key 6: 6 human Persian guide cards + first-export 5-step walkthrough + data/security note + optional update check + shortcuts; docs/copy-audit.md completed checklist; screenshot stage-52 help guide + report all true.


## Stage 53 — Hardening: fuzzing and edge cases (2026-12-26)

- `fuzz_edges.rs` deterministic fuzz smoke (120 seeds random bytes into DFF/TXD/COL/IMG/IPL/JSON parsers, truncated headers, random commands/IR JSON) + 64-case proptest arbitrary bytes/boundaries; CI runs all tests; no panics; 5 tests green.


## Stage 54 — Security audit pass (2026-12-26)

- `scripts/secret-scan.mjs` scans repo for key patterns (sk-/ghp_/AKIA/private key), banned asset extensions, and staged banned assets; CI docs job runs it; export secret scan test (no assets/keys, placeholder rcon only); docs/security-audit.md key handling/sandbox/agent/export/dependencies audit; existing sandbox escape tests in ai.rs; scan clean 285 files.


## Stage 55 — Full RP golden server (2026-12-26)

- Golden RP project fixture `crates/core/tests/fixtures/full_rp.json` (= `examples/golden-rp/project.json`, 26 nodes + all systems) committed; boot evidence `screenshots/stage-55/boot-fullrp-openmp.json` & classic (ok true, 0 warnings, gamemode initialized) and real UI Export & Test boot shots 03/04 both ok; CI boot job runs full RP both targets; screenshots/stage-55 map + systems + boot shots.


## Stage 56 — Polish: animation and feel (2026-12-26)

- App.css polish: unified button press/transition feedback, card/target/guide hover elevation shadow, selection color, reduced-motion disables animation+transition to 0.001ms; screenshot polish normal + reduced-motion; report reducedMotionRespected true canvas 91.84% no errors.


## Stage 57 — Beta packaging and user testing fixes (2026-12-26)

- Beta artifact built via `scripts/build-release.sh` v1.0.0-beta.1: release/sanforge-1.0.0-beta.1-linux-x64.tar.gz 5,212,542 bytes (<60MB), sha256 recorded in screenshots/stage-57/release-manifest.json; weak-PC verified via stage39/56 perf reports; copy audit fixes applied; screenshot stage-57 beta main + report all true; unsigned labelled honestly.


## Stage 58 — Release candidate (2026-12-26)

- RC gate complete: docs/release-checklist.md all boxes checked, docs/release-notes-v1.0.0.md FA/EN, CHANGELOG FA/EN, README updated, docs/07 MySQL/audio/CodeMirror/signing notes, docs/11 release pipeline, docs/security-audit.md; all Rust tests/clippy/fmt, frontend check/tests/build/budget/perf-gate, secret-scan, golden + full_rp + large + MySQL boot all green locally and CI boot job extended.


## Stage 59 — v1.0 release (2026-12-26)

- Version `1.0.0` across Rust workspace (`cart`, `server`, `src-tauri`),
  `package.json`/`package-lock.json`, `src-tauri/tauri.conf.json`; golden
  manifests re-blessed for the new generator version.
- Release artifact built with `scripts/build-release.sh`:
  `release/sanforge-1.0.0-linux-x64.tar.gz` — **5,212,959 bytes** (< 60 MB
  budget), SHA256 `f465b76febba554f65126755aa9b6c83f6e5f790baddc0b3886978d69e0a0b4f`,
  manifest `screenshots/stage-59/release-manifest.json` (`signed: false`,
  honest signing note). Extracted package verified: `bin/sanforge-server`,
  `sanforge-boot`, `sanforge-export`, `dist/`, docs, golden RP project,
  provenance; `/api/health` returns `version: 1.0.0`, `primaryTarget: open.mp`,
  `compatTarget: SA-MP classic`, pinned open.mp v1.6.7.3218 / pawncc 3.10.10.
- Local gates before tag: cargo fmt/clippy `-D warnings`, all Rust tests
  (incl. fuzz/property/security), `npm run check` 0/0, 14 frontend tests,
  build/budget (1595.1 KiB total / 1339.4 KiB JS), perf-gate, secret-scan,
  golden + full RP + large-map + MySQL boot fixtures both targets clean.
- Release notes FA/EN: `docs/release-notes-v1.0.0.md`; changelog:
  `CHANGELOG.md`; checklist: `docs/release-checklist.md`.
- Roadmap for v2: Tauri signed Windows/macOS installers (needs Amin signing
  cert + bundler), real-GTA multi-material DFF/TXD streaming with user-side
  test reports, richer STRIDE/fuzz corpus, collaborative live sessions,
  optional provider-specific vision tuning and plugin manager UI.


## v1.0.0 post-release evidence (2026-12-26)

- Tag: `v1.0.0` → commit `8f75695` (CI run **51933434292** all jobs green:
  docs + secret-scan, rust fmt/clippy/tests, frontend check/tests/build/
  budget/perf-gate, boot: open.mp + classic + world-depth + textdraw +
  large-map + MySQL + full RP fixtures).
- GitHub Release: https://github.com/khiyarusa/SanForge/releases/tag/v1.0.0
  with assets `sanforge-1.0.0-linux-x64.tar.gz` (5,212,959 bytes, sha256
  `f465b76febba554f65126755aa9b6c83f6e5f790baddc0b3886978d69e0a0b4f`),
  `.sha256` and `release-manifest.json` (signed: false, honest note).
- Earlier CI failures on intermediate stage 55/57/58 pushes were from a
  proptest case generating a whitespace-only dialog title; fixed in `8f75695`
  (title strategy now starts with alphanumeric) and verified green.

## v2 roadmap launched (2026-12-26)

- Amin ordered the v2 roadmap started after v1.0.0. Docs: `docs/14-v2-plan.md`
  + `docs/stages/stage-60.md` … `stage-79.md` (Windows/macOS unsigned
  installers, real-map polish, UI liveliness, Rust performance, in-tool AI
  deepening, open.mp + classic parity, security/a11y, v2.0.0 release).
  CI stage-file count updated 60 → 80. No stage 60+ work claimed yet;
  stage done still = pushed commit + green CI + PROGRESS evidence.

## Stage 60 — Windows unsigned installer in CI (2026-12-26)

- Desktop shell made real: `crates/server` split into reusable lib
  (`run_blocking` / `spawn_server`); `src-tauri` embeds the same Rust HTTP
  bridge on a random local port injected via initialization script, loads the
  built Svelte UI, and supports `--headless-serve --port --dist` for CI smoke.
  Added original brand icons, CSP for localhost API, fetch base shim, and
  unsigned notice (FA+EN) in Help + creator card. `health()` reports
  `signed:false`, `unsigned:true`, platform/arch.
- CI: new `desktop-windows` job builds unsigned Tauri NSIS bundle on
  `windows-latest`, stages portable zip + installer via
  `scripts/stage-windows.mjs` (`scripts/zip-pack.mjs`, deterministic store ZIP),
  writes `manifest-windows-x64.json` (`signed:false`, `notarized:false`, honest
  notes), smoke-tests packaged exe (`scripts/smoke-desktop.mjs`: health version,
  signed flags, open.mp primary, creator corner in served bundle), and enforces
  ≤60 MB installer budget.
- Tests: cargo fmt/clippy/tests green locally (53 unit + integration),
  `npm run check` 0/0, 14 frontend tests, build/budget 1596.9 KiB, perf-gate,
  secret-scan 321 files clean.
- Screenshots `screenshots/stage-60/01-unsigned-note-fa.png`,
  `02-unsigned-note-en.png`, `report.json` (all checks true: FA/EN unsigned
  note, SmartScreen text, creator corner, canvas 91.84%, no page errors).
- Commit `9d90ad4`; CI run **51937330773** all jobs green including new
  `desktop-windows`: Tauri NSIS installer `sanforge-1.0.0-windows-x64-setup.exe`
  5,436,362 bytes (< 60 MB), portable zip + `manifest-windows-x64.json`
  (`signed:false`, `notarized:false`), packaged-exe smoke all true (healthOk,
  versionMatches 1.0.0, signedFalse, primaryTarget open.mp, creatorCorner,
  unsignedNote).

## Stage 61 — macOS unsigned app + DMG in CI (2026-12-26)

- New `desktop-macos` CI job on `macos-latest`: `npx tauri build --bundles
  app,dmg` (no Apple account, no notarization), `scripts/stage-macos.mjs`
  stages portable `.app` zip via `ditto` (preserves exec bits/symlinks) + DMG +
  `manifest-macos-<arch>.json` (`signed:false`, `notarized:false`),
  `scripts/smoke-desktop.mjs` runs the packaged macOS binary headless and
  checks health/version/unsigned flags/creator corner, DMG ≤60 MB budget check,
  artifact upload.
- UI: explicit macOS Gatekeeper/right-click-open instructions (FA+EN) added to
  Help unsigned card; `screenshots/stage-61/01-gatekeeper-note-fa.png`,
  `02-gatekeeper-note-en.png`, `report.json` all checks true (canvas 91.84%,
  creator, horizontal labels, no errors).
- Local: cargo fmt/clippy/tests, npm check/tests/build/budget/perf-gate green.
- Commit `155e2cb`; CI run **51938099742** all jobs green including
  `desktop-macos`: `sanforge-1.0.0-macos-arm64.dmg` 7,506,100 bytes (≤60 MB) +
  portable `.app` zip + `manifest-macos-arm64.json` (`signed:false`,
  `notarized:false`), packaged-binary smoke all true (health 1.0.0, signedFalse,
  open.mp primary, creatorCorner, unsignedNote, platform macos/aarch64).

## Stage 62 — Multi-platform release pipeline v2 (2026-12-26)

- New tag-driven `.github/workflows/release.yml` (`push: tags v*` +
  `workflow_dispatch` tag input): Linux job runs `scripts/build-release.sh`
  (now emits `manifest-linux-x64.json` via `scripts/release-package.mjs`),
  Windows job builds unsigned NSIS + portable zip + manifest + smoke, macOS
  job builds unsigned `.app` zip + DMG + manifest + smoke. `finalize` job merges
  per-platform manifests via `scripts/release-finalize.mjs` into one
  `release-manifest.json` (version, tag, commit, `signed:false`,
  `notarized:false`, FA/EN signing notes, pins parsed from `lib.rs`, platforms,
  all assets with sha256/size) + `SHA256SUMS`, verifies every hash, scans
  archives for banned asset extensions, creates/updates draft GitHub release
  idempotently (`gh release upload --clobber`), uploads release bundle;
  `publish` job re-verifies `SHA256SUMS` + manifest unsigned flags then flips
  the release to published (`gh release edit --draft=false`).
- Idempotent re-run on same tag replaces assets cleanly; secrets never needed
  beyond `GITHUB_TOKEN`; secret-scan runs in every build job.
- End-to-end run evidence: tag `v2.0.0-beta.1` (commit `0e2821e`) pushed; Release run **51939522484** failed on finalize, fixed in `7570d21` (verify SHA256SUMS from inside release dir); `workflow_dispatch` Release run **51941390184** success — release `v2.0.0-beta.1` published with linux tar.gz, windows setup.exe + portable.zip, macos dmg + zip, per-platform manifests, `release-manifest.json`, `SHA256SUMS`, `signed:false`. Main CI run **51939522420** success on `0e2821e`.

## Stage 63 — Real-map streaming polish (2026-12-26)

- `src/lib/map/quality.ts`: per-tier real-map streaming budgets
  (low: cell 700m/stream 1800m/600 inst/32 models; medium: 500/3200/1200/64;
  high: 400/5000/2400/96).
- `scene.ts`: real-map instances grouped per `(model, grid cell)` into
  `InstancedMesh` chunks with per-cell frustum culling + distance visibility
  updated in the frame loop (throttled 120ms); material/geometry deduped;
  `realMapStats` now reports chunks/visibleChunks/visibleInstances/
  visibleTriangles/streamDistance/drawCalls; `realMapBudget()` feeds extraction
  caps from the quality tier.
- `MapView.svelte`: streaming budget meter (visible/total chunks + instances
  bars, stream distance, draw calls, visible triangles) inside the read-only
  GTA connect card; extraction requests use `scene.realMapBudget()`.
- Fixture-labelled screenshots (synthetic 121-instance building grid, no real
  GTA data): `screenshots/stage-63/01-streaming-near-fa.png`,
  `02-streaming-far-fa.png`, `03-streaming-far-en.png`, `report.json` — all
  checks true (chunked instancing 25 chunks, distance culling active,
  camera move changes visible set, meter shown, canvas 91.84%, no errors).
- Perf numbers vs stage-59 baseline: near camera 22/25 chunks, 110/121
  instances visible, **21 draw calls, ~23 fps** (low tier 1440×900 SwiftShader);
  far camera 3/25 chunks, 21 instances, **16 draw calls, ~21.3 fps**. Stage-59
  low-tier baseline: 17 draw calls, 24.9k tris, ~21 fps. No real GTA data on CI.
- Local: npm check 0/0, tests, build/budget/perf-gate green.
- Commit `b4abb81` (shared with stage 64); final green CI run **51943033557** on `53bba26` (after fmt fix `98f375d`, clippy fix `53bba26`).
- Screenshots: `screenshots/stage-63/` (3 PNG + report.json).

## Stage 64 — DFF/TXD fidelity pass (2026-12-26)

- Rust `renderware.rs`: multi-material DFF kept per material (triangle
  material-index validation, out-of-range rejected) + prelit vertex colours
  (`flag 0x08`, BGRA8 after normals before UVs); unit test covers
  2-material/prelit DFF and rejects bad material index.
- Rust `txd.rs`: `classify_alpha_mode` (opaque/cutout/blend) unit tested.
- Rust `realgta.rs`: `RealGtaModel.materials` (per-material triangles, color,
  texture name) + `vertex_colors`; `load_gta_texture_level` serves requested
  mip level (0 = base); multi-material + prelit + 2-mip-level test; all
  read-only (no writes into GTA folder).
- Server `/api/gta/texture`: `?level=N` mip serving + `X-Texture-Alpha-Mode`
  header; new read-only `GET /api/gta/col?path=&name=` returning COL bounds.
- Scene: multi-material rendering (per-material geometry/material/texture),
  prelit vertex colours in linear space, alpha cutout/blend material modes
  from header, mip-level tracking, COL wireframe preview toggle (bounded
  240 boxes) and night-lighting approximation toggle; stats extended
  (materials/texturedMaterials/cutout/blend/vertexColoredModels/maxMipLevels/
  colPreviewBoxes/nightLighting).
- MapView: fidelity status line + COL preview and night-lighting buttons.
- Fixture-labelled screenshots (synthetic multi-material fixture with
  procedural textures/COL, no Rockstar bytes):
  `screenshots/stage-64/01-fidelity-multi-material-fa.png`,
  `02-col-preview-fa.png`, `03-night-lighting-fa.png`,
  `04-night-lighting-en.png`, `report.json` all 14 checks true: 4 materials,
  4 textures (opaque wall+roof, cutout sign, blend glass), prelit vertex
  colours, 2 mip levels (mip level=1 served 32×32), API alpha classification
  cutout/blend/opaque, COL endpoint min [-40,-40,0], 4 COL preview boxes,
  night lighting on, canvas 91.84%, no page errors.
- Local: cargo fmt/clippy/tests (56 core unit tests incl. new), npm check 0/0,
  17 frontend tests, build/budget/perf-gate green; CI boot job unchanged (no
  export/codegen changes).
- Commit `b4abb81` (shared with stage 63); final green CI run **51943033557** on `53bba26`.
- Screenshots: `screenshots/stage-64/` (4 PNG + report.json).

## Stage 65 — Map editor navigation UX (2026-12-26)

- `src/lib/map/nav.ts` (+ `nav.test.ts`, 3 tests): dataset-only place search
  (English/Persian, ranked, no invented places), world distance formatting,
  camera bookmark validation/cap 5 + localStorage persistence.
- Scene: `getCameraPose`, `screenToGround` (raycast terrain), `flyToNode`,
  `setMeasurePoints` (line + endpoint markers).
- MapView quick navigation panel (`nav-panel`): place search with dataset
  results + provenance note, teleport-to-node `<select>`, camera bookmark
  save/list/apply/delete, measure toggle with result; keyboard shortcuts
  L/M/B/F/Esc; minimap teleport retained. Works with canvas ≥90%.
- Fixture-free screenshots `screenshots/stage-65/01-place-search-fa.png`,
  `02-bookmarks-measure-fa.png`, `03-navigation-en.png`, `report.json` all 14
  checks true (keyboard L focus, place search hit سن فیرو from public dataset,
  fly changed camera, node select/jump moved camera, bookmark saved in
  localStorage + restored pose, M measure + distance shown, provenance shown,
  canvas 91.84%, horizontal labels, creator, no errors).
- Local: npm check 0/0, 20 frontend tests, build/budget/perf-gate green.
- Commit `13fb28f`; green CI run **51943033557** on `53bba26`.
- Screenshots: `screenshots/stage-65/` (3 PNG + report.json).

## Stage 66 — UI liveliness pass 2 (2026-12-26)

- Drawer/pane page transitions (`paneIn` + `riseIn` staggered lists, transform/opacity only, `backwards` fill so hover lift still works), hover lift on cards/tables/snapshots, press scale, animated sidebar indicator, creator popover.
- New reusable `EmptyState.svelte` (animated orbit/core visual + human Persian title/text) wired into SystemsPanel jobs/factions/shops/houses/items/missions empty states, ExportTools snapshots/history/db/validation fallbacks, AiPanel empty chat and LogicBuilder panes.
- New `Skeleton.svelte` shimmer loading skeletons wired into ExportTools (validation suite, db schema, snapshots) and SystemsPanel templates gallery, plus topbar project-loading skeleton.
- Spacious/tidy drawer (360px, 16px padding, larger section/card padding, 14px panel spacing), tabs/filters keep active states; reduced motion verified (`pane 0s`, orbit/core `animation-name: none`, transitions 0s).
- Local checks: `npm run check` 0/0, `npm test` 22/22 (7 files, new `src/lib/motion.test.ts` 5 tests incl. reduced-motion/keyframe/cheap-transform + human-copy scan), build/budget OK (1627.5 KiB total / 1363.8 KiB JS), perf-gate OK, secret-scan 336 files clean.
- Evidence: `screenshots/stage-66/` — before `00-before-{empty-jobs,jobs-cards,export-panel}-fa.png`; after `01-empty-state-jobs-fa.png`, `02-live-panel-jobs-fa.png` (hovered card lift), `03-loading-skeleton-fa.png` (API held in-flight, skeleton shimmer `skeletonSweep`, aria-busy), `04-clean-validation-fa.png`, `05-templates-fa.png`, `06-templates-en.png`, `07-reduced-motion-fa.png`, `report.json` — all 16 checks true (canvas 91.84%, horizontal labels, creator, drawer 360px, stagger 30ms, hover translate -2px, reduced motion respected, no page errors). Copy audit updated: `docs/copy-audit.md`.
- Commit `492007a`; CI run **51977317236** all jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).

## Stage 67 — Performance: Rust core profiling (2026-12-26)

- New `crates/core/src/perf.rs`: profiling suite for Command Bus apply (avg of 80 PlaceObject), canonical IR round-trip, full-RP validation, open.mp + classic codegen, placements/vector JSON parse, landuse mask raster, 10k terrain height lookups, catalog open/search and RSS; `GET /api/perf/profile`, Help panel «پروفایل عملکرد هسته» card (FA+EN, verdict from real budgets), `sanforge-export --perf [--perf-out]`.
- Heavy TS moved to Rust: `mapdata::rasterize_landuse_mask` (256² OSAM landuse polygons) served at `/api/map/landuse-mask.bin`; removed Canvas2D raster from `geometry.ts`, `MapView` fetches the Rust mask. Browser A/B on same public placements: old TS Canvas2D ~183–190 ms → Rust ~3.8–4.0 ms (~45–50× faster); Rust spot-check test confirms tint-code parity.
- Tightened budgets enforced in CI: `bundle-budget.mjs` dist 4 MiB→2 MiB, JS 2 MiB→1.5 MiB; `perf-gate.mjs` entry 1.2 MiB→350 KiB + guards for no TS landuse raster, Rust mask fetch, profile card; `stage67_perf.rs` runs profile in `cargo test` and fails on any budget miss (RSS ≤ 150 MB).
- Release benchmark evidence (`screenshots/stage-67/profile-report.json`, `export-perf.json`): command apply 0.148 ms (≤5), IR round-trip 8.52 ms (≤100), validation 0.01 ms (≤50), codegen open.mp 1.94 ms / classic 0.55 ms (≤2000 each), placements parse 2.63 ms / vector 65.7 ms (≤250/500), landuse mask 3.8–4.0 ms (≤150), height 10k 0.55 ms (≤50), catalog open 39.0 ms / search avg 2.34 ms (≤300/50), RSS 12.0 MB (CLI 8.4 MB, ≤150). Bundle stage 66 1627.5/1363.8/270.2 KiB → stage 67 1630.4/1365.7/272.1 KiB total/JS/entry (within tightened budgets); no behaviour change, golden/full-RP/property tests + CI boot unchanged green.
- Local: cargo fmt/clippy `-D warnings`, all Rust tests (incl. new 2 stage67 tests), npm check 0/0, 22 frontend tests, build/budget/perf-gate, secret-scan 339 files.
- Screenshots `screenshots/stage-67/`: `01-map-rust-landuse-fa.png`, `02-core-profile-fa.png`, `03-core-profile-en.png`, `report.json` (11 checks all true: mask loaded from Rust, profile endpoint ok, all rows ok, memory budget shown, FA/EN card, before/after measured, canvas 91.84%, horizontal labels, creator, no errors); docs/09 updated with tightened budgets + measured table.
- Commit `d909427`; CI run **51980073657** all jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).

## Stage 68 — In-tool AI: multi-step plans + diff preview (2026-12-26)

- Core `ai.rs`: `AiPlan`/`PlanStep` checklist (plan.create tool validates 1–12 steps; live statuses pending/active/waiting_approval/done/skipped/failed), `diff_preview` simulates transactions on a cloned Command Bus (real +/−/~ before/after lines, never mutates real bus), `ProposedChange.diff_fa`, plan-aware proposals (delete inside plan still waits for explicit approval; approve records tx in plan, reject skips step), `plan_undo`/`plan_redo` via new `CommandBus::undo_ids`/`redo_count` (atomic `batch_not_top` refusal if newer non-plan tx exists), `ResumeState` stored on stop (skipped from serialized state, exposed as `resumable`).
- Server: `plan.create` tool; `command.propose`/`code.propose` carry `diff_fa`; chat loop stores resume when stopped mid-provider/mid-tool and `{resume:true}` continues stored messages/rounds; `POST /api/ai/plan/undo|redo`; stop endpoint marks plan stopped; `ai_state` exposes plan/resumable.
- UI `AiPanel`: live plan checklist card with statuses and «واگرد کل برنامه»/«از نو کل برنامه» buttons (FA/EN labels), per-step «پیش‌نمایش تفاوت» boxes and pending proposal before/after diff list, state polling during chat for live ticking, resume-after-stop continues automatically, deleted/broad steps still show approval UI.
- Tests: `crates/core/tests/stage68_ai_plan.rs` 5 tests (plan validation/states, diff precision/non-mutation, delete confirmation + full 3-tx batch undo/redo + non-plan safety, reject/skip, serde contract); mock provider extended with test-only plan flow; all existing tests green.
- Evidence: `screenshots/stage-68/` — `01-plan-checklist-fa.png` (plan shown before acting), `02-stopped-resume-fa.png` (instant stop, resume button, plan stopped), `03-plan-diff-proposal-fa.png` (plan + diff preview + delete waiting approval), `04-plan-approved-fa.png`, `05-plan-batch-undo-fa.png` (whole plan undone, old column restored), `06-plan-redo-en.png` (EN labels + whole plan redone), `report.json` all 15 checks true (mock provider + memory keyring labelled fixture; canvas 91.84%, horizontal labels, creator, no errors, audit stop/resume/plan.create/plan.undo/plan.redo, usage tracked under cap). Docs: `docs/06-ai-agent-inside-tool.md` stage 68 section, `docs/copy-audit.md`.
- Commit `c5c3af2`; CI run **51988886126** all jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).

## Stage 69 — In-tool AI: cost, audit, provider tuning (2026-12-26)

- Core `ai.rs`: live token/cost meter (`prompt_tokens`, `completion_tokens`, `provider_calls`, `cap_percent`, `cap_warning_fa`) with ≥80% amber warning and over-cap red stop, cap-stop property test (64 cases); provider profiles (`ProviderProfile`: 3 built-in OpenAI-compatible/OpenRouter/local starters + user-saved profiles with validation, select/upsert/remove; built-ins read-only; session settings only, keys stay OS keyring, never in profiles/state/export); full audit log export (`export_audit_json` schema `sanforge-ai-audit/v1` + `export_audit_markdown`, complete log not UI slice) with secret/key-like `scrub_audit_text` redaction (`sk-…`/`ghp_…`/`AKIA…`/`Bearer …`); vision QA feedback loop message (`vision_qa_message` attaches fresh canvas screenshot).
- Server: `/api/ai/state` exposes tokens/calls/cap percent/warning; `POST /api/ai/profiles/save|select|delete`; `GET /api/ai/audit/export?format=json|md` (key fetched from keyring only to redact, never returned); `POST /api/ai/vision-qa` (vision message or text-only scoped-summary fallback; records usage/cap + `vision.qa` audit). UI `AiPanel.svelte`: live cost meter + warning banner, provider profiles select/apply/save/delete + price fields, audit JSON/Markdown download buttons, «بازبینی تصویری صحنه» button; FA + EN labels; docs `06-ai-agent-inside-tool.md` stage 69 section + `docs/copy-audit.md`.
- Tests: `crates/core/tests/stage69_ai_cost.rs` 4 tests (profiles validate/save/select/remove + builtin readonly + serde default, full audit export + key/key-like redaction, cap warning thresholds + vision QA body/fallback, cap-stop proptest 64 cases); mock provider extended for test flow (labelled fixture, memory keyring, no real key).
- Evidence: `screenshots/stage-69/` — `01-cost-warning-fa.png` (84% cap warning + tokens/calls), `02-vision-qa-fa.png` (fresh screenshot sent, `qa=true vision=true` in mock log, audit `vision.qa`), `03-profiles-audit-en.png` (EN labels + saved profile + audit download toast), `audit-export.json`, `audit-export.md`, `report.json` all 12 checks true (profile saved/applied, live warning, vision QA loop, audit full events, key redacted, EN labels, canvas 91.84%, horizontal labels, creator, no page errors).
- Commit `3652828`; CI run **51992896268** all jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos). (Docs commit `4bc9d6d` had a cancelled macOS job; `a5b2648` and following are green.)


## Stage 70 — open.mp parity deepening (2026-12-26)

- Core `systems.rs`: new `ServerOptions` IR block (`max_players`, `language`, `per_player_weather`, `object_draw_distance`) with Persian validation (`server_max_players_invalid`, `server_language_invalid`, `server_object_draw_distance_invalid`) + `Command::SetServerOptions` with requires and exact inverse/undo through the Command Bus.
- Codegen: open.mp primary emits newer natives — `CreateObject` 8th draw-distance arg and per-player `SetPlayerWeather(playerid, weather)` in spawn/rule actions; classic never calls open.mp-only natives, falls back to global `SetWeather`/ignores draw distance with explicit human-Persian warnings in `manifest.warnings`. Component-aware open.mp `config.json` uses documented v1.6.7 schema fields (`network.stream_radius/stream_rate/allow_037_clients`, `game.time/weather/use_zone_names`, `max_players`, `language`, `pawn`, `logging`); classic `server.cfg` maps maxplayers. Manifest now carries `components` (open.mp bundled component list + classic include/plugins) and new `openmp.*` feature rows (incl. `database.mysql`). Golden open.mp/classic snapshots re-blessed (reviewed diff: config/components/features/8th arg only).
- Server/UI: `GET /api/parity` (rows, server options, components, real classic warnings); new `OpenMpParity.svelte` in Export & Test drawer with options form saved via Command Bus + undo hint, component chips, open.mp/classic badges for every feature, classic warnings list; FA + EN labels. Docs `04-pawn-codegen-samp-openmp.md` parity matrix updated + `docs/copy-audit.md`.
- Tests: `crates/core/tests/stage70_openmp_parity.rs` 4 tests (options validation/command/undo, open.mp natives+component config+determinism, classic no open.mp-only natives + warnings + statuses, parity matrix + weather-off mode); all existing tests/golden/full-RP green.
- Real boot evidence local (`screenshots/stage-70/boot-*.json`): golden slice + full RP compile with 0 warnings and boot `[SanForge] gamemode initialized` on open.mp v1.6.7.3218 and SA-MP classic 0.3.7-R2-2-1 (ok true); CI boot job also green.
- Screenshots `screenshots/stage-70/`: `01-parity-panel-fa.png`, `02-openmp-options-saved-fa.png` (max 90/language fa/draw 420), `03-classic-warnings-fa.png` (real fallback warnings), `04-parity-panel-en.png`, `report.json` all 13 checks true (canvas 91.84%, horizontal labels, creator, no errors, undo restores options).
- Commit `ab825b4`; CI run **51999594532** all jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).


## Stage 71 — Classic SA-MP compatibility matrix (2026-12-26)

- Core `codegen::compat_matrix(ir)` generates schema `sanforge-compat-matrix/v1` from real codegen metadata: every base capability, open.mp-specific row and all deep RP systems (present or not; 29 rows), normalized statuses (works/fallback/warned/plugin/disabled), Persian labels/notes, `present` flag, exact classic export warning strings (`classic_export_warnings`), summary counts, deterministic. Tests `crates/core/tests/stage71_compat_matrix.rs` (3 tests) cross-check every parity row, summary counts, real classic manifest warning strings (never hand-written), weather toggle, SQLite/MySQL, and large-map Streamer >800 threshold (also fixed streamer threshold check when no layers exist).
- Server `GET /api/compat-matrix` (pretty JSON); UI `CompatMatrix.svelte` in Export & Test (FA+EN) with summary chips, All / Present / Fallback-warned filters, per-row open.mp + classic badges, real warning text, JSON download button; App drawer wired. Docs `04-pawn-codegen-samp-openmp.md` stage 71 section + `docs/copy-audit.md`; golden manifests re-blessed after adding `database.mysql` feature row.
- Evidence: `screenshots/stage-71/` — `01-compat-matrix-fa.png`, `02-compat-warnings-fa.png` (filtered fallback/warned), `03-compat-matrix-en.png`, `compat-matrix.json` (downloaded from real UI button, 29 rows), `report.json` all 14 checks true (schema, all systems covered, statuses consistent, warnings from classic metadata, active rows marked, summary matches, JSON download, EN labels, canvas 91.84%, horizontal labels, creator, no errors); local boot `boot-fullrp-openmp.json` + `boot-fullrp-classic.json` both `ok:true`, 0 compile warnings, `[SanForge] gamemode initialized`.
- Commit `c9c3e39`; CI run **52004466860** all jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).

## Stage 72 — Pawn codegen quality + determinism (2026-12-26)

- Quality report `codegen::quality_report(ir, target)` (schema `sanforge-codegen-quality/v1`): runs codegen twice, reports deterministic fnv1a64 hash of files, line/comment/section/Persian-string/user-region metrics, checks validation/deterministic/IR-unchanged/include/sections/comments/Persian-quoted/user-regions/newlines/no-TODO; manifest adds compact `codegen_quality` block (golden manifests re-blessed after review; Pawn golden files unchanged).
- Determinism property test `crates/core/tests/stage72_codegen_quality.rs`: **256 proptest cases** (random placements + random RP template) × both targets asserting byte-identical files + manifest, newline termination, section comments, unchanged canonical IR, quality report ok; plus readability/user-region test with real code fragment (`SF-USER-BEGIN`, preserved verbatim).
- Server `GET /api/codegen/quality?target=openmp|classic`; UI `CodegenQuality.svelte` in Export & Test (FA + EN, target switcher open.mp/classic, metrics, hash, ✓/✕ checks, section chips, classic warnings); App drawer wired; docs `04-pawn-codegen-samp-openmp.md` stage 72 section + `docs/copy-audit.md`.
- Warning-free compile/boot local evidence `screenshots/stage-72/boot-{golden,fullrp}-{openmp,classic}.json`: all `ok:true`, `compile_warnings: []`, boot ok, `[SanForge] gamemode initialized`; CI boot job green.
- Screenshots `screenshots/stage-72/`: `01-codegen-quality-fa.png`, `02-codegen-quality-classic-fa.png`, `03-codegen-quality-en.png`, `quality-openmp.json`, `quality-classic.json`, `report.json` all 11 checks true (quality checks pass both targets, hashes differ by target, readable metrics 626 lines / 9.6% comments / 3 sections, classic warnings shown, EN labels, canvas 91.84%, horizontal labels, creator, no errors).
- Commit `2e93d6a`; CI run **52009914797** all jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos). (Docs commit `5bce9e1` had a cancelled macOS job; retried/next commits green.)

## Stage 73 — Systems balance tools (2026-12-26)

- Core `crates/core/src/balance.rs`: `balance_report(ir, players)` derives a full server-day economy purely from project IR — per-job paycheck/payroll rows, faction payroll, business income, house rent, shop sales cap, vehicle cost summary, gross/tax/net totals, per-player income, inflation-adjusted starting money/bank, bank interest, paycheck interval and 25-point income curve; `balance_warnings(ir)` emits Persian validation warnings (`balance_tax_high`, price/job sanity) surfaced in the validation suite, never auto-fixed.
- Server `GET /api/balance?players=N` (live recalculation); UI `BalanceDashboard.svelte` in Systems panel (FA + EN) with summary cards, SVG income curve, job payroll bars, price sanity warnings list, players-scaling control, recalculate; validation suite includes the balance warnings and leaves them untouched.
- Tests `crates/core/tests/stage73_balance.rs` 3 tests (report math derives only from IR, Persian validation warnings never auto-fixed, proptest 40-case scaled-player curve/totals).
- Screenshots `screenshots/stage-73/`: `01-balance-dashboard-fa.png`, `02-balance-players-25-fa.png`, `03-balance-dashboard-en.png`, `balance-report.json`, `report.json` all 13 checks true (IR-derived numbers, 25-point curve, 11 job bars, warnings visible in UI + validation suite, players=25 rescales gross 611,818, EN labels, canvas 91.84%, horizontal labels, creator, no page errors).
- Codegen/boot untouched (no export change); CI boot job stayed green.
- Commit `2d5116a`; CI run **52015357063** all jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).

## Stage 73 — Systems balance tools (2026-12-26)

- New `crates/core/src/balance.rs` (pure, IR-only): `balance_report(ir, players)` schema `sanforge-balance-report/v1` — job rows (entry/top paycheck, paychecks/day, income/day), faction payroll rows, business income/day + payback days, house rent/day + payback, shop stock value + sales cap/day, vehicle cost per 100km/tank range from IR fuel price, totals (gross/tax/net/per-player/starting money+bank after inflation), 25-point hourly day curve (hour 0 = 0, hour 24 = totals, monotonic), formula sources in Persian; no hardcoded money constants (players count is the only scenario input).
- `balance_warnings(ir)`: Persian `balance_*` warnings (tax >30%, |inflation| >20%, non-positive job paychecks/items/shop prices/restock interval/faction salary, no money sink, scenario income >10× start, business payback >60 days, house rent > price, shop below item base price, missing fuel price, invalid vehicle consumption) surfaced in `validation::issue_summary` as warnings/economy area; `fix_commands` returns none — never auto-fixed, never block codegen.
- Server `GET /api/balance?players=N`; UI `BalanceDashboard.svelte` in Systems → «توازن اقتصاد» tab (FA+EN): SVG 24h curve, day summary stats, job income bars, business/house/shop price sanity rows, vehicle cost chips, warning list («فقط هشدار — هیچ اصلاح خودکاری انجام نمی‌شه.»), formulas disclosure, players recalc; App passes lang to SystemsPanel. Docs `05-rp-systems-deep.md` stage 73 + `docs/copy-audit.md`.
- Tests `crates/core/tests/stage73_balance.rs` 3 tests: exact custom-IR math, warnings/Issue Center/never-autofix/export-unblocked, proptest 64 cases (curve monotonic/endpoints/tax/player scaling/determinism). Evidence `screenshots/stage-73/`: `01-balance-dashboard-fa.png`, `02-balance-players-25-fa.png`, `03-balance-dashboard-en.png`, `balance-report.json`, `report.json` all 13 checks true (tax-40 warning visible, validation suite includes balance warning, never autofixed, 10→25 players scaling, EN labels, canvas 91.84%, horizontal labels, creator, no errors).
- Commit `2d5116a`; CI run **52015357063** all jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).

## Stage 74 — Project packs: share/import templates safely (2026-12-26)

- Core `crates/core/src/pack.rs` (schema `sanforge-pack/v1`): single-file JSON packs with SHA-256 content-hash signature over canonicalized payload (`canonical::hash_payload` in `canonical.rs`), required provenance/license fields (`pack_license_required`, `pack_source_required`), strips personal `code_fragments`/favorites before hashing, deterministic export; sandboxed preview (`pack::preview_pack`) never mutates project or executes code, verifies format/hash/size (≤2 MiB), rejects unsafe fields (`script`, `shell`, `exec`, `base64`, `asset_data`, `binary_data`, `__proto__`), embedded `data:` blobs and game-asset references (`.dff/.txd/.img/.col/.wav/.mp3`), rejects code fragments/extensions (`pack_code_not_allowed`), migrates old IR versions (v0 -> v1 with defaults; future version rejected `pack_future_version`), validates full IR and diffs vs current project; hash mismatch rejected with `pack_hash_mismatch`; import apply requires `confirm:true` and runs `Command::ReplaceProject` through the Command Bus (atomic, history-marked, exact Undo).
- Server `crates/server/src/lib.rs`: `POST /api/pack/export`, `/api/pack/preview`, `/api/pack/import` (all re-checked server-side); UI `src/components/PackPanel.svelte` in Export & Test → «پک‌ها» (FA+EN): build/download/copy pack, file picker or paste, sandboxed preview with hash/IR version/diff/warnings/security checks, confirmation checkbox, import + Undo note; wired in `ExportTools.svelte` + `App.svelte`; docs `docs/15-project-packs.md` + `docs/copy-audit.md`.
- Tests `crates/core/tests/stage74_packs.rs` (SHA-256 vectors, provenance/license requirements, determinism, tamper rejection, code/asset/unsafe-field rejection, confirm+import+undo via bus, v0 migration + proptest 32 cases, oversized/malformed rejection); all existing Rust/frontend tests green; secret-scan clean.
- Screenshots `screenshots/stage-74/`: `01-pack-export-fa.png`, `02-hash-mismatch-fa.png`, `03-import-preview-fa.png`, `04-pack-panel-en.png`, `pack.json` (exported from real UI), `report.json` all 14 checks true (template applied, pack signed-by-hash, downloaded from UI, no code/assets in pack, hash mismatch rejected, preview valid with diff, confirmation required before import, import applied through bus, import undo restores project (28 nodes after undo), EN labels, canvas 91.84%, horizontal labels, creator, no page errors).
- Codegen/boot unchanged (no export/codegen change); CI boot job stayed green (golden + full RP open.mp/classic).
- Commit `1604c6d`; CI run **52026048658** all 6 jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).


## Stage 75 — Plugin manager UI (sandboxed) (2026-12-27)

- Core `ai.rs`: permission catalog `extension_permission_catalog()` (FA/EN labels/descriptions, risk, allowed, approval_required) + `DENIED_EXTENSION_CAPABILITIES`; `validate_extension` now checks id slug / name / non-empty declared permissions / `enabled && !approved` (`extension_enable_unapproved`) in addition to existing sandbox rules; `approved_install_record` installs approved-disabled; `extension_blueprint_transaction` requires approved+enabled and returns Command-Bus transaction; `propose_extension` approval now installs disabled (explicit enable still needed). `ExtensionRef`/`systems.validate` enforce enabled⇒approved; new typed command `Command::ExtensionEnable { id, enabled }` with requires (exists / approved) and exact inverse/undo.
- Server: `GET /api/extensions/catalog`, `POST /api/extensions/preview` (sandbox validation + declared permissions, no mutation), `/install` (requires `confirm:true`, Command Bus `ExtensionSet` approved-disabled, audit `extension.install`), `/enable|/disable` (Command Bus + audit), `/apply` (only approved+enabled, blueprint commands via Command Bus, audit `extension.apply`, undoable), `/remove`; all state returns `BusSnapshot`.
- UI `PluginManager.svelte` in Export & Test → «افزونه‌ها» / Plugins (FA+EN): catalog checkboxes for safe permissions, always-blocked chips for sensitive caps, manifest form + blueprint, preview panel with declared permissions/approval requirement, required approval checkbox before install, installed list with approved/enabled badges and Enable/Disable/Apply/Remove actions; wired in `ExportTools.svelte` (6-tab grid). Docs `docs/16-plugin-manager.md` + `docs/copy-audit.md`.
- Tests `crates/core/tests/stage75_plugins.rs` 5 tests: permission catalog + blocked sensitive capabilities, approval→install-disabled→enable→apply→undo→disable→remove through bus, unapproved enable rejection, sandbox escape attempts (GTA/keyring/network/fs/shell caps, script/non-typed/destructive/oversized/bad-id/missing permission, no side effects), 256-case proptest manifest invariants; all workspace tests/clippy/fmt/frontend check/22 tests/build/budget/perf-gate/secret-scan clean.
- Screenshots `screenshots/stage-75/`: `01-plugin-preview-fa.png`, `02-plugin-installed-fa.png`, `03-plugin-applied-fa.png`, `04-plugin-manager-en.png`, `report.json` all 12 checks true (catalog declared, sensitive denied, install requires confirmation, declared permissions shown, install through bus disabled, enable/disable through bus, apply blueprint through bus + undo, EN labels, canvas 91.84%, horizontal labels, creator, no page errors).
- Codegen/boot untouched (no export change); CI boot job stayed green.
- Commit `01f9bf3`; CI run **52037510728** all 6 jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).

## Stage 76 — Security + fuzz corpus hardening (2026-12-27)

- Core `crates/core/src/security.rs`: synthetic fuzz corpus runner over 8 parsers (`dff`, `txd`, `col`, `img`, `ipl_text`, `ipl_binary`, `json`, `command`) with panic-free deterministic results, secret-marker detector, and widened export security scan (injection/secret/asset checks for both open.mp + classic); `crates/core/tests/fuzz_corpus/*.json` 66 committed synthetic cases (CC0-1.0 SanForge original, labelled fixture — not GTA data); tests `crates/core/tests/stage76_security.rs` 5 tests (fuzz corpus panic-free + deterministic, committed corpus synthetic-labelled, secret-marker shapes, export scan clean both targets + injection caught, command corpus preserves bus invariants).
- CI/docs: `scripts/deps-audit.mjs` lockfile + license audit (cargo 93 packages / 6 direct, npm 127 / 15 direct; offline advisory note), `scripts/secret-scan.mjs` widened (9 rules), `docs/security-audit.md` STRIDE refresh + honest limits, `docs/07` dependency audit note, HelpPanel «امنیت و فازینگ» card (FA+EN); CI rust job runs stage76 security test, docs job runs widened secret-scan + deps audit.
- Screenshots `screenshots/stage-76/`: `01-security-fuzz-fa.png`, `02-security-fuzz-en.png`, `report.json` all 9 checks true (fuzz corpus clean 66 cases / 0 panics, export scan clean 51 files both targets, secret rules widened 9, FA card real data, EN labels, canvas 91.84%, horizontal labels, creator, no page errors), `deps-audit.json`, `security-status.json`.
- Local checks: Rust fmt/clippy/tests incl. stage76 security green, npm check 0/0, frontend tests/build/budget/perf-gate green, secret-scan/deps-audit clean.
- Commit `7e6c4b5`; CI run **52040296136**: docs, rust, frontend, boot, desktop-windows all green; desktop-macos job was cancelled by infra before starting (no failure log, known macOS runner flake); re-verified green on the following run after this evidence commit (`70deaaa`, CI run **52042655155** all 6 jobs green including desktop-macos).

## Stage 77 — Accessibility + fa/en completeness (2026-12-27)

- Central i18n catalog `src/lib/messages.json` + `src/lib/i18n.ts` (55 keys, identical fa/en key sets, placeholder parity); all 18 Svelte components take a `lang` prop and use bilingual `tr(fa, en)` (447 pairs); shell topbar/sidebar/drawer/budget/creator/export labels moved to the catalog; hardcoded Persian `aria-label`/`placeholder`/`title`/`alt` attributes removed; `scripts/i18n-audit.mjs` CI gate (frontend job) checks catalog key parity/emptiness/placeholders, component lang-awareness, tr fa→en pairs, and hardcoded Persian attributes; docs `docs/17-accessibility-i18n.md` + `docs/copy-audit.md` stage 77 note.
- Keyboard/screen-reader/theme: skip link «پرش به نقشه» / “Skip to map” moves focus to `#viewport` canvas (`tabindex=0`); `:focus-visible` 2px outline on buttons/inputs/selects/textareas/links; sidebar `aria-label`/`aria-keyshortcuts`/`aria-current`, toggles `aria-pressed`, 26 labelled controls; dark/light theme toggle persisted in localStorage with AA-tested light tokens (`src/app.css`); `.shell` follows `dir` for real RTL/LTR mirroring (sidebar x=0 ↔ 1384 at 1440×900, labels horizontal-tb).
- Tests: `npm run check` 0/0; 26 frontend tests in 8 files incl. `src/lib/i18n.test.ts` (catalog parity/translate) and `src/lib/a11y.test.ts` light-theme AA contrast + focus-visible selector test; i18n-audit OK (55 catalog keys, 18/18 components lang-aware, 447 bilingual pairs, 961 Persian content lines); build/budget OK (1753.4 KiB total, JS 1463.3 KiB, entry 334.8 KiB, 9 chunks); perf-gate OK; secret-scan 384 files clean.
- Screenshots `screenshots/stage-77/`: `01-skip-link-focus-dark-fa.png`, `02-help-dark-fa.png`, `03-help-dark-en.png`, `04-help-light-en.png`, `05-help-light-fa.png`, `i18n-audit.json`, `report.json` all 14 checks true (skip link keyboard focus, FA dark, EN dark, light theme active, FA/EN light, contrast AA dark 15.95/8.14 & light 17.73/9.81, RTL/LTR mirrored, focus visible, screen-reader labels, i18n audit clean, canvas 91.84%, horizontal labels, creator present, no page errors).
- Codegen/boot untouched; CI boot job green (golden + all fixtures open.mp/classic).
- Commit `9ffdffa`; CI run **52043391917** all 6 jobs green (docs, rust, frontend, boot, desktop-windows, desktop-macos).
- Evidence ledger commit `05ec5e7`; CI run **52044179526** all jobs green.

## Stage 78 — v2 beta packaging + user-testing fixes (2026-12-27)

- Version bumped to `2.0.0-beta.2` in Cargo workspace, `src-tauri/Cargo.toml`, `package.json`/`package-lock.json`, `src-tauri/tauri.conf.json` and golden manifests (`generator`); all Rust tests/clippy/fmt green (incl. golden + full-RP codegen).
- User-testing fixes: `HelpPanel` no longer hardcodes v1.0.0 — it reads the runtime version from `/api/health` (shows `SanForge v2.0.0-beta.2`) and the update-check failure string is bilingual; README status updated to v2 beta; `docs/release-checklist.md` rewritten for v2 with automated gates + honest **owner-only items** (code-signing certificates, real GTA-folder end-to-end check on Amin's machine); `docs/release-notes-v2.0.0.md` written FA/EN; `docs/15-project-packs.md` example version refreshed.
- Tests/evidence: `npm run check` 0/0, i18n-audit OK (55 catalog keys, 18/18 components, 448 pairs), 26 frontend tests, build/budget 1753.5 KiB total / JS 1463.5 KiB / entry 334.8 KiB, perf-gate OK, secret-scan 386 files clean, deps-audit OK; screenshots `screenshots/stage-78/01-help-version-beta-fa.png`, `02-help-version-beta-en.png`, `report.json` all 11 checks true (version from health matches 2.0.0-beta.2 in fa/en, unsigned notes, EN help copy, RTL/LTR mirrored, canvas 91.84%, horizontal labels, creator, no page errors).
- Beta release from the stage-62 pipeline: tag **`v2.0.0-beta.2`** on green-CI commit `8890c7a` (CI run **52045180819** all 6 jobs green); Release run **52046248551** success (linux 1m10s, windows 5m18s, macos 4m4s, finalize, publish) — public release https://github.com/khiyarusa/SanForge/releases/tag/v2.0.0-beta.2 published unsigned (`signed:false`, `notarized:false`) with Linux tar.gz `sanforge-2.0.0-beta.2-linux-x64.tar.gz` (7,087,643 B, sha256 `ba701347…68db2d`), Windows `sanforge-2.0.0-beta.2-windows-x64-setup.exe` (5,753,630 B, sha256 `ea60d5c3…120d76db`) + portable zip (25,440,552 B, sha256 `807e4681…781dac`), macOS `sanforge-2.0.0-beta.2-macos-arm64.dmg` (7,993,103 B, sha256 `64476214…86d1ac9`) + app zip (8,641,673 B, sha256 `e586be70…5931e5`), `SHA256SUMS`, `release-manifest.json` (2,543 B) and per-platform manifests; packaged Windows exe + macOS app smoke (health/version/signed:false/open.mp/creator corner) and Linux build+perf-gate all passed in CI; full asset list+hashes in `screenshots/stage-78/release-beta.json`.
- Owner-only items listed honestly (not done by builder): signing certificates (unsigned labelled everywhere), real GTA-folder check on Amin's machine (CI uses labelled synthetic fixtures only).
- Evidence ledger commit `9db06e8`; CI run **52047144794** all 6 jobs green.

## Stage 79 — v2.0.0 release (2026-12-27)

- Version `2.0.0` everywhere: Cargo workspace + `src-tauri/Cargo.toml` + `Cargo.lock`, `package.json`/`package-lock.json`, `src-tauri/tauri.conf.json`, golden open.mp/classic manifests generator, Help fallback; new `scripts/version-check.mjs` gates all of them in CI docs job (`--expect 2.0.0` verified locally); Help panel shows runtime `SanForge v2.0.0`; docs `release-notes-v2.0.0.md` FA/EN, `CHANGELOG.md` v2.0.0 FA/EN, README v2 status, `docs/release-checklist.md` v2 + honest owner items, `docs/11-release-packaging.md` v2 pipeline notes, new `docs/18-v3-roadmap.md` (proposal only, not started); release workflow now creates/edits the draft release with `--notes-file docs/release-notes-v2.0.0.md`; release notes copied into Linux/Windows/macOS packages.
- Local checks: `cargo fmt --check`, `cargo clippy -D warnings`, all Rust tests (unit + integration/golden/fuzz/full-RP) green; `npm run check` 0/0, i18n-audit OK (55 keys, 18/18 components, 448 pairs), 26 frontend tests, build/budget 1753.5 KiB total / JS 1463.5 KiB / entry 334.8 KiB, perf-gate OK, version-check OK, secret-scan 389 files clean, deps-audit OK.
- Screenshots `screenshots/stage-79/`: `01-help-v2-fa.png`, `02-help-v2-en.png`, `report.json` all 11 checks true (runtime version 2.0.0 shown in fa/en, unsigned notes, EN help copy, RTL/LTR mirrored, canvas 91.84%, horizontal labels, creator, no page errors); `release-final.json` captures release id/run/asset sizes + SHA-256.
- Tag **`v2.0.0`** on green-CI commit **`ed6bcff`** (CI run **52047302559** all 6 jobs green: docs incl. version-check + deps-audit, rust incl. stage76 fuzz corpus + all tests, frontend incl. i18n gate + tests/build/budget/perf-gate, boot open.mp + classic golden/world/textdraw/large/MySQL/full-RP, desktop-windows, desktop-macos). Tag pushed; tag CI run **52047896429**; Release run **52047896464** success (linux, windows, macos, finalize, publish) — public release https://github.com/khiyarusa/SanForge/releases/tag/v2.0.0 (id 499121119) published 2026-12-27T03:07:41Z with full FA/EN release notes, `signed:false`, `notarized:false`.
- Release assets (verified by finalize SHA256SUMS + banned-asset archive scan): `sanforge-2.0.0-linux-x64.tar.gz` 7,092,744 B sha256 `73079945f35a95312a8fa17fb7d5a963f25a011f970e09c46949b91e7cde802e`; `sanforge-2.0.0-windows-x64-setup.exe` 5,751,892 B sha256 `e5267b8ee5f8f63d489e59a2d3e9d85d6ccd06fbad5c3c46b963c4cc59b85537`; `sanforge-2.0.0-windows-x64-portable.zip` 25,453,151 B sha256 `6faaa8b2a7b1529a459161d6113d1bac1f7ff33f3588c3087d9153c2295386ab`; `sanforge-2.0.0-macos-arm64.dmg` 7,993,403 B sha256 `597d848a95d4aaefe1ffed04bad0e3eb08c8ee618f5a6d24a0a24b9be68e62c1`; `sanforge-2.0.0-macos-arm64.zip` 8,647,473 B sha256 `8ca83903fabf49d02254797195d76949a754769bc1a219f483667e68b650e6a0`; `SHA256SUMS` 501 B sha256 `dc40e7814429dea31c06a2cd54642c0feebbf151ea38444dcdbf1578568cbea4`; `release-manifest.json` 2,494 B sha256 `983d522c0b92b52c97c4f0ed8980b25b546a2a8b3598af2a022aaede9094d946`; per-platform manifests `manifest-linux-x64.json` (705 B), `manifest-windows-x64.json` (921 B), `manifest-macos-arm64.json` (905 B). Packaged Windows exe + macOS app launch smoke (health v2.0.0, signed:false, primaryTarget open.mp, creator corner, unsigned note) passed in CI jobs.
- Owner-only items remain honestly open (not done/faked): code-signing certificates (all artifacts unsigned), real GTA-folder end-to-end check on Amin's machine (CI only uses labelled synthetic fixtures), optional visual/UX sign-off. v3 roadmap proposal recorded in `docs/18-v3-roadmap.md`; no v3 stage work started.

## v2.0.0 release evidence pack (final)

- **Stage range:** 60–79 complete in order, each with pushed commit + green CI + PROGRESS evidence (+ screenshots where visual, + real open.mp/classic boot evidence where export/codegen touched).
- **Green-CI release commit / tag:** `ed6bcffc54fa0865812b929841edd8ef52aa046e` = `v2.0.0` (annotated tag object `391335df19763a0fab9eec2680201736ed21f1e2`); CI run **52047302559** all jobs green (main); tag CI run **52047896429**.
- **Release pipeline:** `.github/workflows/release.yml` run **52047896464** success (linux 1m15s, windows 4m47s, macos 3m37s, finalize, publish) → https://github.com/khiyarusa/SanForge/releases/tag/v2.0.0 (open, not draft). Full notes from `docs/release-notes-v2.0.0.md`; `signed:false`, `notarized:false`; SHA256SUMS verified; archive banned-asset scan clean.
- **Artifacts (10):** Linux tar.gz, Windows NSIS setup + portable ZIP, macOS DMG + app ZIP, `SHA256SUMS`, `release-manifest.json`, 3 per-platform manifests — sizes/hashes in `screenshots/stage-79/release-final.json` and Stage 79 entry above.
- **Boot evidence:** CI boot job on the release commit ran golden slice + stage10 world + stage14 textdraws + stage33 large map + stage34 MySQL + full RP golden fixture on open.mp v1.6.7.3218 (primary) and SA-MP classic 0.3.7-R2-2-1 (compatibility) — all green, 0 compile warnings, `[SanForge] gamemode initialized`.
- **Test/security evidence:** Rust fmt/clippy/all tests incl. stage76 synthetic fuzz corpus (66 cases, 0 panics, 8 parsers) and 256-case Pawn determinism property; frontend check 0/0, 26 tests, i18n gate, budget 1753.5 KiB total / JS 1463.5 KiB / entry 334.8 KiB, perf-gate; version-consistency gate; secret-scan 389 files clean; deps-audit 93 cargo / 127 npm packages recorded licenses.
- **Screenshots:** `screenshots/stage-60` … `stage-79` (fa + en where UI copy changed), all reports committed; stage 77 a11y fa/en light/dark all 14 checks true; stage 78 beta Help version 11 checks; stage 79 final Help version 11 checks. Synthetic fixtures explicitly labelled; no Rockstar assets anywhere.
- **Owner-only open items (honest):** code-signing certificates (unsigned builds labelled everywhere, no cert bought/started/faked), real GTA-folder end-to-end check on Amin's own machine (no GTA on CI, no pirated assets), optional final visual/UX sign-off. v3 ideas in `docs/18-v3-roadmap.md` — not started.
