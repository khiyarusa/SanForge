#!/usr/bin/env node
// Performance smoke test for the 3D scene (docs/08). Structural budgets are
// asserted strictly; frame timings are recorded as evidence (software GL in
// headless CI is expected to be slower than a real GPU).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = process.argv[2] || 'screenshots';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({
  executablePath: findChrome(),
  headless: true,
  args: CHROME_ARGS,
});
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));

let failed = false;
try {
  await page.goto(`${server.url}/`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.waitForTimeout(4500);
  const perf = await page.evaluate(() => window.__SANFORGE_PERF);
  console.log('perf snapshot:', JSON.stringify(perf));
  if (!perf || !perf.ready) {
    console.error('FAIL: scene never reported ready');
    failed = true;
  } else {
    const checks = [
      ['drawCalls <= 80', perf.drawCalls <= 80],
      ['triangles <= 400000', perf.triangles <= 400000],
      ['buildings > 0', perf.buildings > 0],
      ['trees > 0', perf.trees > 0],
      ['fps > 0', perf.fps > 0],
    ];
    for (const [label, ok] of checks) {
      console.log(`${ok ? 'ok  ' : 'FAIL'} ${label}`);
      if (!ok) failed = true;
    }
  }
  writeFileSync(join(outDir, 'perf-smoke.json'), JSON.stringify({ ...perf, pageErrors: errors }, null, 2) + '\n');
  if (errors.length > 0) {
    console.error('Page errors:', errors.slice(0, 5));
    failed = true;
  }
} finally {
  await browser.close();
  await server.stop();
}
if (failed) process.exit(1);
