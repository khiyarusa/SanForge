#!/usr/bin/env node
// Stage 54/76: secret + banned-asset scan (widened in stage 76). Fails CI if a
// key-like secret, Rockstar-derived binary asset, or an unlabelled fuzz corpus
// fixture is present in tracked project files.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, extname } from 'node:path';
import { execFileSync } from 'node:child_process';

const skipDirs = new Set(['node_modules', 'target', 'dist', '.git', 'release', 'screenshots', '__pycache__']);
const bannedExt = new Set(['.dff', '.txd', '.col', '.img', '.amx', '.wav', '.mp3', '.ogg', '.samp', '.ipl', '.ide']);
const secretPatterns = [
  { name: 'openai-style key', re: /\bsk-[A-Za-z0-9_-]{16,}\b/ },
  { name: 'stripe live key', re: /\bsk_live_[A-Za-z0-9]{16,}\b/ },
  { name: 'github token', re: /\bgh[pousr]_[A-Za-z0-9]{20,}\b/ },
  { name: 'github fine-grained token', re: /\bgithub_pat_[A-Za-z0-9_]{20,}\b/ },
  { name: 'aws key', re: /\bAKIA[0-9A-Z]{16}\b/ },
  { name: 'private key block', re: /-----BEGIN (RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----/ },
  { name: 'slack token', re: /\bxox[baprs]-[A-Za-z0-9-]{10,}\b/ },
  { name: 'google api key', re: /\bAIza[0-9A-Za-z_-]{20,}\b/ },
  { name: 'npm token', re: /\bnpm_[A-Za-z0-9]{20,}\b/ },
  { name: 'bearer header token', re: /Authorization:\s*Bearer\s+[A-Za-z0-9._-]{20,}/i },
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
  if (rel.startsWith('crates/core/tests/fuzz_corpus/') && rel.endsWith('.json')) {
    try {
      const doc = JSON.parse(readFileSync(file, 'utf8'));
      if (doc.fixture !== true || !String(doc.license ?? '').trim() || !Array.isArray(doc.cases)) {
        failures.push(`fuzz corpus fixture not clearly labelled: ${rel}`);
      }
    } catch {
      failures.push(`fuzz corpus JSON invalid: ${rel}`);
    }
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
    if (/\.(dff|txd|col|img|amx|ipl|ide)\b/i.test(line)) failures.push(`banned asset staged/untracked: ${line.trim()}`);
    if (/(\.env|id_rsa|id_ed25519|\.pem|\.key|secrets?\.json)/i.test(line) && !line.includes('secret-scan')) {
      failures.push(`suspicious credential filename staged/untracked: ${line.trim()}`);
    }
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
