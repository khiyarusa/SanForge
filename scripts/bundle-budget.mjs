#!/usr/bin/env node
// Checks the production frontend bundle against the weak-PC budgets in
// docs/09-performance-weak-pc.md. Startup bundle (JS+CSS, uncompressed) <= 2 MB;
// total dist (excl. fonts) <= 4 MB. Installer budget <= 60 MB is checked in stage 09.
import { readdirSync, statSync } from 'node:fs';
import { join } from 'node:path';

const dist = new URL('../dist', import.meta.url).pathname;
const MAX_TOTAL = 2 * 1024 * 1024;
const MAX_JS = 1.5 * 1024 * 1024;

function walk(dir) {
  let out = [];
  for (const entry of readdirSync(dir)) {
    const p = join(dir, entry);
    const st = statSync(p);
    if (st.isDirectory()) out = out.concat(walk(p));
    else out.push({ path: p, size: st.size });
  }
  return out;
}

const files = walk(dist);
const js = files.filter((f) => f.path.endsWith('.js')).reduce((a, f) => a + f.size, 0);
const total = files.reduce((a, f) => a + f.size, 0);
console.log(`dist total: ${(total / 1024).toFixed(1)} KiB, js: ${(js / 1024).toFixed(1)} KiB`);
if (total > MAX_TOTAL) {
  console.error(`FAIL: dist ${total} > budget ${MAX_TOTAL}`);
  process.exit(1);
}
if (js > MAX_JS) {
  console.error(`FAIL: js ${js} > budget ${MAX_JS}`);
  process.exit(1);
}
console.log('bundle budget OK');
