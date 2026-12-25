# 05 — Deep RP systems

Every system below ships **complete and ready**, and **open**: the user (or the
AI agent) can open it, see its data, rules and code, and deepen it. No locked
black boxes. Each system is IR nodes + commands + codegen templates + validation
+ a Persian explanation of itself. Systems compose: a job pays into the economy,
a faction owns houses and vehicles, police arrest into prison, shops feed
inventory, missions grant items and money.

## System catalogue

### Accounts & characters
Registration/login (dialog flow), character slots, spawn selection, saving
(SQLite default/MySQL option), password hashing in generated code, admin levels,
ban/kick/mute tooling, playtime and stats.

### Jobs
Job definitions with ranks, paychecks, work points on the map, vehicles,
uniforms/skins, duty on/off, skill progression. Authoring: cards + map points
+ form. Examples ready-made: taxi, mechanic, trucker, farmer, delivery,
garbage, miner, fisher — each editable, each with Persian names.

### Factions
Faction types (police, medical, government, gang, mafia, news, mechanic
company...), ranks, permissions, HQ placement, faction vehicles, treasury,
member management, territory/turf zones on the map with capture rules.

### Economy
Money, bank accounts, ATMs placed on map, paycheck cycle, taxes, inflation
knobs, price tables, anti-dupe checks in generated code, economy simulator in
the editor (project income/outflow before export — validation, not vibes).

### Shops & businesses
Shop types (24/7, gun shop, clothes, food, car dealership, tuning), stock,
prices, owner profit, restock missions, business buying/selling, interiors
linked to entrances. Authoring: map placement + price table cards.

### Missions & events
Mission chains with waypoints, timers, objectives (go/collect/deliver/defend),
rewards; server events (race, derby, treasure hunt, gang war) with scheduling.
Authoring: timeline + map waypoints + sentence rules.

### Police & prison
Wanted stars, arrest flow, cuff/drag, jail cells placed in interiors, prison
time, bail, fines, police computer dialog, spike strips/roadblocks as placed
objects, dispatch messages.

### Houses & properties
House placement with interior choice, price, ownership, rent, keys/roommates,
furniture placement inside interior scene, house vehicles, break-in rules
(optional, off by default).

### Vehicles
Dealerships, ownership, keys, fuel, damage/repair, tuning, insurance, impound,
faction/job vehicle pools, parking spots on the map. Vehicle limit awareness
(2,000) in validation.

### Inventory & items
Item definitions, stacks, weight, usable items with effects, trading, dropping
pickups, backpack upgrades. Authoring: item cards + effect sentences.

### Menus, dialogs, textdraws
Visual dialog builder (list/input/message/tablist) with live preview and
4,096-char validation; menu builder; textdraw editor on the true 640×448
canvas with per-player/global budget meters (256 / 2,048 limits).

### World & atmosphere
Weather/time cycles, dynamic zones (gang zones, safe zones, no-drive zones),
checkpoints and race checkpoints, pickups, 3D text labels, map icons,
enter/exit markers, teleport points, custom interiors assembled from objects.

### Admin & moderation
Admin commands generated with permission levels, reports system, spectate,
freeze, jail, warn history, anti-cheat basics in generated code (money/weapon
checks, speed/teleport sanity) with honest limits explained.

## Authoring method per system

| System | Map | Form | Cards | Timeline | Sentence | Blocks | Code |
|---|---|---|---|---|---|---|---|
| Jobs/factions | ● | ● | ● | ○ | ○ | ○ | ● |
| Economy/shops | ● | ● | ● | | ● | ○ | ● |
| Missions/events | ● | ○ | ○ | ● | ● | ● | ● |
| Police/prison | ● | ● | ○ | | ● | ○ | ● |
| Houses/vehicles | ● | ● | ● | | ○ | ○ | ● |
| Inventory | | ● | ● | | ● | ○ | ● |
| Dialogs/textdraws | | ● | ○ | | | | ● |
| Logic/rules | | ○ | | ○ | ● | ● | ● |

● primary, ○ available. All methods write the same IR via commands.

## Depth rules

- Every number is editable; every default is sane for a fresh RP server.
- Every system has validation (e.g. job without paycheck point warns; shop
  without stock warns; faction without HQ warns).
- Every system generates readable Pawn the user owns; templates are starting
  points, not cages.
- Cross-system references are UUID-based and validated; deleting a shop that a
  mission references warns with the list of dependents.
- Persian names and messages by default, English toggle per project; generated
  player-facing text is human, not AI-sounding.
