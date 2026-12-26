# Release gate checklist — SanForge v1.0.0

- [x] Rust: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, all unit/integration/property/fuzz tests green.
- [x] Frontend: `npm run check` 0/0, `npm test`, `npm run build`, `npm run budget`, `npm run perf-gate`.
- [x] Security: `npm run secret-scan` clean; sandbox/keyring tests green.
- [x] Golden slice + full RP golden project boot clean on open.mp v1.6.7.3218 (primary) and SA-MP classic 0.3.7-R2-2-1 (compatibility), 0 compiler warnings, `[SanForge] gamemode initialized` in logs.
- [x] Large-map fixture (850 objects + streaming layer) boots both targets clean.
- [x] Stage 09–59 screenshots + QA reports committed under `screenshots/`; canvas ≥ 90%, horizontal Persian labels, creator corner, no page errors.
- [x] Weak-PC budgets measured: dist 1566 KiB / JS 1317 KiB / entry 223 KiB; low tier draw calls 17, triangles 24.9k, FPS evidence recorded; perf smoke 28 draw calls / 45.4k tris.
- [x] Licenses/provenance: `docs/07-tools-versions-licenses.md`, `data/provenance.json`, `docs/security-audit.md`; no Rockstar assets.
- [x] Docs: README, CHANGELOG FA/EN, release notes FA/EN, in-app help + copy audit.
- [x] Release artifact: Linux portable tar.gz built under 60 MB budget, SHA256SUMS, unsigned labelled honestly.
- [x] PROGRESS ledger updated with commits, CI runs, boot/screenshot/budget evidence.
