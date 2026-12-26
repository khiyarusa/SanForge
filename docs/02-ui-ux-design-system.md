# 02 — UI/UX design system

## Non-negotiable layout

- **Canvas ≥90% of the window.** The 3D San Andreas map is the product; chrome
  is a narrow top bar and a narrow right bar, VS Code style. Panels slide over
  the canvas edge when needed and get out of the way; they never shrink the
  canvas into a small box. A small canvas is a defect (learned from Pythonia).
- Right bar: area switcher (Scene / Systems / Build / Export & Test), selection
  inspector, AI agent toggle. Top bar: project name, undo/redo, validation
  status, export button, creator corner.
- **Creator corner:** a discreet, beautiful corner crediting Amin, present in
  the app (about/creator popover), tasteful, never blocking work.

## Look and motion

- Lively, dynamic, animated: springy panel transitions, hover lift, selection
  pulse on the map, smooth camera flights to places, animated counters and
  progress. Motion is purposeful and cheap (transform/opacity only, GPU
  composited), and respects reduced-motion settings.
- Modern beautiful menus: rounded surfaces, soft shadows, clear hierarchy, one
  accent color family, dark theme first (map pops), light theme supported.
- Real graphics, not mockups: the map must read as San Andreas — terrain relief,
  water, roads, city blocks, landmarks, day lighting, fog, shadows where the
  budget allows. Four simple shapes = failed stage, whatever the tests say.
- Typography: Persian-first UI font with proper shaping; Latin for code/IDs.
  RTL layout for Persian, LTR islands for code, coordinates and Pawn.

## Persian copy rules

- UI text is human Persian, written like a person talking to a friend who is
  building a server. No AI-sounding filler, no "completely offline for
  Windows…" style lines, no translated-from-English stiffness.
- Short labels, verbs first: «ماشین بذار», «خروجی بگیر», «تست بوت».
- Errors explain what happened and what to do next, in plain words.
- **Vertical letter-under-letter text is forbidden.** Any narrow container must
  wrap Persian correctly or truncate with ellipsis. This is screenshot-tested
  every visual stage (see `08-testing-contracts-property.md`).

## Authoring methods (each area its own)

| Area | Primary method | Also |
|---|---|---|
| Placement | drag on 3D map, gizmos, snap | numeric form, sentence |
| Jobs/factions | cards + form | timeline for shifts/ranks |
| Economy/shops | tables + cards | sentence rules |
| Missions/events | timeline | blocks, map waypoints |
| Dialogs/menus | visual form + live preview | code |
| Textdraws | 640×448 canvas editor | form, code |
| Logic/rules | sentence builder | blocks, direct code |
| Anything | AI agent chat + tools | — |

All methods edit the same IR through the Command Bus; switching method never
loses work and the other views update live.

## Interaction details

- Selection: click, box-select, layer filter, search-to-place. Inspector shows
  position/rotation numerically and edits issue commands (undoable).
- Placement helpers: ground snap (Z from map height data), align, duplicate,
  array/row placement, rotation steps, collision-ish spacing warnings.
- Camera: orbit/pan/zoom, WASD fly, bookmarks (Los Santos, San Fierro,
  Las Venturas, Grove Street, ...), double-click to fly to a place, minimap
  with teleport.
- Search everywhere: objects, vehicles, skins, places, systems, commands —
  Persian and English aliases.
- Keyboard-first where it matters: undo/redo, duplicate, delete, focus search,
  toggle panels. Shortcuts shown in tooltips.

## Beginner path

- First run: a living map, three friendly starting cards (شهر خالی، سرور RP
  آماده، از نمونه شروع کن), no account, no setup wall.
- Guided first export: place → validate → export → boot test, each step one
  clear button, progress animated, result in plain Persian.
- Templates are complete systems the user opens and deepens; every template
  explains itself in one human sentence.

## Accessibility and weak PCs

- Full keyboard navigation for panels/forms; visible focus rings; contrast AA.
- Quality tiers auto-detected: shadows/LOD/instancing scale down before FPS
  does. Budget details in `09-performance-weak-pc.md`.
- Screenshot QA gate every visual stage: real screenshots committed, checked
  for layout, Persian shaping, canvas share ≥90%, and "alive" look.

## Map navigation UX (stage 65)

- Quick navigation panel (top centre, Persian RTL): place search over the
  public place dataset only (no invented names/coords; source line points to
  `data/provenance.json`), teleport-to-node dropdown (IR nodes), camera
  bookmarks (max 5, localStorage `sanforge.cameraBookmarks.v1`), measure tool
  with two clicks and distance label. Minimap click teleport retained.
- Keyboard-first: `L` focuses place search, `M` toggles measure (Esc cancels),
  `B` saves current camera view, `F` flies to selected node; all controls are
  native focusable elements with labels/aria-pressed.
- Pure helpers in `src/lib/map/nav.ts` (place search, distance formatting,
  bookmark validation/cap) are unit-tested.
