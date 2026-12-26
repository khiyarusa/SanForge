#!/usr/bin/env node
// Stage 60: unsigned installer note (FA + EN), creator corner and canvas share.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-60';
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
  await page.keyboard.press('6');
  await page.waitForSelector('.unsigned-note', { timeout: 10000 });
  await page.locator('.unsigned-note').scrollIntoViewIfNeeded();
  await page.waitForTimeout(600);
  await page.screenshot({ path: join(outDir, '01-unsigned-note-fa.png'), timeout: 60000 });
  const faText = await page.locator('.unsigned-note').innerText();
  const metricsFa = await page.evaluate(() => {
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (innerWidth * innerHeight) : 0,
      creator: document.querySelector('.creator')?.textContent?.trim() ?? '',
      writingMode: getComputedStyle(document.querySelector('.unsigned-note p')).writingMode,
    };
  });
  await page.locator('button.lang-toggle').click();
  await page.locator('.unsigned-note').scrollIntoViewIfNeeded();
  await page.waitForTimeout(500);
  await page.screenshot({ path: join(outDir, '02-unsigned-note-en.png'), timeout: 60000 });
  const enText = await page.locator('.unsigned-note').innerText();
  report.faExcerpt = faText.slice(0, 300);
  report.enExcerpt = enText.slice(0, 300);
  report.canvasShare = Number(metricsFa.canvasShare.toFixed(4));
  report.checks = {
    faMentionsUnsigned: faText.includes('unsigned'),
    enMentionsUnsigned: enText.toLowerCase().includes('unsigned'),
    enMentionsSmartScreen: enText.includes('SmartScreen'),
    creatorPresent: metricsFa.creator.includes('ساختهٔ امین'),
    canvasAtLeast90: report.canvasShare >= 0.9,
    horizontalPersian: metricsFa.writingMode === 'horizontal-tb',
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
