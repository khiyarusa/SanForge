# 16 — Plugin manager (sandboxed, stage 75)

Plugins are declarative manifests stored in the project IR
(`systems.extensions: ExtensionRef[]`). The manager lives in Export & Test →
«افزونه‌ها» / Plugins (`src/components/PluginManager.svelte`).

## Manifest

- `extension_id` — ASCII slug up to 64 chars (`a-z0-9_-`).
- `name_fa` — human name shown in the list.
- `capabilities` — declared permissions. Must be non-empty; every declared
  capability must be in the safe whitelist:
  - `command.propose` — apply typed SanForge commands through the Command Bus
  - `template.apply` — apply built-in templates
  - `scene.inspect` — read scene summary
  - `catalog.search` — search the public catalog
- `approved` / `enabled` — set by the manager, never trusted from imported
  JSON.
- `source_json` — declarative blueprint `{"commands":[ ...Command ]}` ≤ 32 KiB.
  Only typed non-destructive commands are accepted (no code, scripts, shell,
  network, file or asset payloads).

## Sandbox rules

- All safe capabilities require **explicit user approval** before install;
  installing stores the plugin `approved:true, enabled:false`. Enabling is a
  separate explicit action through `Command::ExtensionEnable`, which refuses
  unapproved plugins (`extension_enable_unapproved`). Disabling is always
  allowed. Both are Command-Bus transactions (undoable).
- **Always blocked** (denied even if declared): `gta.read`, `gta.write`,
  `keyring.read`, `keyring.write`, `network.request`, `fs.read`, `fs.write`,
  `shell.exec`, `process.spawn`, `http.request`, `key.read`. Plugins can never
  touch the user's GTA folder, OS keyring/API keys, filesystem, network or
  shell; there is no code execution path in the plugin runtime — blueprints
  are deserialized into the typed `Command` enum only.
- Applying a blueprint requires the plugin to be approved and enabled; the
  whole transaction is validated by the Command Bus and can be undone with
  Ctrl+Z. Destructive commands and >32 commands are rejected at validation.
- GTA data / map coordinates are never invented or bundled by plugins.

## Server API (127.0.0.1 dev bridge, same Rust core as Tauri)

- `GET /api/extensions/catalog` — permission catalog (safe + blocked, FA/EN).
- `POST /api/extensions/preview` — validate manifest, list declared
  permissions and approval requirement; never mutates state.
- `POST /api/extensions/install` — requires `confirm:true`; runs
  `Command::ExtensionSet` through the Command Bus, audits `extension.install`.
- `POST /api/extensions/enable|disable` — `Command::ExtensionEnable` through
  the bus, audited; enable refuses unapproved plugins.
- `POST /api/extensions/apply` — applies blueprint commands through the bus,
  audited `extension.apply`, undoable.
- `POST /api/extensions/remove` — `Command::ExtensionDelete` through the bus.
- Existing `POST /api/extensions/propose` (AI-initiated) still queues a pending
  proposal for explicit approval; after approval the plugin is installed
  disabled and must be enabled explicitly.

## Tests

- `crates/core/tests/stage75_plugins.rs`: permission catalog, denied
  sensitive capabilities (GTA folder / keyring / network / fs / shell),
  approval-before-install/enable, Command Bus apply + undo, sandbox escape
  attempts (script/non-typed/destructive/oversized/bad id/missing permissions),
  and a 256-case proptest over manifest capabilities/bytes asserting no panics
  and the approval invariant.
- Existing `ai.rs` extension sandbox tests extended by the new manifest rules.
- Screenshots: `screenshots/stage-75/` (preview, installed disabled, applied
  via bus, EN panel) + `report.json`; labelled fixture blueprint, no real GTA
  data.
