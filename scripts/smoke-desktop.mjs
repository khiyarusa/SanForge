#!/usr/bin/env node
// Stage 60/61/78: launches the packaged desktop binary in headless-serve mode,
// checks /api/health version + unsigned flags and the creator corner in the
// served frontend bundle. Works on Linux/macOS/Windows.
import { spawn } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';

const args = process.argv.slice(2);
const get = (name, def = '') => {
  const i = args.indexOf(`--${name}`);
  return i >= 0 && args[i + 1] ? args[i + 1] : def;
};
const exe = get('exe');
const dist = get('dist');
const port = Number(get('port', '4821'));
const expectedVersion = get('version');
if (!exe || !dist || !existsSync(exe)) {
  console.error('smoke-desktop: --exe and --dist required (exe must exist)');
  process.exit(2);
}
const child = spawn(exe, ['--headless-serve', '--port', String(port), '--dist', dist], {
  stdio: ['ignore', 'pipe', 'pipe'],
  env: { ...process.env, SANFORGE_KEYRING_BACKEND: 'memory', SANFORGE_PROJECT_DB: '' },
});
let log = '';
child.stdout.on('data', (d) => (log += d.toString()));
child.stderr.on('data', (d) => (log += d.toString()));
const url = `http://127.0.0.1:${port}`;
const deadline = Date.now() + 25000;
let health = null;
while (Date.now() < deadline) {
  try {
    const res = await fetch(`${url}/api/health`);
    if (res.ok) {
      health = await res.json();
      break;
    }
  } catch {
    /* starting */
  }
  await new Promise((r) => setTimeout(r, 200));
}
let ok = true;
const checks = {};
if (!health) {
  console.error('smoke-desktop FAIL: health endpoint never came up. log:', log);
  child.kill();
  process.exit(1);
}
checks.healthOk = health.ok === true;
checks.versionMatches = !expectedVersion || health.version === expectedVersion;
checks.signedFalse = health.signed === false && health.unsigned === true;
checks.primaryTarget = health.primaryTarget === 'open.mp';
try {
  const index = await (await fetch(`${url}/`)).text();
  const match = index.match(/assets\/(index-[^"']+\.js)/);
  let bundle = '';
  if (match) bundle = await (await fetch(`${url}/assets/${match[1]}`)).text();
  checks.creatorCorner = bundle.includes('ساختهٔ امین') || bundle.includes('Made by Amin');
  checks.unsignedNote = bundle.includes('unsigned');
} catch (e) {
  checks.frontendServed = false;
  console.error('frontend fetch failed', e);
}
for (const [k, v] of Object.entries(checks)) if (v === false) ok = false;
child.kill();
console.log(JSON.stringify({ ok, checks, version: health.version, platform: health.platform, arch: health.arch }, null, 2));
if (!ok) process.exit(1);
