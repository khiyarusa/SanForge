#!/usr/bin/env node
// Stage 63: real-map streaming polish proof (fixture-labelled). Uses a dense
// synthetic building grid; asserts chunked instancing + distance culling +
// streaming budget meter. No real GTA data.
import { mkdirSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';
import { writeSyntheticGtaGrid } from './fixture-gta.mjs';

const outDir = 'screenshots/stage-63';
mkdirSync(outDir, { recursive: true });
const tmpBase = process.env.TMPDIR || join(homedir(), 'workspace', 'sanforge-tmp');
const fixtureRoot = join(tmpBase, 'sanforge-gta-fixture-stage63');
const fixtureInfo = writeSyntheticGtaGrid(fixtureRoot, { gridN: 11, spacing: 280, baseZ: 130 });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
const report = {
  fixture: true,
  note: 'Synthetic building grid fixture (121 original procedural instances) — NOT a GTA installation and no Rockstar data',
  fixtureInfo,
  checks: {},
};
try {
  // Low quality tier: cell 700m, stream distance 1800m → far cells are culled.
  await page.goto(`${server.url}/?quality=low&fixture=1`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(800);
  await page.locator('.gta-input').fill(fixtureRoot);
  await page.locator('.gta-btn').click();
  await page.waitForSelector('.gta-ok', { timeout: 20000 });
  await page.waitForFunction(() => {
    const s = window.__SANFORGE_SCENE?.realMapStats?.();
    return Boolean(s && s.instances === 121 && s.pendingTextures === 0 && s.texturedModels === 1);
  }, null, { timeout: 30000 });
  await page.evaluate(() => {
    window.__SANFORGE_SCENE?.setCameraPose([600, 620, 760], [0, 160, 0]);
  });
  await page.waitForTimeout(1100);
  const near = await page.evaluate(() => ({ stats: window.__SANFORGE_SCENE?.realMapStats?.(), perf: window.__SANFORGE_PERF }));
  await page.screenshot({ path: join(outDir, '01-streaming-near-fa.png'), timeout: 60000 });
  const meterTextFa = (await page.locator('.stream-budget').innerText()).trim();
  // Far camera on the opposite corner → different visible set.
  await page.evaluate(() => {
    window.__SANFORGE_SCENE?.setCameraPose([-2300, 900, 2300], [-900, 120, 900]);
  });
  await page.waitForTimeout(1000);
  const far = await page.evaluate(() => ({ stats: window.__SANFORGE_SCENE?.realMapStats?.(), perf: window.__SANFORGE_PERF }));
  await page.screenshot({ path: join(outDir, '02-streaming-far-fa.png'), timeout: 60000 });
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(outDir, '03-streaming-far-en.png'), timeout: 60000 });
  const metrics = await page.evaluate(() => {
    const cr = document.querySelector('#viewport').getBoundingClientRect();
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      return { w: Math.round(r.width), h: Math.round(r.height), writingMode: getComputedStyle(el).writingMode };
    });
    return {
      canvasShare: Number(((cr.width * cr.height) / (innerWidth * innerHeight)).toFixed(4)),
      banner: document.querySelector('.fixture-banner')?.textContent?.trim() ?? '',
      horizontal: labels.every((l) => l.writingMode === 'horizontal-tb'),
      creator: document.querySelector('.creator')?.textContent?.trim() ?? '',
    };
  });
  report.near = near;
  report.far = far;
  report.meterTextFa = meterTextFa;
  report.metrics = metrics;
  report.checks = {
    fixtureBannerVisible: metrics.banner.includes('دادهٔ ساختگی'),
    chunkedInstancing: (near.stats?.chunks ?? 0) > 1,
    distanceCullingActive: (near.stats?.visibleChunks ?? 0) > 0 && (near.stats?.visibleChunks ?? 0) < (near.stats?.chunks ?? 0),
    visibleInstancesUnderTotal: (near.stats?.visibleInstances ?? 0) < (near.stats?.instances ?? 0),
    cameraMoveChangesVisibility: far.stats?.visibleChunks !== near.stats?.visibleChunks,
    budgetMeterShown: meterTextFa.includes('قطعه‌های در دید') && meterTextFa.includes('draw call'),
    texturedModel1: near.stats?.texturedModels === 1 && near.stats?.missingTextures === 0,
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    horizontalLabels: metrics.horizontal,
    creatorPresent: metrics.creator.includes('Made by Amin') || metrics.creator.includes('ساختهٔ امین'),
    noPageErrors: errors.length === 0,
  };
  report.pageErrors = errors;
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
