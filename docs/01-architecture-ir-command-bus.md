# 01 — Architecture: one IR + Command Bus

## The core idea

Everything in a SanForge project is one data model — the **IR**
(intermediate representation). Every way of building is a *view* over that model,
and every change is a *command* on one **Command Bus**:

```
3D placement ─┐
forms ────────┤
sentences ────┤
timeline ─────┼──> Command Bus ──> IR (single source of truth) ──> validation
cards ────────┤        │                                            │
blocks ───────┤        ├── undo/redo + history                      v
direct code ──┤        └── transaction log                    Pawn codegen
AI agent ─────┘                                                     │
                                              open.mp (primary) / SA-MP classic
```

Consequences we rely on everywhere:

- Undo/redo and history are free and uniform, including AI changes.
- Validation runs on the IR before any code is generated ("validate before
  code" trick): limits, references, economy sanity, dialog sizes.
- The AI agent cannot do anything a human cannot undo: it only issues commands.
- Two methods editing the same thing (e.g. a shop placed on the map and edited
  as a form) can never diverge; they read the same IR node.
- Codegen is a pure function of IR + target (open.mp primary / classic compat),
  which makes golden-gamemode tests possible.

## Stack (locked base)

| Layer | Choice | Why |
|---|---|---|
| Shell | Tauri 2 | small binary, OS webview, Rust backend |
| Heavy core | Rust | IR, commands, validation, codegen, map data, DB |
| UI | Svelte 5 + TypeScript | light, fast, fine-grained reactivity |
| 3D | Three.js WebGL2 | mature, weak-PC friendly with instancing/LOD |
| Local store | SQLite | project file, catalogs, history |
| Code editor | CodeMirror 6, lazy-loaded | only paid for when code view opens |

Rust owns: IR types, command execution/undo, validation, Pawn codegen, map-data
parsing, catalog search, export packaging, boot-test runner, keyring access,
AI tool execution. The frontend owns presentation and input, and sends commands;
it never mutates project state directly.

## IR design rules

- Every node has a stable UUID; names are display-only. Renaming never breaks
  references.
- Nodes are typed: `Placement` (object/vehicle/pickup/checkpoint/spawn/NPC),
  `System` (job/faction/shop/...), `Dialog`, `Textdraw`, `Menu`, `EconomyTable`,
  `Mission`, `Event`, `CodeFragment`, `TemplateInstance`, etc.
- References are by UUID and checked by validation; dangling references are a
  validation error with a human Persian message and a jump-to-fix action.
- Coordinates are GTA world coordinates: X/Y in [-3000, +3000], Z height,
  rotations as Euler degrees at the IR surface (Pawn-native), quaternion only
  inside map-import conversion (IPL stores quaternions; Pawn wants Euler).
- The IR is versioned; migrations are Rust functions with property tests
  (old IR in → new IR out, no data loss for known fields).
- Serialization: SQLite project file for the app; canonical JSON export for
  diffs, tests and AI context. Canonical = sorted keys, stable float formatting,
  so golden tests are byte-stable.

## Command Bus contract

Every command is a typed, serializable value:

```rust
trait Command {
    fn validate(&self, ir: &Ir) -> Result<(), Vec<Issue>>; // requires
    fn apply(&self, ir: &mut Ir) -> Inverse;               // ensures
}
```

- **requires**: preconditions checked before mutation (target exists, limits not
  exceeded, values in range). A failed requires mutates nothing.
- **ensures**: postconditions the command guarantees (inverse restores exact
  prior state; references consistent; history entry appended).
- Commands compose into **transactions**: a named group applied atomically.
  Human gestures (drag = many moves) coalesce into one transaction. AI changes
  are always transactions with preview + approval + one-step Undo.
- The bus emits change events with affected node UUIDs; views subscribe and
  update only what changed (weak-PC budget).
- Direct code editing is also a command (`SetCodeFragment`) so code and visual
  state share history; generated regions are marked and protected from silent
  overwrite (see `04-pawn-codegen-samp-openmp.md`).

## Four environment areas

1. **Scene** — the 3D San Andreas map: placement, selection, gizmos, layers,
   streaming zones, interiors.
2. **Game Systems** — jobs, factions, economy, shops, missions, events, police,
   prison, houses, vehicles, inventory, dialogs, textdraws, menus. Each with
   its own authoring method (form/card/timeline/sentence/block/code).
3. **Build** — logic assembly: rules, triggers, sentence builder, blocks,
   timeline scripting, direct code, templates.
4. **Export & Test** — target choice (open.mp primary / classic compat),
   validation report, codegen, compile, boot test, package download.

## Target model: open.mp primary, classic compatibility

- IR is target-neutral but feature-tagged: each capability declares
  `openmp: native`, `classic: native|fallback|unsupported`.
- Codegen for open.mp uses the modern stdlib and components first.
- Codegen for classic runs the compatibility layer: polyfills, plugin choices
  (Streamer/sscanf/crashdetect/MySQL), or a clear warning list shown before
  export. Unsupported-with-no-fallback features block classic export with a
  human explanation — never a silently broken gamemode.
- The golden gamemode must boot on both targets in CI.

## Process and data layout

- Tauri Rust backend = single process; heavy jobs (map import, codegen, boot
  test) run on a bounded thread pool with progress events; UI never blocks.
- Project = one SQLite file + an assets folder (user-imported only). Autosave
  via command log; crash recovery replays to last committed transaction.
- Catalogs (objects ~15,702, vehicles 212, skins 0–311) ship as compact SQLite/
  binary tables generated from public catalog sources, not as loose JSON.
