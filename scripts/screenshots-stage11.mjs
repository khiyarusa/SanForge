#!/usr/bin/env node
// Stage 11 screenshot gate: catalog categories with previews, favorites,
// recent, array placement helper and spacing warnings.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-11';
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
  await page.waitForTimeout(1100);
  await page.locator('nav.bookmarks button', { hasText: 'لوس سانتوس' }).click();
  await page.waitForTimeout(2100);

  // 1) Categories browser with previews.
  await page.locator('button.mode', { hasText: 'دسته‌بندی' }).click();
  await page.waitForTimeout(600);
  await shot('01-catalog-categories.png');

  // Open the trees category, favorite one result and place it on the map.
  await page.locator('.category-card').first().click();
  await page.waitForTimeout(600);
  await page.locator('.result-star').first().click();
  await page.waitForTimeout(400);
  await page.locator('.result-main').first().click();
  await page.waitForTimeout(250);
  await page.mouse.click(760, 500);
  await page.waitForTimeout(800);

  // Build a 5-item row using the placement helper command (inspector button).
  await page.locator('.helper-box button', { hasText: 'ردیف ۵تایی' }).click();
  await page.waitForTimeout(900);
  await shot('02-array-helper-on-map.png');

  // Check spacing warnings + recent tab.
  await page.locator('.helper-box button', { hasText: 'بررسی تداخل' }).click();
  await page.waitForTimeout(500);
  await page.locator('button.mode', { hasText: 'اخیر' }).click();
  await page.waitForTimeout(700);
  await shot('03-recent-and-spacing.png');

  const metrics = await page.evaluate(async () => {
    const state = await (await fetch('/api/state')).json();
    const nodes = Object.values(state.ir.nodes);
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    const spacing = await (await fetch('/api/helpers/spacing?min=2.5')).json();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (window.innerWidth * window.innerHeight) : 0,
      nodes: nodes.length,
      favorites: state.ir.systems?.catalog_favorites?.length ?? 0,
      recent: state.ir.systems?.catalog_recent?.length ?? 0,
      spacingWarnings: spacing.warnings?.length ?? 0,
      categoriesRendered: document.querySelectorAll('.category-card').length,
      creator: document.querySelector('.creator')?.textContent?.includes('ساختهٔ امین') ?? false,
    };
  });
  report.canvasShare = Number(metrics.canvasShare.toFixed(4));
  report.metrics = metrics;
  report.checks = {
    canvasAtLeast90: report.canvasShare >= 0.9,
    rowPlacementWorked: metrics.nodes >= 5,
    favoriteSaved: metrics.favorites >= 1,
    recentSaved: metrics.recent >= 1,
    creatorPresent: metrics.creator,
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
} finally {
  await browser.close();
  await server.stop();
}
