#!/usr/bin/env node
// Stage 54: secret + banned-asset scan. Fails CI if a key-like secret or a
// Rockstar-derived binary asset is present in tracked project files.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, extname } from 'node:path';
import { execFileSync } from 'node:child_process';

const skipDirs = new Set(['node_modules', 'target', 'dist', '.git', 'release', 'screenshots', '__pycache__']);
const bannedExt = new Set(['.dff', '.txd', '.col', '.img', '.amx', '.wav', '.mp3', '.ogg', '.samp']);
const secretPatterns = [
  { name: 'openai-style key', re: /\bsk-[A-Za-z0-9_-]{16,}\b/ },
  { name: 'github token', re: /\bgh[pousr]_[A-Za-z0-9]{20,}\b/ },
  { name: 'aws key', re: /\bAKIA[0-9A-Z]{16}\b/ },
  { name: 'private key block', re: /-----BEGIN (RSA |EC |OPENSSH )?PRIVATE KEY-----/ },
];
const allow = new Set(['scripts/secret-scan.mjs']);
const failures = [];

function walk(dir) {
  let out = [];
  for (const entry of readdirSync(dir)) {
    if (skipDirs.has(entry)) continue;
    const p = join(dir, entry);
    const st = statSync(p);
    if (st.isDirectory()) out = out.concat(walk(p));
    else out.push(p);
  }
  return out;
}

const files = walk('.');
for (const file of files) {
  const rel = file.replace(/^\.\//, '');
  if (allow.has(rel)) continue;
  if (bannedExt.has(extname(file).toLowerCase())) {
    failures.push(`banned asset extension in repo: ${rel}`);
    continue;
  }
  const ext = extname(file).toLowerCase();
  if (['.png', '.jpg', '.jpeg', '.woff2', '.woff', '.sqlite', '.bin', '.gz', '.zip'].includes(ext)) continue;
  let text;
  try {
    const st = statSync(file);
    if (st.size > 2 * 1024 * 1024) continue;
    text = readFileSync(file, 'utf8');
  } catch {
    continue;
  }
  for (const pat of secretPatterns) {
    if (pat.re.test(text)) failures.push(`possible ${pat.name} in ${rel}`);
  }
}

// Optional cargo/npm lock sanity.
try {
  const status = execFileSync('git', ['status', '--porcelain'], { encoding: 'utf8' });
  for (const line of status.split('\n')) {
    if (/\.(dff|txd|col|img|amx)\b/i.test(line)) failures.push(`banned asset staged/untracked: ${line.trim()}`);
  }
} catch {
  /* not a git repo in some test environments */
}

if (failures.length) {
  console.error('secret-scan FAIL:');
  for (const f of failures) console.error(' -', f);
  process.exit(1);
}
console.log(`secret-scan OK — ${files.length} files checked, no keys or banned assets`);
