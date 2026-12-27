#!/usr/bin/env node
// Stage 78: v2 beta packaging + user-testing fixes evidence.
// Verifies the Help panel shows the real runtime version from /api/health
// (not a stale hardcoded string) and captures fa/en screenshots.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage78-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4844';

const outDir = 'screenshots/stage-78';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const expectedVersion = JSON.parse(await (await fetch(`${server.url}/api/health`)).text()).version;
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const errors = [];
const report = { errors, checks: {}, metrics: {} };
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  page.on('pageerror', (e) => errors.push(e.message));
  const settle = async () => {
    await page.evaluate(() => {
      for (const a of document.getAnimations()) {
        try {
          const end = a.effect?.getComputedTiming?.().endTime;
          if (typeof end === 'number' && Number.isFinite(end)) a.finish();
        } catch {
          /* ignore */
        }
      }
    });
    await page.waitForTimeout(80);
  };
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(400);
  await page.keyboard.press('6');
  await page.waitForSelector('.help-panel .guide-card', { timeout: 10000 });
  await page.waitForTimeout(250);
  await page.locator('.help-panel > .row').evaluate((el) => el.scrollIntoView({ block: 'end' }));
  await settle();
  const faVersion = await page.locator('.help-panel .version').innerText();
  const faUnsigned = await page.locator('.help-panel .unsigned-note').innerText();
  await page.screenshot({ path: join(outDir, '01-help-version-beta-fa.png'), timeout: 60000 });
  const faMetrics = await page.evaluate(() => {
    const canvas = document.querySelector('#viewport').getBoundingClientRect();
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      return { w: Math.round(r.width), h: Math.round(r.height), writingMode: getComputedStyle(el).writingMode };
    });
    return {
      canvasShare: Number(((canvas.width * canvas.height) / (innerWidth * innerHeight)).toFixed(4)),
      horizontal: labels.every((l) => l.writingMode === 'tabular-nums' || l.writingMode === 'horizontal-tb'),
      creator: document.querySelector('.creator')?.textContent?.trim() ?? '',
      dir: getComputedStyle(document.querySelector('.shell')).direction,
    };
  });
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('.help-panel > .row').evaluate((el) => el.scrollIntoView({ block: 'end' }));
  await settle();
  const enVersion = await page.locator('.help-panel .version').innerText();
  const enText = await page.locator('.help-panel').innerText();
  const enUnsigned = await page.locator('.help-panel .unsigned-note').innerText();
  await page.screenshot({ path: join(outDir, '02-help-version-beta-en.png'), timeout: 60000 });
  const enMetrics = await page.evaluate(() => ({
    dir: getComputedStyle(document.querySelector('.shell')).direction,
    canvasShare: Number(
      (() => {
        const r = document.querySelector('#viewport').getBoundingClientRect();
        return (r.width * r.height) / (innerWidth * innerHeight);
      })().toFixed(4),
    ),
  }));
  report.metrics = {
    expectedVersion,
    faVersion: faVersion.trim(),
    enVersion: enVersion.trim(),
    faCanvasShare: faMetrics.canvasShare,
    enCanvasShare: enMetrics.canvasShare,
    rtlDir: faMetrics.dir,
    ltrDir: enMetrics.dir,
    creator: faMetrics.creator,
  };
  report.checks = {
    versionFromHealth: expectedVersion === '2.0.0-beta.2',
    faShowsRuntimeVersion: faVersion.includes(`v${expectedVersion}`),
    enShowsRuntimeVersion: enVersion.includes(`v${expectedVersion}`),
    faUnsignedNote: faUnsigned.includes('امضا نشده'),
    enUnsignedNote: enUnsigned.includes('unsigned') && enUnsigned.includes('not notarized'),
    enHelpCopy: enText.includes('Short, human SanForge guide') && enText.includes('First export — step by step'),
    rtlLtrMirrored: faMetrics.dir === 'rtl' && enMetrics.dir === 'ltr',
    canvasAtLeast90: faMetrics.canvasShare >= 0.9,
    horizontalLabels: faMetrics.horizontal,
    creatorPresent: faMetrics.creator.includes('ساختهٔ امین') || faMetrics.creator.includes('Made by Amin'),
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
