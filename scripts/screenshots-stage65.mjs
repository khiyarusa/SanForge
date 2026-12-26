#!/usr/bin/env node
// Stage 65: map editor navigation UX — place search from public dataset,
// teleport-to-node, camera bookmarks, measure tool, keyboard-first.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-65';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
// Create one real IR node so teleport-to-node has a target.
const nodeId = '11111111-2222-4333-8444-555555555555';
const tx = await fetch(`${server.url}/api/transaction`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    label_fa: 'گذاشتن آبجکت آزمایشی برای ناوبری',
    actor: 'human',
    commands: [
      {
        type: 'place_object',
        id: nodeId,
        name: 'صندلی آزمایشی',
        model: 1337,
        pos: { x: 1520, y: -1650, z: 20 },
        rot: { x: 0, y: 0, z: 0 },
      },
    ],
  }),
});
const txRes = await tx.json();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
const report = { errors, checks: {}, nodeCreated: txRes.ok === true };
try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(700);
  await page.waitForSelector('.nav-panel', { timeout: 15000 });

  // Keyboard shortcut L focuses place search.
  await page.keyboard.press('l');
  await page.waitForTimeout(150);
  const focusedInput = await page.evaluate(() => document.activeElement?.classList.contains('place-input') ?? false);
  await page.locator('.place-input').fill('San Fierro');
  await page.waitForSelector('.place-hit', { timeout: 10000 });
  const placeHits = await page.locator('.place-hit').allInnerTexts();
  const beforePlace = await page.evaluate(() => window.__SANFORGE_SCENE?.debugState());
  await page.locator('.place-hit').first().click();
  await page.waitForTimeout(1500);
  const afterPlace = await page.evaluate(() => window.__SANFORGE_SCENE?.debugState());
  await page.screenshot({ path: join(outDir, '01-place-search-fa.png'), timeout: 60000 });
  await page.locator('.place-input').fill('');

  // Teleport-to-node via select dropdown + F shortcut.
  await page.locator('#node-jump').selectOption(nodeId);
  await page.waitForFunction(() => !window.__SANFORGE_SCENE?.debugState()?.flying, null, { timeout: 6000 });
  await page.waitForTimeout(200);
  const afterNode = await page.evaluate(() => window.__SANFORGE_SCENE?.debugState());
  const selected = await page.evaluate(() => window.__SANFORGE_SCENE?.debugState()?.selected);

  // Camera bookmark save + restore.
  await page.evaluate(() => window.__SANFORGE_SCENE?.setCameraPose([900, 700, 900], [0, 100, 0]));
  await page.locator('.bookmark-name').fill('نمای شمال');
  await page.locator('.save-bookmark').click();
  await page.waitForSelector('.cam-chip', { timeout: 5000 });
  const stored = await page.evaluate(() => localStorage.getItem('sanforge.cameraBookmarks.v1'));
  await page.evaluate(() => window.__SANFORGE_SCENE?.setCameraPose([-1200, 900, 1500], [200, 120, -300]));
  await page.locator('.cam-go').first().click();
  await page.waitForTimeout(400);
  const restored = await page.evaluate(() => window.__SANFORGE_SCENE?.debugState());

  // Measure tool: M then two map clicks.
  await page.keyboard.press('m');
  await page.waitForTimeout(200);
  const measureOn = await page.locator('.measure-toggle').getAttribute('aria-pressed');
  await page.mouse.click(720, 640);
  await page.waitForTimeout(250);
  await page.mouse.click(840, 700);
  await page.waitForTimeout(450);
  const measureText = await page.locator('.nav-measure').innerText();
  await page.waitForTimeout(2200);
  await page.screenshot({ path: join(outDir, '02-bookmarks-measure-fa.png'), timeout: 60000 });

  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(outDir, '03-navigation-en.png'), timeout: 60000 });

  const metrics = await page.evaluate(() => {
    const cr = document.querySelector('#viewport').getBoundingClientRect();
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      return { w: Math.round(r.width), h: Math.round(r.height), writingMode: getComputedStyle(el).writingMode };
    });
    return {
      canvasShare: Number(((cr.width * cr.height) / (innerWidth * innerHeight)).toFixed(4)),
      horizontal: labels.every((l) => l.writingMode === 'horizontal-tb'),
      creator: document.querySelector('.creator')?.textContent?.trim() ?? '',
      source: document.querySelector('.nav-source')?.textContent?.trim() ?? '',
      placeResults: document.querySelectorAll('.place-hit').length,
    };
  });
  report.placeHits = placeHits;
  report.measureText = measureText;
  report.metrics = metrics;
  report.camera = { beforePlace, afterPlace, afterNode, restored };
  report.checks = {
    nodeCreated: txRes.ok === true,
    keyboardLFocusesSearch: focusedInput,
    placeSearchHasDatasetHit: placeHits.some((t) => t.includes('سن فیرو') || t.includes('San Fierro')),
    placeFlyMovedCamera: JSON.stringify(beforePlace?.camera) !== JSON.stringify(afterPlace?.camera),
    nodeJumpSelected: selected === nodeId,
    nodeJumpMovedCamera: Math.abs((afterNode?.target?.[0] ?? 9999) - 1520) < 60,
    bookmarkSavedPersisted: Boolean(stored && stored.includes('نمای شمال')),
    bookmarkRestoredPose: Math.abs((restored?.camera?.[0] ?? 0) - 900) < 2,
    measureShortcutOn: measureOn === 'true',
    measureDistanceShown: /فاصله:\s*\d/.test(measureText),
    provenanceShown: metrics.source.includes('data/provenance.json'),
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    horizontalLabels: metrics.horizontal,
    creatorPresent: metrics.creator.includes('Made by Amin') || metrics.creator.includes('ساختهٔ امین'),
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
