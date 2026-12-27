# 11 — Release and packaging

- **Platforms:** Windows first (where SAMP users are), Linux second, macOS if
  demand appears. Tauri bundles per platform; installer ≤60 MB budget.
- **Signing:** unsigned builds labelled honestly until Amin provides signing
  certificates (owner item). Never claim signed when not.
- **Versioning:** semver; changelog in human Persian + English; export manifest
  records SanForge version + pinned toolchain versions.
- **Release contents:** installer, portable zip, README-FA, sample project
  (golden gamemode source project), licenses file with every dependency and
  dataset provenance.
- **No game assets** in any artifact. Server binaries are downloaded by the
  boot-test harness from pinned official releases, not bundled, unless license
  terms clearly allow bundling and Amin approves.
- **Update channel:** optional in-app update check; user can disable; updates
  never break project files (IR migrations tested per release).
- **Release gate:** golden gamemode boots on open.mp (primary) and classic;
  screenshot set refreshed; weak-PC budget evidence recorded; PROGRESS updated.

## Verified v1.0.0 pipeline (stage 51/57/59)

- Script: `scripts/build-release.sh` → builds `dist/`, release bins
  (`sanforge-server`, `sanforge-boot`, `sanforge-export`), docs/licenses,
  golden RP project and SHA256SUMS into `release/sanforge-<version>-linux-x64.tar.gz`
  with `release/release-manifest.json` (`signed: false`, honest note).
- Size budget enforced by the script (≤60 MB). No server binaries or Rockstar
  assets are baked into exports; the portable build contains only SanForge's
  own code and the pinned public map docs/provenance.
- Update check: optional explicit button in Help panel → `GET /api/update/check`
  returns current version + GitHub releases URL; no automatic network call.
- Tauri desktop installer config is kept in `src-tauri/` (Windows first);
  building signed installers requires the Tauri bundler and Amin's signing
  certificate, so the portable build is labelled unsigned.

## v2 desktop packaging (stages 60+)

- The Tauri 2 desktop shell (`src-tauri/`) embeds the exact same Rust HTTP
  bridge (`sanforge-server::spawn_server`) and loads the built Svelte UI; it
  injects the random local API port before page scripts run. `--headless-serve`
  lets CI smoke-test the packaged binary (`scripts/smoke-desktop.mjs`).
- Windows CI (`desktop-windows` job on `windows-latest`) builds
  `npx tauri build --bundles nsis` unsigned, stages
  `sanforge-<ver>-windows-x64-portable.zip` + `sanforge-<ver>-windows-x64-setup.exe`
  with `scripts/stage-windows.mjs`, writes `manifest-windows-x64.json`
  (`signed:false`, `notarized:false`), smokes health/version/creator-corner and
  enforces the 60 MB installer budget. No certificate is bought, started or faked.
- Headless smoke on the packaged exe checks `/api/health` (`version`, `signed:false`,
  `primaryTarget: open.mp`) and serves the built bundle containing the creator corner.

## macOS unsigned app + DMG (stage 61)

- CI `desktop-macos` job on `macos-latest` builds
  `npx tauri build --bundles app,dmg` with no Apple Developer account and no
  notarization. `scripts/stage-macos.mjs` stages
  `sanforge-<ver>-macos-<arch>.zip` (ditto preserves bundle exec bits/symlinks),
  DMG, `manifest-macos-<arch>.json` (`signed:false`, `notarized:false`; ad-hoc
  linker signing only if the toolchain applies it), and smokes the packaged
  app binary via `--headless-serve` (health/version/creator corner).
- Gatekeeper instructions (FA+EN) are shown in Help: right-click SanForge.app →
  Open, or System Settings → Privacy & Security → Open Anyway. No Apple
  account/certificate/notarization was used.

## Multi-platform release pipeline v2 (stage 62)

- `.github/workflows/release.yml` is tag-driven (`v*`) and also supports
  `workflow_dispatch` with a tag. Jobs: `linux` (portable tar.gz), `windows`
  (unsigned NSIS + portable zip), `macos` (unsigned `.app` zip + DMG); each runs
  secret-scan, builds, stages with `scripts/release-package.mjs` and uploads
  per-platform manifest + smoke evidence.
- `finalize` merges `manifest-<platform>.json` into one `release-manifest.json`
  (`signed:false`, `notarized:false`, version, tag, commit, toolchain pins
  parsed from `crates/core/src/lib.rs`, asset hashes/sizes), writes
  `SHA256SUMS`, verifies checksums, rejects banned asset extensions inside
  archives, creates/updates a draft GitHub Release idempotently.
- `publish` verifies checksums + unsigned flags then publishes the release
  (`gh release edit --draft=false`). Re-running on the same tag is idempotent.
- Build/test/verification evidence is recorded in `PROGRESS.md` under the stage
  62/78/79 entries.

## v2.0.0 beta + final releases (stages 78–79)

- Version bumped to `2.0.0-beta.2` for the stage-78 beta tag and `2.0.0` for the
  stage-79 final tag; `scripts/version-check.mjs` gates all manifests (package,
  lockfile, Cargo workspace/tauri, golden generators, Help fallback) in CI docs
  job.
- The release workflow now creates/updates the draft release with
  `docs/release-notes-v2.0.0.md` (`--notes-file`) so the public release body
  carries the full FA/EN notes; Linux/Windows/macOS packages also include
  `release-notes-v2.0.0.md` in `docs/`.
- Beta evidence (stage 78): tag `v2.0.0-beta.2` from the green-CI stage-78
  commit; Release workflow built all three OS artifacts and ran packaged-app
  smoke tests; published unsigned release with `SHA256SUMS`,
  `release-manifest.json` and per-platform manifests.
- Final evidence (stage 79): tag `v2.0.0` from the green-CI stage-79 commit;
  public GitHub Release with Linux + Windows + macOS assets, checksums,
  `signed:false` manifest; owner-only items (code-signing certificates, real
  GTA-folder check on Amin's machine) remain listed honestly in
  `docs/release-checklist.md`.
