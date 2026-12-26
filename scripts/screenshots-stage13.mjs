#!/usr/bin/env node
// Stage 13 screenshot gate: visual dialog/menu builder, live preview,
// 4096-char meter and generated dispatch preview.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-13';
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
  await page.waitForTimeout(1000);
  await page.locator('nav.sidebar button[title*="ساخت"]').click();
  await page.waitForTimeout(500);

  const titleInput = page.locator('.builder .fld input').nth(2);
  await titleInput.fill('منوی اصلی سرور');
  const bodyArea = page.locator('.builder .fld textarea').first();
  await bodyArea.fill('یکی از گزینه‌ها رو انتخاب کن؛ همه‌چیز از روی IR خونده می‌شه.');
  await page.locator('.builder button', { hasText: '+ آیتم' }).click();
  await page.waitForTimeout(400);
  await shot('01-dialog-builder-preview.png');

  await page.locator('.builder button', { hasText: 'ذخیره روی IR' }).click();
  await page.waitForTimeout(900);
  const details = page.locator('.dispatch-box summary');
  if (await details.count()) {
    await details.click();
    await page.waitForTimeout(400);
  }
  await shot('02-dialog-saved-dispatch.png');

  const metrics = await page.evaluate(async () => {
    const state = await (await fetch('/api/state')).json();
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (window.innerWidth * window.innerHeight) : 0,
      dialogs: state.ir.systems?.dialogs?.length ?? 0,
      preview: Boolean(document.querySelector('.samp-dialog')),
      charMeter: document.querySelector('.char-meter')?.textContent ?? '',
      savedRows: document.querySelectorAll('.saved-row').length,
      dispatchShown: Boolean(document.querySelector('.dispatch-box pre')),
      creator: document.querySelector('.creator')?.textContent?.includes('ساختهٔ امین') ?? false,
    };
  });
  report.canvasShare = Number(metrics.canvasShare.toFixed(4));
  report.metrics = metrics;
  report.checks = {
    canvasAtLeast90: report.canvasShare >= 0.9,
    dialogSaved: metrics.dialogs >= 1,
    livePreview: metrics.preview,
    limitMeterVisible: metrics.charMeter.includes('۴') && metrics.charMeter.includes('۰۹۶'),
    dispatchPreview: metrics.dispatchShown,
    creatorPresent: metrics.creator,
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
} finally {
  await browser.close();
  await server.stop();
}
