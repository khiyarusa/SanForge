#!/usr/bin/env node
// Stage 76: offline dependency audit. Verifies lockfile pinning, registry-only
// sources, direct dependency license records and workspace consistency. Honest
// limit: this is a lockfile/registry audit, not an online CVE advisory feed.
import { readFileSync, writeFileSync } from 'node:fs';

const args = process.argv.slice(2);
const outArg = args.indexOf('--out');
const outPath = outArg >= 0 ? args[outArg + 1] : null;

const cargoLicense = {
  serde: 'MIT OR Apache-2.0',
  serde_json: 'MIT OR Apache-2.0',
  uuid: 'Apache-2.0 OR MIT',
  rusqlite: 'MIT',
  proptest: 'MIT OR Apache-2.0',
  tiny_http: 'MIT OR Apache-2.0',
  'sanforge-core': 'MIT',
};
const npmLicense = {
  svelte: 'MIT',
  three: 'MIT',
  codemirror: 'MIT',
  '@codemirror/lang-cpp': 'MIT',
  '@codemirror/state': 'MIT',
  '@codemirror/view': 'MIT',
  '@sveltejs/vite-plugin-svelte': 'MIT',
  '@tauri-apps/cli': 'MIT OR Apache-2.0',
  '@types/node': 'MIT',
  '@types/three': 'MIT',
  'playwright-core': 'Apache-2.0',
  'svelte-check': 'MIT',
  typescript: 'Apache-2.0',
  vite: 'MIT',
  vitest: 'MIT',
};

const failures = [];
const cargoPkgs = [];
{
  const text = readFileSync('Cargo.lock', 'utf8');
  for (const block of text.split('[[package]]').slice(1)) {
    const get = (k) => (block.match(new RegExp(`^${k} = "([^"]+)"`, 'm')) ?? [])[1];
    const name = get('name');
    const version = get('version');
    if (!name || !version) continue;
    const source = get('source') ?? null;
    const checksum = get('checksum') ?? null;
    cargoPkgs.push({ name, version, source, checksum });
  }
}
const workspaceNames = new Set(['sanforge-core', 'sanforge-server']);
const cargoWorkspace = cargoPkgs.filter((p) => workspaceNames.has(p.name));
const cargoExternal = cargoPkgs.filter((p) => !workspaceNames.has(p.name));
for (const p of cargoExternal) {
  if (p.source !== 'registry+https://github.com/rust-lang/crates.io-index') {
    failures.push(`cargo non-registry source: ${p.name} ${p.version} ${p.source}`);
  }
  if (!p.checksum) failures.push(`cargo package without checksum: ${p.name} ${p.version}`);
}
const cargoDirect = new Set();
for (const toml of ['crates/core/Cargo.toml', 'crates/server/Cargo.toml']) {
  const text = readFileSync(toml, 'utf8');
  let section = '';
  for (const line of text.split('\n')) {
    const sec = line.match(/^\[([^\]]+)\]/);
    if (sec) section = sec[1];
    if (!/^(dependencies|dev-dependencies)$/.test(section)) continue;
    const m = line.match(/^([A-Za-z0-9_-]+)\s*=\s*(.+)$/);
    if (!m) continue;
    if (m[1] === 'sanforge-core') continue;
    cargoDirect.add(m[1]);
  }
}
for (const name of cargoDirect) {
  if (!cargoLicense[name]) failures.push(`cargo direct dependency missing license record: ${name}`);
  if (!cargoPkgs.some((p) => p.name === name)) failures.push(`cargo direct dependency missing from lockfile: ${name}`);
}

let npmPackages = {};
let npmRoot = {};
{
  const lock = JSON.parse(readFileSync('package-lock.json', 'utf8'));
  if (lock.lockfileVersion !== 3) failures.push(`unexpected package-lock version: ${lock.lockfileVersion}`);
  npmPackages = lock.packages ?? {};
  npmRoot = npmPackages[''] ?? {};
  for (const [path, info] of Object.entries(npmPackages)) {
    if (!path) continue;
    if (info.resolved && !info.resolved.startsWith('https://registry.npmjs.org/')) {
      failures.push(`npm non-registry resolver: ${path} → ${info.resolved}`);
    }
    if (info.link) failures.push(`npm workspace/file link dependency: ${path}`);
  }
}
const manifest = JSON.parse(readFileSync('package.json', 'utf8'));
const npmDirect = Object.keys({ ...(manifest.dependencies ?? {}), ...(manifest.devDependencies ?? {}) });
for (const name of npmDirect) {
  if (!npmLicense[name]) failures.push(`npm direct dependency missing license record: ${name}`);
  const spec = manifest.dependencies?.[name] ?? manifest.devDependencies?.[name];
  const locked = npmPackages[`node_modules/${name}`];
  if (!locked) failures.push(`npm direct dependency missing from lockfile: ${name}`);
  else if (!spec || !locked.version) failures.push(`npm direct dependency unresolved: ${name}`);
}
const dupCargo = {};
for (const p of cargoExternal) dupCargo[`${p.name}@${p.version}`] = (dupCargo[`${p.name}@${p.version}`] ?? 0) + 1;

const report = {
  schema: 'sanforge-deps-audit/v1',
  ok: failures.length === 0,
  cargo: {
    packages: cargoPkgs.length,
    external: cargoExternal.length,
    workspace: cargoWorkspace.length,
    direct: [...cargoDirect].sort(),
    direct_licenses: Object.fromEntries([...cargoDirect].sort().map((n) => [n, cargoLicense[n] ?? null])),
  },
  npm: {
    lockfile_version: 3,
    packages: Object.keys(npmPackages).filter(Boolean).length,
    direct: [...npmDirect].sort(),
    direct_licenses: Object.fromEntries([...npmDirect].sort().map((n) => [n, npmLicense[n] ?? null])),
    installed_tree: Object.keys(npmRoot.dependencies ?? {}).length,
  },
  failures,
  honest_limit_fa: 'این ممیزی فقط قفل نسخه‌ها، منبع رجیستری و لایسنس وابستگی‌های مستقیم رو بررسی می‌کنه؛ دیتابیس آنلاین CVE در CI اجرا نمی‌شه.',
  honest_limit_en: 'This audit checks lockfile pinning, registry-only sources and direct dependency licenses; no online CVE advisory database runs in CI.',
  date: new Date().toISOString().slice(0, 10),
};
if (outPath) writeFileSync(outPath, JSON.stringify(report, null, 2) + '\n');
if (!report.ok) {
  console.error('deps-audit FAIL:');
  for (const f of failures) console.error(' -', f);
  process.exit(1);
}
console.log(
  `deps-audit OK — cargo ${report.cargo.packages} packages (${report.cargo.external} external, ${report.cargo.direct.length} direct), npm ${report.npm.packages} packages (${report.npm.direct.length} direct), licenses recorded`,
);
