#!/usr/bin/env node
// Stage 05 UI QA screenshots + automated layout checks (canvas share,
// sidebar label direction, keyboard area switching, reduced-motion support).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-05';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});

try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(1600);
  await page.screenshot({ path: join(outDir, '01-scene.png'), timeout: 60000 });

  const metrics = await page.evaluate(() => {
    const canvas = document.querySelector('#viewport');
    const stage = document.querySelector('.stage');
    const cr = canvas.getBoundingClientRect();
    const sr = stage.getBoundingClientRect();
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      const cs = getComputedStyle(el);
      return { text: el.textContent, w: Math.round(r.width), h: Math.round(r.height), writingMode: cs.writingMode };
    });
    return {
      viewport: { w: window.innerWidth, h: window.innerHeight },
      canvasShare: Number(((cr.width * cr.height) / (window.innerWidth * window.innerHeight)).toFixed(4)),
      stageShare: Number(((sr.width * sr.height) / (window.innerWidth * window.innerHeight)).toFixed(4)),
      topbarHeight: Math.round(document.querySelector('.topbar').getBoundingClientRect().height),
      sidebarWidth: Math.round(document.querySelector('.sidebar').getBoundingClientRect().width),
      fonts: document.fonts.status,
      labels,
      creator: document.querySelector('.creator')?.textContent?.trim(),
    };
  });

  // Keyboard area switching (basics).
  await page.keyboard.press('2');
  await page.waitForTimeout(350);
  await page.screenshot({ path: join(outDir, '02-systems.png'), timeout: 60000 });
  const systemsVisible = await page.locator('.drawer h2').textContent();
  await page.keyboard.press('3');
  await page.waitForTimeout(350);
  await page.screenshot({ path: join(outDir, '03-build.png'), timeout: 60000 });
  const buildVisible = await page.locator('.drawer h2').textContent();
  await page.keyboard.press('4');
  await page.waitForTimeout(350);
  await page.screenshot({ path: join(outDir, '04-export.png'), timeout: 60000 });
  const exportVisible = await page.locator('.drawer h2').textContent();
  await page.keyboard.press('Escape');
  await page.waitForTimeout(250);
  const drawerClosed = (await page.locator('.drawer').count()) === 0;

  // Creator corner popover.
  await page.locator('.creator').click();
  await page.waitForTimeout(250);
  await page.screenshot({ path: join(outDir, '05-creator-corner.png'), timeout: 60000 });
  const creatorCard = await page.locator('.creator-card').textContent();

  // Reduced motion emulation still boots and renders.
  const rm = await browser.newContext({ reducedMotion: 'reduce', viewport: { width: 1024, height: 640 } });
  const rmPage = await rm.newPage();
  await rmPage.goto(`${server.url}/?quality=medium`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await rmPage.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  const rmMetrics = await rmPage.evaluate(() => {
    const cr = document.querySelector('#viewport').getBoundingClientRect();
    return {
      reducedMotion: matchMedia('(prefers-reduced-motion: reduce)').matches,
      canvasShare1024: Number(((cr.width * cr.height) / (window.innerWidth * window.innerHeight)).toFixed(4)),
      ready: window.__SANFORGE_READY === true,
    };
  });
  await rmPage.screenshot({ path: join(outDir, '06-small-window-1024.png'), timeout: 60000 });
  await rm.close();

  const report = {
    ...metrics,
    keyboard: { systemsVisible, buildVisible, exportVisible, drawerClosed },
    creatorCard: creatorCard?.trim(),
    reducedMotion: rmMetrics,
    pageErrors: errors,
    checks: {
      canvasAtLeast90: metrics.canvasShare >= 0.9,
      smallCanvasAtLeast90: rmMetrics.canvasShare1024 >= 0.9,
      topbarNarrow: metrics.topbarHeight <= 44,
      sidebarNarrow: metrics.sidebarWidth <= 64,
      noVerticalLabels: metrics.labels.every((l) => l.writingMode === 'horizontal-tb' && l.h <= l.w * 2),
      creatorPresent: Boolean(metrics.creator?.includes('امین')),
      keyboardAreas: Boolean(systemsVisible && buildVisible && exportVisible && drawerClosed),
      reducedMotion: rmMetrics.reducedMotion && rmMetrics.ready,
      noPageErrors: errors.length === 0,
    },
  };
  writeFileSync(join(outDir, 'qa-report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks, null, 2));
  console.log('canvasShare', metrics.canvasShare, 'small', rmMetrics.canvasShare1024);
  if (Object.values(report.checks).some((v) => !v)) {
    console.error('FAIL: some UI QA checks failed');
    process.exitCode = 1;
  }
} finally {
  await browser.close();
  await server.stop();
}
