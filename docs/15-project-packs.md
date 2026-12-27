# 15 — Project packs (stage 74)

Share/import packs are single JSON files with a **content hash signature**
("signed-by-hash") and mandatory provenance/license fields.

## Format (`sanforge-pack/v1`)

```json
{
  "format": "sanforge-pack/v1",
  "hash_alg": "sha256",
  "content_hash": "<64 hex>",
  "exported_by": "SanForge 2.0.0-beta.2",
  "payload": {
    "kind": "template | project",
    "title_fa": "…",
    "description_fa": "…",
    "license": "CC-BY-SA-4.0 | MIT | …",
    "source": "author / URL / dataset provenance",
    "author_fa": "…",
    "ir_version": 1,
    "ir": { "version": 1, "project": {…}, "nodes": {…}, "systems": {…} }
  }
}
```

- `content_hash` = SHA-256 of canonicalized JSON of `payload` (floats
  rounded to 4 decimals and whole numbers stored as integers so browser/JS
  JSON round-trips hash identically). Any edit to payload or hash is rejected
  with `pack_hash_mismatch` (Persian fix hint).
- Export (`POST /api/pack/export`) requires non-empty `license` and `source`
  (`pack_license_required`, `pack_source_required`). Personal
  `code_fragments`, `extensions`, catalog favorites/recent are stripped before
  hashing; packs contain scene/system data only.
- Import preview (`POST /api/pack/preview`) is sandboxed: never mutates the
  project and never executes code. It verifies format/hash/size (≤2 MiB),
  scans for unsafe fields (`script`, `shell`, `exec`, `base64`,
  `asset_data`, `binary_data`, `__proto__`), embedded `data:` blobs or
  game-asset references (`.dff/.txd/.img/.col/.wav/.mp3`), rejects code
  fragments/extensions (`pack_code_not_allowed`), migrates old IR versions,
  validates the full IR and diffs against the current project.
- Version migration: `ir_version` 0 payloads get defaults for
  `version/project/nodes/systems` without losing known fields; future
  versions are rejected (`pack_future_version`).
- Import apply (`POST /api/pack/import`) requires `confirm: true` and always
  runs `Command::ReplaceProject` on the Command Bus (atomic, marked in
  history, exact Undo). Preview must be valid; hash/validation are re-checked
  server-side.
- UI: Export & Test → «پک‌ها» (`PackPanel.svelte`, FA/EN): build/download/copy
  pack, file picker or paste, sandboxed preview with hash/IR version/diff/
  warnings/security checks, confirmation checkbox, import + Undo note.
- Tests: `crates/core/tests/stage74_packs.rs` (SHA-256 vectors, required
  provenance/license, determinism, tamper rejection, code/asset/unsafe-field
  rejection, confirm + import + undo, v0 migration + property test 32 cases,
  oversized/malformed rejection).
