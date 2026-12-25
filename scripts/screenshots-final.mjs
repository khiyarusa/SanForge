#!/usr/bin/env node
// Stage 09 final screenshot set: full slice walkthrough (map, placement,
// city views, real export + boot tests on open.mp and SA-MP classic, UI shell).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/final';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});

async function waitFlight() {
  await page
    .waitForFunction(() => window.__SANFORGE_SCENE?.debugState().flying === true, null, { timeout: 4000 })
    .catch(() => {});
  await page.waitForFunction(() => window.__SANFORGE_SCENE && !window.__SANFORGE_SCENE.debugState().flying, null, {
    timeout: 15000,
  });
  await page.waitForTimeout(700);
}

async function search(q) {
  await page.locator('.search-input').fill(q);
  await page.waitForTimeout(520);
}

async function placeByClick(index, x, y) {
  await page.locator('.result-main').nth(index).click();
  await page.waitForTimeout(220);
  await page.mouse.click(x, y);
  await page.waitForTimeout(600);
}

async function shot(name) {
  await page.screenshot({ path: join(outDir, name), timeout: 60000 });
  console.log('shot', name);
}

const report = {};

try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(1500);
  await shot('01-whole-island.png');

  // --- Placement in Los Santos ---
  await page.locator('nav.bookmarks button', { hasText: 'لوس سانتوس' }).click();
  await waitFlight();
  await page.mouse.move(800, 470);
  for (let i = 0; i < 6; i += 1) {
    await page.mouse.wheel(0, -420);
    await page.waitForTimeout(160);
  }
  await page.waitForTimeout(320);
  await page.mouse.move(800, 500);
  await page.mouse.down({ button: 'right' });
  await page.mouse.move(650, 430, { steps: 12 });
  await page.mouse.up({ button: 'right' });
  await page.waitForTimeout(550);

  await search('درخت');
  await placeByClick(0, 580, 660);
  await search('دیوار');
  await placeByClick(0, 900, 660);
  await search('Infernus');
  await placeByClick(0, 740, 680);

  // Rotate the selected vehicle through the inspector form.
  const rotInput = page.locator('.inspector .field input[type="number"]').last();
  await rotInput.fill('35');
  await rotInput.press('Enter');
  await page.waitForTimeout(450);
  // Zoom a little closer for a clear slice placement shot.
  await page.mouse.move(730, 640);
  for (let i = 0; i < 2; i += 1) {
    await page.mouse.wheel(0, -360);
    await page.waitForTimeout(180);
  }
  await page.waitForTimeout(650);
  await shot('02-placement-los-santos.png');

  const state = await page.evaluate(async () => (await fetch('/api/state')).json());
  report.placedTypes = Object.values(state.ir.nodes).map((e) => e.node.type);

  // Close inspector and clear search for clean scenic shots.
  await page.locator('.inspector .mini-btn').click();
  await page.locator('.search-input').fill('');
  await page.waitForTimeout(350);

  for (const [label, file] of [
    ['سن فیرو', '03-san-fierro.png'],
    ['لاس ونتوراس', '04-las-venturas.png'],
    ['کوه چیلیاد', '05-mount-chiliad.png'],
  ]) {
    await page.locator('nav.bookmarks button', { hasText: label }).click();
    await waitFlight();
    await shot(file);
  }

  // --- Export & Test (open.mp primary, then SA-MP classic) ---
  await page.locator('button.area', { hasText: 'خروجی و تست' }).click();
  await page.waitForTimeout(350);
  report.boot = {};
  for (const target of ['openmp', 'classic']) {
    const exportLabel = target === 'openmp' ? 'خروجی open.mp' : 'خروجی کلاسیک';
    await page.locator('.drawer button.action-btn', { hasText: exportLabel }).click();
    await page.waitForSelector('.export-result', { timeout: 15000 });
    await page.waitForTimeout(250);
    await page.locator('.drawer button.action-btn.wide').click();
    await page.waitForSelector('.boot-result', { timeout: 45000 });
    await page.waitForTimeout(400);
    const ok = (await page.locator('.boot-result.ok').count()) === 1;
    const msg = (await page.locator('.boot-msg').textContent())?.trim();
    const log = (await page.locator('.boot-result .code-preview.log').last().textContent())?.trim();
    report.boot[target] = { ok, message: msg, log };
    await shot(target === 'openmp' ? '06-export-openmp-boot.png' : '07-export-classic-boot.png');
  }

  // --- UI shell panels ---
  await page.locator('button.area', { hasText: 'سیستم‌ها' }).click();
  await page.waitForTimeout(400);
  await shot('08-systems-panel.png');
  await page.locator('button.area', { hasText: 'صحنه' }).click();
  await page.waitForTimeout(300);
  await page.locator('.creator').click();
  await page.waitForTimeout(300);
  await shot('09-creator-corner.png');
  await page.locator('.creator').click();

  const metrics = await page.evaluate(() => {
    const cr = document.querySelector('#viewport').getBoundingClientRect();
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      const cs = getComputedStyle(el);
      return { text: el.textContent, w: Math.round(r.width), h: Math.round(r.height), writingMode: cs.writingMode };
    });
    return {
      canvasShare: Number(((cr.width * cr.height) / (window.innerWidth * window.innerHeight)).toFixed(4)),
      topbarHeight: Math.round(document.querySelector('.topbar').getBoundingClientRect().height),
      sidebarWidth: Math.round(document.querySelector('.sidebar').getBoundingClientRect().width),
      fonts: document.fonts.status,
      labels,
      creator: document.querySelector('.creator')?.textContent?.trim(),
    };
  });

  // Small window + reduced motion capture.
  const ctx2 = await browser.newContext({ reducedMotion: 'reduce', viewport: { width: 1024, height: 640 } });
  const p2 = await ctx2.newPage();
  await p2.goto(`${server.url}/?quality=medium`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await p2.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await p2.waitForTimeout(900);
  await p2.screenshot({ path: join(outDir, '10-small-window-1024.png'), timeout: 60000 });
  const smallShare = await p2.evaluate(() => {
    const cr = document.querySelector('#viewport').getBoundingClientRect();
    return Number(((cr.width * cr.height) / (window.innerWidth * window.innerHeight)).toFixed(4));
  });
  await ctx2.close();

  const checks = {
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    smallCanvasAtLeast90: smallShare >= 0.9,
    topbarNarrow: metrics.topbarHeight <= 44,
    sidebarNarrow: metrics.sidebarWidth <= 64,
    noVerticalLabels: metrics.labels.every((l) => l.writingMode === 'horizontal-tb' && l.h <= l.w * 2),
    creatorPresent: Boolean(metrics.creator?.includes('امین')),
    placedObjectsAndVehicle: report.placedTypes.includes('object') && report.placedTypes.includes('vehicle'),
    openmpBootOk: report.boot.openmp?.ok === true,
    classicBootOk: report.boot.classic?.ok === true,
    noPageErrors: errors.length === 0,
  };
  report.metrics = { ...metrics, smallShare };
  report.checks = checks;
  report.pageErrors = errors;
  writeFileSync(join(outDir, 'qa-report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(checks, null, 2));
  if (Object.values(checks).some((v) => !v)) {
    console.error('FAIL: final QA checks failed');
    process.exitCode = 1;
  }
} finally {
  await browser.close();
  await server.stop();
}
