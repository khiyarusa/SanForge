#!/usr/bin/env node
// Captures the in-app Export & Test results (open.mp primary + classic compat)
// including real compile + boot test logs in Persian UI.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-08';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});

const results = {};

try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(1200);

  await page.locator('button.area', { hasText: 'خروجی و تست' }).click();
  await page.waitForTimeout(350);

  for (const target of ['openmp', 'classic']) {
    const exportLabel = target === 'openmp' ? 'خروجی open.mp' : 'خروجی کلاسیک';
    await page.locator('.drawer button.action-btn', { hasText: exportLabel }).click();
    await page.waitForSelector('.export-result', { timeout: 15000 });
    await page.waitForTimeout(300);

    await page.locator('.drawer button.action-btn.wide').click();
    await page.waitForSelector('.boot-result', { timeout: 45000 });
    await page.waitForTimeout(400);
    const ok = await page.locator('.boot-result.ok').count();
    const msg = await page.locator('.boot-msg').textContent();
    const log = await page.locator('.boot-result .code-preview.log').last().textContent();
    results[target] = { ok: ok === 1, message: msg?.trim(), log: log?.trim() };
    await page.screenshot({
      path: join(outDir, target === 'openmp' ? '01-export-openmp-boot.png' : '02-export-classic-boot.png'),
      timeout: 60000,
    });
  }
  writeFileSync(join(outDir, 'report.json'), JSON.stringify({ ...results, pageErrors: errors }, null, 2) + '\n');
  console.log(JSON.stringify({ openmp: results.openmp?.ok, classic: results.classic?.ok, errors }, null, 2));
  if (!results.openmp?.ok || !results.classic?.ok || errors.length > 0) {
    console.error('FAIL: export/boot UI checks failed');
    process.exitCode = 1;
  }
} finally {
  await browser.close();
  await server.stop();
}
