#!/usr/bin/env node
// Stage 61: macOS Gatekeeper/unsigned instructions note (FA + EN).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-61';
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
  await page.waitForSelector('.gatekeeper-note', { timeout: 10000 });
  await page.locator('.gatekeeper-note').scrollIntoViewIfNeeded();
  await page.waitForTimeout(600);
  await page.screenshot({ path: join(outDir, '01-gatekeeper-note-fa.png'), timeout: 60000 });
  const faText = await page.locator('.gatekeeper-note').innerText();
  await page.locator('button.lang-toggle').click();
  await page.locator('.gatekeeper-note').scrollIntoViewIfNeeded();
  await page.waitForTimeout(500);
  await page.screenshot({ path: join(outDir, '02-gatekeeper-note-en.png'), timeout: 60000 });
  const enText = await page.locator('.gatekeeper-note').innerText();
  const metrics = await page.evaluate(() => {
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      return { w: Math.round(r.width), h: Math.round(r.height), writingMode: getComputedStyle(el).writingMode };
    });
    return {
      canvasShare: rect ? (rect.width * rect.height) / (innerWidth * innerHeight) : 0,
      creator: document.querySelector('.creator')?.textContent?.trim() ?? '',
      horizontal: labels.every((l) => l.writingMode === 'horizontal-tb'),
    };
  });
  report.faExcerpt = faText.slice(0, 260);
  report.enExcerpt = enText.slice(0, 260);
  report.canvasShare = Number(metrics.canvasShare.toFixed(4));
  report.checks = {
    faHasGatekeeper: faText.includes('Gatekeeper') && faText.includes('Open'),
    enHasGatekeeper: enText.includes('Gatekeeper') && enText.includes('not notarized'),
    enHasRightClick: enText.includes('right-click'),
    creatorPresent: metrics.creator.includes('ساختهٔ امین') || metrics.creator.includes('Made by Amin'),
    horizontalLabels: metrics.horizontal,
    canvasAtLeast90: report.canvasShare >= 0.9,
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
