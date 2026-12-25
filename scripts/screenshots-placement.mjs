#!/usr/bin/env node
// Stage 04 screenshots: search-to-place, placed objects/vehicles and inspector.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-04';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({
  executablePath: findChrome(),
  headless: true,
  args: CHROME_ARGS,
});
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
  await page.waitForTimeout(650);
}

async function search(q) {
  await page.locator('.search-input').fill(q);
  await page.waitForTimeout(550);
}

async function placeByClick(resultIndex, x, y) {
  await page.locator('.result-main').nth(resultIndex).click();
  await page.waitForTimeout(250);
  await page.mouse.click(x, y);
  await page.waitForTimeout(650);
}

try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(1400);

  await page.locator('nav.bookmarks button', { hasText: 'لوس سانتوس' }).click();
  await waitFlight();
  // Zoom in and pan slightly onto the open field so placed items are clear.
  await page.mouse.move(800, 470);
  for (let i = 0; i < 6; i += 1) {
    await page.mouse.wheel(0, -420);
    await page.waitForTimeout(160);
  }
  await page.waitForTimeout(350);
  await page.mouse.move(800, 500);
  await page.mouse.down({ button: 'right' });
  await page.mouse.move(650, 430, { steps: 12 });
  await page.mouse.up({ button: 'right' });
  await page.waitForTimeout(600);

  // 1) Place a tree from Persian search, then a wall.
  await search('درخت');
  await placeByClick(0, 580, 660);
  await search('دیوار');
  await placeByClick(0, 900, 660);

  // 2) Place an Infernus from English search.
  await search('Infernus');
  await placeByClick(0, 740, 680);

  await page.waitForTimeout(500);
  await page.screenshot({ path: join(outDir, '02-vehicle-selected.png'), timeout: 60000 });
  const state1 = await page.evaluate(() => window.__SANFORGE_SCENE.debugState());

  // 3) Edit the selected vehicle's rotation and position via the inspector form.
  const rotInput = page.locator('.inspector .field input[type="number"]').last();
  await rotInput.fill('45');
  await rotInput.press('Enter');
  await page.waitForTimeout(500);
  const xInput = page.locator('.inspector .coord-grid input').first();
  await xInput.fill('1620');
  await xInput.press('Enter');
  await page.waitForTimeout(600);
  await page.screenshot({ path: join(outDir, '03-inspector-edit.png'), timeout: 60000 });

  // 4) Show the Persian tree search results with the placed scene.
  await search('درخت');
  await page.locator('nav.bookmarks button', { hasText: 'همهٔ جزیره' }).click().catch(() => {});
  await page.waitForTimeout(300);
  await page.locator('nav.bookmarks button', { hasText: 'لوس سانتوس' }).click();
  await waitFlight();
  await page.waitForTimeout(300);
  await page.screenshot({ path: join(outDir, '01-search-to-place.png'), timeout: 60000 });

  const state = await page.evaluate(async () => {
    const res = await fetch('/api/state');
    return res.json();
  });
  const nodes = Object.values(state.ir.nodes).map((e) => ({
    type: e.node.type,
    name: e.name,
    model: e.node.model ?? e.node.skin,
    pos: e.node.pos,
    rot: e.node.rot,
  }));
  writeFileSync(join(outDir, 'report.json'), JSON.stringify({ scene: state1, nodes }, null, 2) + '\n');
  console.log('placed nodes:', JSON.stringify(nodes));
  if (nodes.length < 3) {
    console.error('FAIL: expected at least 3 placed nodes');
    process.exitCode = 1;
  }
  if (errors.length > 0) {
    console.error('Page errors:', errors.slice(0, 5));
    process.exitCode = 1;
  }
} finally {
  await browser.close();
  await server.stop();
}
