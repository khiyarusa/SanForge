#!/usr/bin/env node
// Captures the visual QA screenshots from the real running app.
// Usage: node scripts/screenshots.mjs [outDir]
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = process.argv[2] || 'screenshots/stage-03';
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
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});

const shots = [
  { file: '01-whole-island.png', button: null },
  { file: '02-los-santos.png', button: 'لوس سانتوس' },
  { file: '03-san-fierro.png', button: 'سن فیرو' },
  { file: '04-las-venturas.png', button: 'لاس ونتوراس' },
  { file: '05-mount-chiliad.png', button: 'کوه چیلیاد' },
];

try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(1800);

  for (const shot of shots) {
    if (shot.button) {
      await page.locator('nav.bookmarks button', { hasText: shot.button }).click();
      await page
        .waitForFunction(() => window.__SANFORGE_SCENE?.debugState().flying === true, null, { timeout: 4000 })
        .catch(() => {});
      await page.waitForFunction(
        () => window.__SANFORGE_SCENE && !window.__SANFORGE_SCENE.debugState().flying,
        null,
        { timeout: 15000 },
      );
      await page.waitForTimeout(750);
    }
    await page.screenshot({ path: join(outDir, shot.file), timeout: 60000 });
    const perf = await page.evaluate(() => window.__SANFORGE_PERF);
    console.log(shot.file, JSON.stringify(perf));
  }
  const perf = await page.evaluate(() => window.__SANFORGE_PERF);
  writeFileSync(join(outDir, 'perf.json'), JSON.stringify(perf, null, 2) + '\n');
  if (errors.length > 0) {
    console.error('Page errors:', errors.slice(0, 5));
    process.exitCode = 1;
  }
} finally {
  await browser.close();
  await server.stop();
}
