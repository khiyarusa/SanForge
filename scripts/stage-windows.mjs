#!/usr/bin/env node
// Stage 60: stages the Windows desktop release (portable zip + NSIS installer)
// from Tauri build output and writes the honest unsigned manifest.
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync, copyFileSync } from 'node:fs';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { packZip } from './zip-pack.mjs';

const root = process.cwd();
const pkg = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
const version = pkg.version;
const out = join(root, 'release');
mkdirSync(out, { recursive: true });

function walk(dir, filter, outFiles = []) {
  if (!existsSync(dir)) return outFiles;
  for (const name of readdirSync(dir)) {
    const p = join(dir, name);
    let st;
    try { st = statSync(p); } catch { continue; }
    if (st.isDirectory()) {
      if (name === 'deps' || name === 'build' || name === 'incremental' || name === 'bundle') continue;
      walk(p, filter, outFiles);
    } else if (filter(p)) outFiles.push({ p, mtime: st.mtimeMs, size: st.size });
  }
  return outFiles;
}

const releaseDir = join(root, 'src-tauri', 'target', 'release');
const exes = walk(releaseDir, (p) => /\.exe$/i.test(p) && !/build-script|uninstall/i.test(p))
  .sort((a, b) => b.mtime - a.mtime);
if (exes.length === 0) {
  console.error('stage-windows: no built exe found under', releaseDir);
  process.exit(1);
}
const exe = exes[0].p;
const nsisDir = join(releaseDir, 'bundle', 'nsis');
const installers = existsSync(nsisDir)
  ? readdirSync(nsisDir).filter((n) => /setup\.exe$/i.test(n)).map((n) => join(nsisDir, n))
  : [];
if (installers.length === 0) {
  console.error('stage-windows: no NSIS installer found under', nsisDir);
  process.exit(1);
}
const installer = installers[0];

const stageRoot = join(out, `stage-windows-${version}`);
const pkgName = `sanforge-${version}-windows-x64`;
const pkgDir = join(stageRoot, pkgName);
rmSync(stageRoot, { recursive: true, force: true });
mkdirSync(join(pkgDir, 'docs'), { recursive: true });
mkdirSync(join(pkgDir, 'examples', 'golden-rp'), { recursive: true });
copyFileSync(exe, join(pkgDir, 'SanForge.exe'));
cpSync(join(root, 'dist'), join(pkgDir, 'dist'), { recursive: true });
for (const f of ['README.md', 'CHANGELOG.md']) {
  if (existsSync(join(root, f))) copyFileSync(join(root, f), join(pkgDir, f));
}
for (const f of ['07-tools-versions-licenses.md', '11-release-packaging.md', 'release-checklist.md', 'security-audit.md', 'release-notes-v2.0.0.md']) {
  if (existsSync(join(root, 'docs', f))) copyFileSync(join(root, 'docs', f), join(pkgDir, 'docs', f));
}
if (existsSync(join(root, 'crates/core/tests/fixtures/full_rp.json'))) {
  copyFileSync(join(root, 'crates/core/tests/fixtures/full_rp.json'), join(pkgDir, 'examples/golden-rp/project.json'));
}
if (existsSync(join(root, 'data/provenance.json'))) {
  copyFileSync(join(root, 'data/provenance.json'), join(pkgDir, 'docs/provenance.json'));
}
writeFileSync(join(pkgDir, 'README-FA.md'), `# SanForge — نسخهٔ ویندوز (x64، بدون نصب)

این بسته قابل حمل است: \`SanForge.exe\` را اجرا کن تا پنجرهٔ برنامه باز شود. پوشهٔ \`dist/\` هم برای حالت وب/اسموک همراه است.

- بیلد **امضا نشده (unsigned)** و notarize نشده است. ویندوز اسمارت‌اسکرین ممکن است هشدار بدهد: «More info» → «Run anyway».
- هیچ دارایی راک‌استاری در بسته نیست؛ حالت نقشهٔ واقعی فقط از پوشهٔ GTA خودت می‌خواند.
- برای تست سریع بدون پنجره: \`SanForge.exe --headless-serve --port 4815 --dist dist\` سپس \`http://127.0.0.1:4815/api/health\`.
`);
writeFileSync(join(pkgDir, 'UNSIGNED.txt'), 'SanForge unsigned build / نسخهٔ امضانشده\nSigned: false. Notarized: false.\nNo code-signing certificate was bought, started or faked.\n');
const zipPath = join(out, `${pkgName}-portable.zip`);
packZip(pkgDir, zipPath, pkgName);
const installerOut = join(out, `${pkgName}-setup.exe`);
copyFileSync(installer, installerOut);
execFileSync(process.execPath, [
  join(root, 'scripts/release-package.mjs'),
  '--platform', 'windows-x64',
  '--version', version,
  '--out', out,
  '--asset', `portable=${zipPath}`,
  '--asset', `installer=${installerOut}`,
], { stdio: 'inherit' });
console.log(JSON.stringify({ exe, installer, zipPath, installerOut }));
