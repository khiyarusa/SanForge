#!/usr/bin/env node
// Stage 40: language toggle (FA RTL / EN LTR), contrast/a11y and keyboard focus.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';
const outDir = 'screenshots/stage-40';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
const report = { errors, checks: {} };
try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(900);
  await page.screenshot({ path: join(outDir, '01-persian-rtl.png'), timeout: 60000 });
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(500);
  await page.screenshot({ path: join(outDir, '02-english-ltr.png'), timeout: 60000 });
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  const metrics = await page.evaluate(() => {
    const shell = document.querySelector('.shell');
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      const s = getComputedStyle(el);
      return { text: el.textContent, w: Math.round(r.width), h: Math.round(r.height), writingMode: s.writingMode };
    });
    const active = document.activeElement;
    return {
      dir: shell?.getAttribute('dir'),
      lang: shell?.getAttribute('lang'),
      canvasShare: rect ? (rect.width * rect.height) / (innerWidth * innerHeight) : 0,
      englishLabels: labels.map((l) => l.text),
      horizontal: labels.every((l) => l.writingMode === 'horizontal-tb' && l.w > l.h),
      focusVisible: active ? getComputedStyle(active).outlineStyle !== 'none' || active.matches(':focus-visible') : false,
      creator: document.querySelector('.creator')?.textContent?.trim(),
    };
  });
  report.metrics = metrics;
  report.canvasShare = Number(metrics.canvasShare.toFixed(4));
  report.checks = {
    englishLtr: metrics.dir === 'ltr' && metrics.lang === 'en',
    labelsTranslated: metrics.englishLabels.includes('Scene') && metrics.englishLabels.includes('Systems'),
    horizontalLabels: metrics.horizontal,
    keyboardFocus: metrics.focusVisible,
    canvasAtLeast90: report.canvasShare >= 0.9,
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
} finally {
  await browser.close();
  await server.stop();
}
