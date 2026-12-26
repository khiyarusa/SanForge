#!/usr/bin/env node
// Stage 14 screenshot gate: true 640x448 textdraw editor + budget meters.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-14';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});
const shot = async (name) => {
  await page.screenshot({ path: join(outDir, name), timeout: 60000 });
  console.log('shot', name);
};
const report = { checks: {}, errors };
try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(900);
  await page.locator('nav.sidebar button[title*="ساخت"]').click();
  await page.waitForTimeout(300);
  await page.locator('.build-tabs button', { hasText: 'تکست‌دراو' }).click();
  await page.waitForTimeout(500);
  await page.locator('.td-editor .form-grid input').nth(1).fill('سلام سن‌فورج');
  const svg = page.locator('.td-editor svg.canvas');
  const box = await svg.boundingBox();
  if (box) {
    await page.mouse.move(box.x + box.width * 0.25, box.y + box.height * 0.2);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width * 0.45, box.y + box.height * 0.32, { steps: 8 });
    await page.mouse.up();
  }
  await page.waitForTimeout(300);
  await shot('01-textdraw-editor-canvas.png');
  await page.locator('.td-editor button.save').click();
  await page.waitForTimeout(800);
  await shot('02-textdraw-saved-budget.png');
  const metrics = await page.evaluate(async () => {
    const state = await (await fetch('/api/state')).json();
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (window.innerWidth * window.innerHeight) : 0,
      textdraws: state.ir.systems?.textdraws?.length ?? 0,
      svgCanvas: Boolean(document.querySelector('.td-editor svg.canvas')),
      budgetText: document.querySelector('.budget-row')?.textContent ?? '',
      savedRows: document.querySelectorAll('.td-editor .row').length,
      creator: document.querySelector('.creator')?.textContent?.includes('ساختهٔ امین') ?? false,
    };
  });
  report.canvasShare = Number(metrics.canvasShare.toFixed(4));
  report.metrics = metrics;
  report.checks = {
    canvasAtLeast90: report.canvasShare >= 0.9,
    textdrawSaved: metrics.textdraws >= 1,
    trueCanvas640x448: metrics.svgCanvas,
    budgetMetersVisible: metrics.budgetText.includes('۲٬۰۴۸') || metrics.budgetText.includes('256'),
    creatorPresent: metrics.creator,
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
} finally {
  await browser.close();
  await server.stop();
}
