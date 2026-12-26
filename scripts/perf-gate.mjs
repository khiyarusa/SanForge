#!/usr/bin/env node
// CI performance gate (stage 39): enforces docs/09 bundle budgets,
// weak-PC quality caps, lazy-loaded CodeMirror chunk and no heavy startup libs.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

const distDir = new URL('../dist', import.meta.url).pathname;
const MAX_TOTAL = 2 * 1024 * 1024;
const MAX_JS = 1.5 * 1024 * 1024;
const MAX_ENTRY = 350 * 1024;
const failures = [];

function walk(dir) {
  let out = [];
  for (const entry of readdirSync(dir)) {
    const p = join(dir, entry);
    const st = statSync(p);
    if (st.isDirectory()) out = out.concat(walk(p));
    else out.push({ path: p, name: entry, size: st.size });
  }
  return out;
}

const files = walk(distDir);
const js = files.filter((f) => f.name.endsWith('.js'));
const total = files.reduce((a, f) => a + f.size, 0);
const jsTotal = js.reduce((a, f) => a + f.size, 0);
const html = readFileSync(join(distDir, 'index.html'), 'utf8');
const entryMatch = html.match(/assets\/(index-[^"']+\.js)/);
const entry = entryMatch ? js.find((f) => f.name === entryMatch[1]) : null;
const hasLazyCodeMirror = js.some((f) => /codemirror|EditorView|cm-content/i.test(readFileSync(f.path, 'utf8')) && !html.includes(f.name));

console.log(`dist total ${(total / 1024).toFixed(1)} KiB, js ${(jsTotal / 1024).toFixed(1)} KiB, entry ${entry ? (entry.size / 1024).toFixed(1) : '?'} KiB, ${js.length} chunks`);
if (total > MAX_TOTAL) failures.push(`dist total ${total} > ${MAX_TOTAL}`);
if (jsTotal > MAX_JS) failures.push(`js total ${jsTotal} > ${MAX_JS}`);
if (!entry) failures.push('entry JS chunk not found in index.html');
else if (entry.size > MAX_ENTRY) failures.push(`entry chunk ${entry.size} > ${MAX_ENTRY}`);
if (!hasLazyCodeMirror) failures.push('CodeMirror lazy chunk missing or loaded eagerly');

const quality = readFileSync('src/lib/map/quality.ts', 'utf8');
for (const needle of ["maxPixelRatio: 1,", "maxPixelRatio: 1.25,", "maxPixelRatio: 1.5,", "cores <= 2 || mem <= 2"]) {
  if (!quality.includes(needle)) failures.push(`quality tier budget missing: ${needle}`);
}
if (!/prefers-reduced-motion/.test(readFileSync('src/app.css', 'utf8'))) failures.push('reduced-motion CSS rule missing');
if (!/InstancedMesh/.test(readFileSync('src/lib/map/scene.ts', 'utf8'))) failures.push('instancing not used in scene');
if (!/lru|LRU|textureCacheLimit/i.test(readFileSync('src/lib/map/scene.ts', 'utf8'))) failures.push('texture cache limit missing in scene');
// Stage 67: heavy landuse raster lives in Rust, profile card wired in Help.
if (/buildLanduseMask/.test(readFileSync('src/lib/map/geometry.ts', 'utf8'))) failures.push('heavy TS landuse raster still present');
if (!/landuse-mask\.bin/.test(readFileSync('src/components/MapView.svelte', 'utf8'))) failures.push('MapView does not fetch Rust landuse mask');
if (!/perf-run/.test(readFileSync('src/components/HelpPanel.svelte', 'utf8'))) failures.push('core profile panel missing in Help');

if (failures.length) {
  console.error('perf-gate FAIL:');
  for (const f of failures) console.error(' -', f);
  process.exit(1);
}
console.log('perf-gate OK (tightened bundle, quality caps, lazy CodeMirror, reduced motion, instancing, Rust landuse mask, core profile panel)');
