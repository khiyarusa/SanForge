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
