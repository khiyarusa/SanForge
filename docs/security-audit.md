# Security & privacy audit — SanForge v1.0.0 (stage 54)

## Key handling
- AI API key lives only in the OS keyring (`SystemKeyStore`: Linux
  `secret-tool` libsecret, macOS `security`). There is no file fallback in
  production and the key is never serialized to project JSON, exports, logs or
  HTTP responses.
- `AiSettings`/state endpoints expose only `key_configured: boolean`.
- Provider calls pass the key through curl stdin config (never argv, never
  shell interpolation); errors are redacted (`redact_secret`).
- UI clears the key input immediately after saving and uses `type=password`.
- Test-only `MemoryKeyStore` requires explicit `SANFORGE_KEYRING_BACKEND=memory`
  in an ephemeral local fixture run; no key is persisted or committed.

## AI agent safety
- All mutations go through `CommandBus`; `command.propose`/`code.propose`
  transactions are `Actor::Ai` and marked in history.
- Destructive/broad changes (`remove/delete`, overwriting non-empty user code,
  >5 existing nodes or >8 commands, full project replace) become pending
  proposals with Persian preview lists and need explicit approve; reject is a
  no-op.
- Per-session cost cap enforced in `AiSession::add_usage`; exceeding it stops
  the agent; immediate stop endpoint + UI abort/resume; mid-loop stop checked
  before every provider/tool step (server is thread-per-request so stop is
  handled while a provider call is in flight).
- Tool whitelist enforced; unknown tools denied. No shell/fs/key tools exist.

## Extension/template sandbox
- Manifest capability whitelist only; tests reject `fs.read`, `key.read`,
  `http.request`, `shell`, oversized payloads, non-JSON/script payloads,
  non-typed commands, destructive commands, >32 commands.
- Install always requires explicit approval (`propose_extension`), one-click
  removal via `ExtensionDelete` through the bus and audit log.

## Exports & secrets
- Export scan test verifies generated packages contain no `.dff/.txd/.img/.col`
  files, no private keys/tokens, and leave `CHANGE_ME_BEFORE_PUBLIC` /
  `sf_dev_only` placeholders rather than real credentials.
- `scripts/secret-scan.mjs` runs in CI over repository files: fails on
  key-like patterns (`sk-…`, `ghp_…`, `AKIA…`, private key blocks) and banned
  asset extensions; current result: 280 files checked, clean.
- GTA folder reader is read-only; texture cache lives outside repo/export;
  COL/DFF/TXD parsers are bounds-checked and fuzzed in `fuzz_edges.rs`.

## Dependencies
- Rust core: serde, serde_json, uuid, rusqlite (bundled SQLite), proptest (dev)
  — all permissive MIT/Apache-compatible, pinned in Cargo.lock.
- Frontend: svelte, three, codemirror + @codemirror/*, vite, playwright-core +
  vitest/svelte-check (dev) — MIT/Apache-2.0/BSD, pinned in package-lock.json.
- No telemetry, no default network calls; user-initiated AI provider and
  optional update link only. Boot toolchain binaries are downloaded by the
  setup script with pinned sha256 and are not committed/bundled in exports.
