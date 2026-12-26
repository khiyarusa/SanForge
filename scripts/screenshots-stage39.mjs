#!/usr/bin/env node
// Stage 39: weak-PC profile screenshot + measured perf snapshot.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';
const outDir = 'screenshots/stage-39';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1024, height: 640 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
const report = { errors };
try {
  await page.goto(`${server.url}/?quality=low`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(3500);
  await page.screenshot({ path: join(outDir, '01-weak-pc-low-quality.png'), timeout: 60000 });
  const metrics = await page.evaluate(() => {
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (innerWidth * innerHeight) : 0,
      perf: window.__SANFORGE_PERF,
      quality: window.__SANFORGE_QUALITY,
      creator: document.querySelector('.creator')?.textContent?.includes('ساختهٔ امین') ?? false,
      pixelRatio: window.devicePixelRatio,
    };
  });
  report.canvasShare = Number(metrics.canvasShare.toFixed(4));
  report.metrics = metrics;
  report.checks = {
    canvasAtLeast90: report.canvasShare >= 0.9,
    lowQualityForced: metrics.quality === 'low',
    drawCallsUnder80: (metrics.perf?.drawCalls ?? 999) <= 80,
    trianglesUnder400k: (metrics.perf?.triangles ?? 1e9) <= 400000,
    creatorPresent: metrics.creator,
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
} finally {
  await browser.close();
  await server.stop();
}
