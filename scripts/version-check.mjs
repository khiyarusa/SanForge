#!/usr/bin/env node
// Stage 79: version-consistency gate — 2.0.0 everywhere.
// Reads package.json as the source of truth and checks every manifest,
// desktop config, Cargo workspace member, lockfile and golden generator.
import { readFileSync } from 'node:fs';

const args = process.argv.slice(2);
const expectIdx = args.indexOf('--expect');
const expect = expectIdx >= 0 ? args[expectIdx + 1] : null;
const pkg = JSON.parse(readFileSync('package.json', 'utf8'));
const version = pkg.version;
const failures = [];
const check = (label, actual, expected) => {
  if (actual !== expected) failures.push(`${label}: ${actual} != ${expected}`);
};
check('package.json', version, version);
if (expect) check('expected version', version, expect);
const lock = JSON.parse(readFileSync('package-lock.json', 'utf8'));
check('package-lock.json version', lock.version, version);
check('package-lock.json root version', lock.packages?.['']?.version, version);
const cargo = readFileSync('Cargo.toml', 'utf8');
const cargoVer = cargo.match(/^version = "([^"]+)"$/m)?.[1] ?? '';
check('Cargo.toml workspace version', cargoVer, version);
const tauriCargo = readFileSync('src-tauri/Cargo.toml', 'utf8');
const tauriCargoVer = tauriCargo.match(/^version = "([^"]+)"$/m)?.[1] ?? '';
check('src-tauri/Cargo.toml version', tauriCargoVer, version);
const tauriConf = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));
check('src-tauri/tauri.conf.json version', tauriConf.version, version);
const cargoLock = readFileSync('Cargo.lock', 'utf8');
for (const name of ['sanforge-core', 'sanforge-server']) {
  const m = cargoLock.match(new RegExp(`name = "${name}"\\nversion = "([^"]+)"`));
  check(`Cargo.lock ${name}`, m?.[1] ?? '', version);
}
for (const target of ['openmp', 'classic']) {
  const manifest = JSON.parse(readFileSync(`crates/core/tests/golden/${target}/manifest.json`, 'utf8'));
  check(`golden ${target} generator`, manifest.generator, `SanForge ${version}`);
}
const help = readFileSync('src/components/HelpPanel.svelte', 'utf8');
const fallback = help.match(/let appVersion = \$state\('([^']+)'\)/)?.[1] ?? '';
check('HelpPanel fallback version', fallback, version);
const report = { schema: 'sanforge-version-check/v1', ok: failures.length === 0, version, expected: expect, failures };
console.log(JSON.stringify(report));
if (!report.ok) process.exit(1);
