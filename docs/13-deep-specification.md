# 13 — Deep specification: IR node & command catalogue

One IR, one Command Bus. Every authoring method (3D placement, form, sentence, timeline, card, block, direct code) and the in-tool AI are views/clients over these nodes and commands. open.mp primary; SA-MP classic compatibility per capability tag.

## IR nodes

### Placement.Object
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.Vehicle
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.Pickup
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.Checkpoint
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.RaceCheckpoint
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.Spawn
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.Class
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.NPC
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.Actor
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.MapIcon
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.TextLabel3D
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.EnterExit
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Placement.Teleport
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Zone.Gang
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Zone.Safe
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Zone.NoDrive
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Zone.Streaming
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Interior
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### House
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Business
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Shop
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Job
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### JobRank
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Faction
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### FactionRank
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Turf
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### VehiclePool
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Dealership
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Item
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### InventoryRule
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Dialog
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Menu
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Textdraw
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### TextdrawPlayer
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Mission
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### MissionStep
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Event
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Race
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### EconomyTable
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### PriceTable
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### BankPoint
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### ATM
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### PrisonCell
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### PolicePoint
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### HospitalPoint
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### GaragePoint
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### TuningPoint
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Rule.Sentence
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Rule.Block
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### CodeFragment
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### TemplateInstance
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### ExtensionRef
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### AccountConfig
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### AdminConfig
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### WeatherCycle
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### AmbienceZone
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Prefab
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Layer
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.

### Bookmark
- Stable UUID identity; display name separate; references by UUID only.
- Capability tags: `openmp: native|fallback|unsupported`, `classic: native|fallback|plugin|unsupported`.
- Validation: coordinate range -3000..+3000 where spatial; ID ranges per catalog (objects ~15702, vehicles 212 models, skins 0-311); limit budgets (1000 objects, 2000 vehicles, 320 classes, 2048/256 textdraws, 4096 dialog chars).
- Codegen: deterministic emission for open.mp first, classic via compatibility layer; golden-tested.
- Authoring: at least one visual method + form + code view; AI can propose changes as transactions.


## Commands

### CreateNode
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### DeleteNode
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### MoveNode
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### RotateNode
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### RenameNode
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetProperty
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### DuplicateNode
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### GroupNodes
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetLayer
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### AddReference
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### RemoveReference
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetDialogField
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetTextdrawElement
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetPrice
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetPaycheck
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### AddMissionStep
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### ReorderSteps
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetRule
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetCodeFragment
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### ApplyTemplate
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetTargetOption
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### SetDatabaseOption
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### ImportDataset
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### ProposeTransaction
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### ApproveTransaction
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### Undo
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.

### Redo
- Typed, serializable; declares requires (preconditions, no mutation on failure) and ensures (postconditions + exact inverse for Undo).
- Composes into atomic transactions; human gestures coalesce; AI changes always preview+approval+Undo.
- Emits change events with affected UUIDs; history entry records actor (human/AI), summary in Persian, timestamp.
- Property test: apply then inverse restores exact prior IR; failing command mid-transaction leaves IR untouched.


## Smart tricks (locked into design)

- **Golden gamemode:** reference project boots on open.mp and classic in CI; regressions are diffs, not surprises.
- **Validate before code:** limits/references/economy/dialog sizes checked on IR; codegen only sees valid projects.
- **One source of truth:** IR only; views never hold private copies of project state.
- **Visual gate:** screenshots every visual stage; stage 09 hard stop for Amin.
- **Boot, don't just compile:** pinned server boot + log assertion for every export profile.
- **Compat manifest:** every classic fallback/warning listed before export; nothing silent.
- **Transaction everything:** human and AI changes share preview/undo/history machinery.
