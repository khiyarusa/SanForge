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

---

# SanForge v2 security refresh — stage 76 (2026-12-27)

Re-audit after v2 stages 60–75 (unsigned Windows/macOS installers, real-map
polish, in-tool AI plans/audit, open.mp parity, project packs, sandboxed
plugin manager). Honest scope: no certificate/signing exists yet (owner item);
no real GTA installation exists in CI (synthetic fixtures only); the dependency
audit is offline lockfile/registry based (no online CVE advisory database).

## STRIDE refresh

| Threat | Surface | Mitigation (implemented) | Residual / honest limit |
|---|---|---|---|
| **S**poofing | AI provider / OS keyring | API key only in OS keyring (`SystemKeyStore`: `secret-tool`/`security`); no file fallback; key never serialized; provider errors redacted; `MemoryKeyStore` test-only via explicit env flag | Owner's machine security is out of scope; compromised OS keyring is not defended |
| **T**ampering | Project packs | `sanforge-pack/v1` SHA-256 hash over canonical payload; tampered payload/hash rejected `pack_hash_mismatch`; sandboxed preview never mutates; import requires `confirm:true` + server re-validation; `Command::ReplaceProject` atomic/undoable | Hash is integrity, not authorship; a pack has no trusted signature until signing certificates exist (owner item) |
| **T**ampering | Plugins/extensions | Declared `capabilities` non-empty; only typed non-destructive commands in `source_json` ≤32 KiB; approval before install; separate enable through `Command::ExtensionEnable`; unapproved enable rejected; blueprints applied only via Command Bus and undoable; `gta.read/write`, `keyring.read/write`, `network.request`, `fs.read/write`, `shell.exec`, `process.spawn`, `http.request`, `key.read` always denied | Declarative-only sandbox: no plugin code executes at all; templates/blueprints can still alter project content (undoable + visible) |
| **R**epudiation | Human/AI actions | All mutations logged in Command Bus history (actor human/AI); AI audit log export JSON/Markdown with redaction; plugin install/enable/disable/apply/remove audited (`extension.*`) | Local history is not tamper-evident against a local admin |
| **I**nformation disclosure | GTA folder, keys, exports | GTA folder opened read-only; cache outside repo/output; export scan (`security::export_security_scan`) covers open.mp + classic: banned asset extensions, secret markers, placeholder configs; pack export strips code fragments/extensions/favorites; `scripts/secret-scan.mjs` widened (Stripe/GitHub fine-grained/Slack/Google/npm/bearer/private keys, `.ipl/.ide`, suspicious credential filenames, unlabelled corpus fixtures) | No real GTA install here; parser fidelity proven on labelled synthetic fixtures only |
| **D**enial of service | Parsers, imports, fuzzing | Committed synthetic fuzz corpus (`crates/core/tests/fuzz_corpus/`: DFF/TXD/COL/IMG/IPL text+binary/JSON/command, 60+ cases) runs under `catch_unwind` with zero panics; size limits (packs ≤2 MiB, plugins ≤32 KiB, ≤32 commands); parse loops bounded by input length; 256-case proptests | No coverage-guided libFuzzer in CI (deterministic corpus + proptest only); huge real-world files beyond limits rejected |
| **E**levation of privilege | AI tools, plugins, web bridge | AI destructive/broad changes require explicit approval preview + per-session cap + instant stop; tool whitelist; no shell/fs/key tools; plugin sensitive caps always denied; dev HTTP bridge binds `127.0.0.1` only | Local dev bridge has no auth (single-user local app); Tauri IPC is the shipped desktop path |

## Fuzz corpus (committed, synthetic only)

- `crates/core/tests/fuzz_corpus/*.json` — generated by
  `scripts/gen-fuzz-corpus.mjs`; each file has `format:
  sanforge-fuzz-corpus/v1`, `fixture: true`, CC0 synthetic license and
  `note_fa`/`note_en`; no game files or Rockstar bytes.
- Targets: DFF chunks, TXD parser+decode, COL1–COL4 bounds, VER2 IMG
  directory, IPL text, binary IPL, project/pack JSON, typed commands.
- `security::fuzz_corpus_report()` executes the corpus under `catch_unwind`,
  records accepted/rejected/panics/max input per parser, is deterministic,
  exposed at `GET /api/security/status` and shown in the in-app Help card
  «امنیت و فازینگ» with FA/EN screenshots.
- CI: rust job explicitly runs `cargo test -p sanforge-core --test
  stage76_security` plus all tests.

## Dependency audit

- `scripts/deps-audit.mjs` (CI docs job) audits `Cargo.lock` +
  `package-lock.json`: registry-only sources, checksums for every external
  crate, lockfile v3, every direct dependency present in the lockfile and
  mapped to a recorded license, no file/git links. Current: cargo 93 packages
  (91 external, 6 direct), npm 127 packages (15 direct), all green.
- No new dependencies were added in stages 68–76.
- Honest limits: no online CVE/advisory database query in CI; transitive
  license texts remain upstream; release artifacts are unsigned (`signed:false`)
  and labelled honestly until Amin provides certificates.

## Export secret scan widened

- `security::find_secret_markers` + `scripts/secret-scan.mjs` now cover
  OpenAI-style `sk-`, Stripe `sk_live_`, GitHub `gh*_` and `github_pat_`,
  AWS `AKIA`, private key blocks, Slack `xox*`, Google `AIza`, npm `npm_`,
  `Authorization: Bearer` (20+ chars), banned asset extensions including
  `.ipl/.ide`, and fuzz-corpus fixture labelling.
- Core test `stage76_security` scans real open.mp + classic exports of the
  full-RP template, injects a synthetic secret into a user code fragment to
  prove detection, and verifies pack export strips code fragments/secrets.
