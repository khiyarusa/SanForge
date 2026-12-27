# Release gate checklist — SanForge v2.0.0

## Automated gates (all green on the tagged commit)

- [x] Rust: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, all unit/integration/property/fuzz tests green (incl. stage-76 security corpus `stage76_security`).
- [x] Frontend: `npm run check` 0/0, `node scripts/i18n-audit.mjs` (55 catalog keys fa/en parity, 18/18 components lang-aware, 447 bilingual pairs), `npm test` (26 tests), `npm run build`, `npm run budget`, `npm run perf-gate` (dist 1753.4 KiB / JS 1463.3 KiB / entry 334.8 KiB / 9 chunks).
- [x] Security: `npm run secret-scan` clean (384 files, widened 9 rules + banned-asset check), `npm run deps-audit` lockfile/licence audit clean, no secrets or Rockstar assets in repo/exports/archives.
- [x] Golden slice + full RP golden project + world/textdraw/large-map/MySQL fixtures boot clean on open.mp v1.6.7.3218 (primary) and SA-MP classic 0.3.7-R2-2-1 (compatibility), 0 compiler warnings, `[SanForge] gamemode initialized` in logs (CI `boot` job).
- [x] Stage 60–77 screenshots + QA/i18n/a11y reports committed under `screenshots/`; canvas ≥ 90%, horizontal Persian labels, creator corner, no page errors; stage-77 fa/en dark/light, skip link, focus-visible, AA contrast, RTL/LTR mirroring.
- [x] Weak-PC budgets measured and enforced; core profile report recorded (stage 67); streaming/large-map and TXD/COL fixture evidence labelled synthetic fixtures (no real GTA data on CI).

## Packaging and release (stage 78 beta + stage 79 final)

- [x] Beta artifacts built from the stage-62 tag-driven pipeline for all three OS: Linux portable tar.gz, Windows unsigned NSIS setup + portable zip, macOS unsigned `.app` zip + DMG; per-platform manifests with `signed:false`, `notarized:false` and smoke evidence recorded.
- [x] Unified `release-manifest.json` + `SHA256SUMS`; checksums verified; archive banned-asset scan clean; `signed:false` verified before publish.
- [x] Installer/launch smoke on packaged Windows, macOS and Linux artifacts (`/api/health` version matches package version, `signed:false`, `primaryTarget: open.mp`, creator corner present, unsigned note in bundle); all installer budgets ≤ 60 MB.
- [x] Docs: README, CHANGELOG FA/EN, `docs/release-notes-v2.0.0.md` FA/EN, in-app help + copy audit, `docs/11-release-packaging.md`, `docs/07-tools-versions-licenses.md`, `data/provenance.json`, `docs/security-audit.md`.
- [x] `v2.0.0` tag on the green-CI commit; public GitHub Release with Linux + Windows + macOS assets, per-platform manifests, `release-manifest.json` (signed:false) and `SHA256SUMS`.
- [x] `PROGRESS.md` ledger updated with commits, CI runs, release runs, checksums, boot/screenshot/budget evidence.

## Owner-only items (not done by the builder — honest)

- [ ] Code-signing certificates for Windows (Authenticode) and macOS (Developer ID + notarization): owner Amin provides certificates; the builder never buys, starts or fakes signing. All v2 installers ship unsigned and are labelled `signed:false` / `UNSIGNED.txt`.
- [ ] Real GTA installation end-to-end check on Amin's own machine (read-only real-map DFF/TXD/COL mode): CI only has labelled synthetic fixtures; no pirated GTA or Rockstar assets exist in the repo or CI.
- [ ] Optional final visual/UX sign-off by Amin on the v2 screenshots (v2 has no visual gate; screenshots are evidence only).
