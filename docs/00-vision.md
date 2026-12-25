# 00 — Vision and locked decisions

## What SanForge is

SanForge is a 3D gamemode-building environment for San Andreas Multiplayer.
A beginner who has never written Pawn opens it, sees the real San Andreas map
alive in 3D, places a garage, a few cars and a job point, answers a few friendly
questions, and exports a complete gamemode that boots on a real server. A veteran
opens the same project, drops into direct code editing, tunes the economy numbers,
and ships a deep RP server. An AI agent inside the tool can do all of this with
the user, by talking, looking at the scene, and issuing the same commands the
human issues — always as previewable, approvable, undoable transactions.

The product test, inherited from all of Amin's tools: **a beginner's brain must
not hang.** Spacious, tidy, lively, animated; room to work; never a crowded wall
of detail. And it must stay light and fast on a weak PC even though the graphics
are rich.

## Locked decisions (Amin, final)

1. **Name: SanForge.**
2. **Platform: open.mp primary, SA-MP classic compatibility.** The output runs on
   both servers, but open.mp is the main, newer, stronger base: every new
   feature is designed for open.mp first so the tool is as powerful as possible.
   Classic SA-MP support is a compatibility layer with fallbacks or clear
   warnings, never silent breakage. In short: it runs on SAMP, open.mp first.
3. **The map is San Andreas.** Map data (coordinates, placements, locations)
   comes from public sources and sample gamemodes found online. Rockstar's own
   assets (models, textures) are never distributed. A real-asset mode reading
   the user's own GTA installation is designed in from the start
   (`03-map-data-legal-extraction.md`).
4. **Human and AI both build.** Not block-only. Each area has its own best
   method: 3D placement on the map, forms, sentence building, timeline, cards,
   blocks, and direct code editing.
5. **In-tool AI agent** controls the environment visually and through code/tools,
   like a Windows controller but scoped to the tool: it talks with the user,
   builds the gamemode, changes code, and — with user approval — improves the
   tool itself through sandboxed templates/extensions. User's own API, key in
   the OS keyring, every change a transaction with preview + approval + Undo.
6. **Deep systems, complete and open:** jobs, factions, economy, shops,
   missions, events, police, prison, houses, vehicles, inventory, menus,
   dialogs, textdraws, database and more — complete ready systems that open up
   and deepen, never locked black boxes.
7. **Professional, light, fast.** Rust for the heavy core. Base stack:
   Tauri 2 + Rust, Svelte 5 + TypeScript, Three.js WebGL2, local SQLite,
   CodeMirror 6 lazy-loaded.
8. **UI:** lively, animated, tidy; near-fullscreen canvas (≥90%) with narrow top
   and right bars like VS Code; modern beautiful menus; human Persian copy, not
   AI-sounding; vertical letter-under-letter text bug forbidden and screenshot
   tested; discreet creator corner for Amin; weak-PC optimized; real graphics,
   never a mockup of four simple shapes.
9. **First stage = beautiful vertical slice:** live 3D San Andreas map, placing
   a few objects and vehicles, Pawn export, boot test on a test server.
   Screenshots go to Amin for visual approval; deep continuation stops until he
   approves. This gate is explicit in the docs and the agent prompt.

## Architecture in one paragraph

One intermediate representation (IR) holds the whole project: scene placements,
systems, dialogs, textdraws, economy tables, code fragments. One Command Bus is
the only mutation path; every authoring method and the AI agent are views/clients
over the same model issuing the same commands, which gives undo/redo, history,
validation-before-codegen and AI safety for free. Four environment areas: Scene,
Game Systems, Build, Export & Test. Export is complete and standalone
(gamemode + includes + server config); a boot test is mandatory, compiling is
not enough; SQLite by default, MySQL optional. Details:
`01-architecture-ir-command-bus.md`.

## Who it is for

- Iranian and global SAMP/open.mp server owners who want a real RP gamemode
  without months of Pawn plumbing.
- Beginners who think in places and stories, not callbacks.
- Veterans who want speed: visual placement, generated boilerplate, and direct
  code when they want it — without the tool fighting them.
- AI-assisted builders who want an agent that sees the map and acts safely.

## Non-goals

- Not a GTA client mod; no game assets shipped; no cheating tools.
- Not a hosted server business; export is standalone and user-owned.
- Not block-only, not code-only, not AI-only.
- Not a SA-MP-classic-first tool: classic is compatibility, open.mp leads.

## Success criteria

- Slice: Amin looks at the screenshots and says it is beautiful and alive.
- A beginner exports a booting gamemode (open.mp and classic) in one sitting.
- Weak PC (integrated graphics, 4 GB RAM) stays smooth in the editor.
- Every generated gamemode passes compile + boot test before the user sees
  "done".
