#!/usr/bin/env node
// Stage 61: stages the macOS unsigned desktop release (.app portable zip + DMG)
// and writes the honest unsigned/not-notarized manifest.
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync, copyFileSync } from 'node:fs';
import { join } from 'node:path';
import { execFileSync } from 'node:child_process';
import { packZip } from './zip-pack.mjs';

const root = process.cwd();
const pkg = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'));
const version = pkg.version;
const out = join(root, 'release');
mkdirSync(out, { recursive: true });
const arch = process.env.SANFORGE_MACOS_ARCH || (process.arch === 'arm64' ? 'arm64' : 'x64');
const targetDir = join(root, 'src-tauri', 'target', 'release');
const macosDir = join(targetDir, 'bundle', 'macos');
const dmgDir = join(targetDir, 'bundle', 'dmg');
const apps = existsSync(macosDir) ? readdirSync(macosDir).filter((n) => n.endsWith('.app')) : [];
if (apps.length === 0) {
  console.error('stage-macos: no .app found under', macosDir);
  process.exit(1);
}
const appDir = join(macosDir, apps[0]);
const dmgs = existsSync(dmgDir) ? readdirSync(dmgDir).filter((n) => n.endsWith('.dmg')).map((n) => join(dmgDir, n)) : [];
if (dmgs.length === 0) {
  console.error('stage-macos: no .dmg found under', dmgDir);
  process.exit(1);
}
const dmg = dmgs[0];
const macosBinDir = join(appDir, 'Contents', 'MacOS');
const bins = existsSync(macosBinDir) ? readdirSync(macosBinDir) : [];
if (bins.length === 0) {
  console.error('stage-macos: no executable inside', macosBinDir);
  process.exit(1);
}
const exe = join(macosBinDir, bins[0]);

const stageRoot = join(out, `stage-macos-${arch}-${version}`);
const pkgName = `sanforge-${version}-macos-${arch}`;
const pkgDir = join(stageRoot, pkgName);
rmSync(stageRoot, { recursive: true, force: true });
mkdirSync(join(pkgDir, 'docs'), { recursive: true });
mkdirSync(join(pkgDir, 'examples', 'golden-rp'), { recursive: true });
cpSync(appDir, join(pkgDir, apps[0]), { recursive: true, verbatimSymlinks: true });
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
writeFileSync(join(pkgDir, 'README-FA.md'), `# SanForge — نسخهٔ مک (${arch}، بدون امضا)

اپ \`${apps[0]}\` را اجرا کن. این بیلد **امضا و notarize نشده**؛ بار اول روی اپ راست‌کلیک کن → Open، یا از System Settings → Privacy & Security → Open Anyway استفاده کن.

- بیلد بدون Developer ID و بدون notarization است؛ هیچ گواهی خریده یا جعل نشده.
- برنامه با \`--headless-serve --port 4815 --dist dist\` برای تست خودکار بدون پنجره هم اجرا می‌شود.
- هیچ دارایی راک‌استاری در بسته نیست؛ نقشهٔ واقعی فقط از پوشهٔ GTA خودت می‌خواند.
`);
writeFileSync(join(pkgDir, 'UNSIGNED.txt'), 'SanForge unsigned / not notarized macOS build\nSigned: false. Notarized: false. Ad-hoc linker signature only (if any).\nNo Apple Developer account, certificate or notarization was used.\n');
// Zip the staged folder on macOS with ditto so bundle exec bits/symlinks survive.
const zipPath = join(out, `${pkgName}.zip`);
if (process.platform === 'darwin') {
  execFileSync('ditto', ['-c', '-k', '--sequesterRsrc', '--keepParent', pkgDir, zipPath]);
} else {
  packZip(pkgDir, zipPath, pkgName);
}
const dmgOut = join(out, `${pkgName}.dmg`);
copyFileSync(dmg, dmgOut);
writeFileSync(join(out, 'macos-exe-path.txt'), `${exe}\n${join(pkgDir, 'dist')}\n`);
execFileSync(process.execPath, [
  join(root, 'scripts/release-package.mjs'),
  '--platform', `macos-${arch}`,
  '--version', version,
  '--out', out,
  '--asset', `portable=${zipPath}`,
  '--asset', `installer=${dmgOut}`,
], { stdio: 'inherit' });
console.log(JSON.stringify({ exe, dmg, dmgOut, zipPath, arch }));
