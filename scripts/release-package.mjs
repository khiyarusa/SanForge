#!/usr/bin/env node
// Stage 60/61/62: assembles an unsigned release manifest for one platform.
// Usage:
//   node scripts/release-package.mjs --platform windows-x64 --version 1.0.0 \
//     --out release --asset "portable=path/to.zip" --asset "installer=path/to/setup.exe" \
//     --type "portable=portable-zip" --type "installer=nsis"
// Computes sha256 for each asset and writes/merges release/manifest-<platform>.json
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, statSync, writeFileSync, existsSync } from 'node:fs';
import { basename, join } from 'node:path';

const args = process.argv.slice(2);
const get = (name, def = '') => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};
const getAll = (name) => {
  const out = [];
  for (let i = 0; i < args.length; i += 1) if (args[i] === `--${name}` && args[i + 1]) out.push(args[i + 1]);
  return out;
};
const platform = get('platform');
const version = get('version');
const outDir = get('out', 'release');
const maxMb = Number(get('max-mb', '60'));
if (!platform || !version) {
  console.error('release-package: --platform and --version are required');
  process.exit(2);
}
mkdirSync(outDir, { recursive: true });
const assets = [];
let failure = false;
for (const spec of getAll('asset')) {
  const [role, ...rest] = spec.split('=');
  const file = rest.join('=');
  if (!existsSync(file)) {
    console.error(`release-package: missing asset ${file}`);
    failure = true;
    continue;
  }
  const data = readFileSync(file);
  const size = statSync(file).size;
  const sha256 = createHash('sha256').update(data).digest('hex');
  if (size > maxMb * 1024 * 1024) {
    console.error(`release-package: ${basename(file)} size ${size} exceeds ${maxMb} MB budget`);
    failure = true;
  }
  assets.push({ role, file: basename(file), size_bytes: size, sha256 });
}
if (failure || assets.length === 0) process.exit(1);
const manifest = {
  version,
  platform,
  signed: false,
  notarized: false,
  signing_note_fa: 'این بیلد امضا و notarize نشده؛ تا وقتی امین گواهی امضا تهیه کند صادقانه unsigned برچسب می‌خورد. خرید یا جعل امضا انجام نشده.',
  signing_note_en: 'Unsigned and not notarized. Signing is an owner item; no certificate was bought, started or faked.',
  assets,
  excludes_rockstar_assets: true,
};
const path = join(outDir, `manifest-${platform}.json`);
writeFileSync(path, JSON.stringify(manifest, null, 2) + '\n');
console.log(JSON.stringify(manifest));
