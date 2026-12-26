#!/usr/bin/env node
// Stage 62: merges per-platform manifests into one release-manifest.json plus
// SHA256SUMS, verifies every checksum and enforces honest unsigned metadata.
import { createHash } from 'node:crypto';
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { basename, join } from 'node:path';

const args = process.argv.slice(2);
const get = (name, def = '') => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};
const version = get('version');
const tag = get('tag');
const commit = get('commit', process.env.GITHUB_SHA || '');
const out = get('out', 'release');
if (!version || !tag) {
  console.error('release-finalize: --version and --tag required');
  process.exit(2);
}
const files = readdirSync(out);
const platformManifests = files.filter((f) => /^manifest-.*\.json$/.test(f)).map((f) => JSON.parse(readFileSync(join(out, f), 'utf8')));
if (platformManifests.length === 0) {
  console.error('release-finalize: no manifest-<platform>.json found in', out);
  process.exit(1);
}
const pinsSource = readFileSync('crates/core/src/lib.rs', 'utf8');
const pin = (name, fallback) => {
  const m = pinsSource.match(new RegExp(`pub const ${name}: &str = "([^"]+)"`));
  return m ? m[1] : fallback;
};
const assets = [];
const platforms = [];
for (const m of platformManifests) {
  if (m.version !== version) {
    console.error(`release-finalize: manifest version ${m.version} != ${version}`);
    process.exit(1);
  }
  if (m.signed !== false || m.notarized !== false) {
    console.error(`release-finalize: manifest for ${m.platform} is not honestly unsigned`);
    process.exit(1);
  }
  platforms.push({ platform: m.platform, signed: m.signed, notarized: m.notarized, assets: m.assets.length });
  for (const a of m.assets) {
    const p = join(out, a.file);
    if (!existsSync(p)) {
      console.error(`release-finalize: missing asset ${a.file}`);
      process.exit(1);
    }
    const data = readFileSync(p);
    const sha256 = createHash('sha256').update(data).digest('hex');
    if (sha256 !== a.sha256) {
      console.error(`release-finalize: checksum mismatch for ${a.file}`);
      process.exit(1);
    }
    assets.push({ ...a, platform: m.platform, size_bytes: statSync(p).size, sha256 });
  }
}
assets.sort((a, b) => a.file.localeCompare(b.file));
const manifest = {
  name: 'SanForge',
  version,
  tag,
  commit,
  signed: false,
  notarized: false,
  signing_note_fa: 'همهٔ بسته‌ها امضا و notarize نشده‌اند؛ تا وقتی امین گواهی امضا تهیه کند صادقانه unsigned برچسب می‌خورند. هیچ گواهی خریده یا جعل نشده.',
  signing_note_en: 'All installers are unsigned and not notarized. Signing is an owner item; no certificate was bought, started or faked.',
  pins: {
    openmp: pin('OPENMP_SERVER_VERSION', 'v1.6.7.3218'),
    pawncc: pin('PAWNCC_VERSION', '3.10.10'),
    sampctl: pin('SAMPCTL_VERSION', '1.17.0'),
    streamer: pin('STREAMER_VERSION', 'v2.9.6'),
    sscanf: pin('SSCANF_VERSION', 'v2.13.8'),
    crashdetect: pin('CRASHDETECT_VERSION', 'v4.22'),
    tauri: '2.2.5',
    tauri_cli: '2.13.1',
  },
  platforms,
  assets,
  excludes_rockstar_assets: true,
  no_secrets_in_repo: true,
  boot_evidence: 'CI boot job: open.mp primary + SA-MP classic + full RP golden fixture',
};
writeFileSync(join(out, 'release-manifest.json'), JSON.stringify(manifest, null, 2) + '\n');
const sums = assets.map((a) => `${a.sha256}  ${basename(a.file)}`).join('\n') + '\n';
writeFileSync(join(out, 'SHA256SUMS'), sums);
// self-verify
for (const line of sums.trim().split('\n')) {
  const [hash, file] = line.split(/\s+/);
  const actual = createHash('sha256').update(readFileSync(join(out, file))).digest('hex');
  if (actual !== hash) {
    console.error(`release-finalize: SHA256SUMS verify failed for ${file}`);
    process.exit(1);
  }
}
console.log(JSON.stringify({ ok: true, version, tag, assets: assets.length, sha256sums: sums.trim().split('\n').length }));
