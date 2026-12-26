#!/usr/bin/env node
// Stage 10 screenshot gate: scene depth (layers, zones, interiors, checkpoints,
// pickups, 3D labels, enter/exit, streamer-aware object budgets).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/stage-10';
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

const report = { canvasShare: 0, layers: 0, worldNodes: 0, checks: {}, errors };

try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(1200);

  // Fly to Los Santos before adding world-depth nodes.
  await page.locator('nav.bookmarks button', { hasText: 'لوس سانتوس' }).click();
  await page.waitForTimeout(2200);

  // Open scene drawer from the sidebar.
  await page.locator('nav.sidebar button[title*="صحنه"]').click();
  await page.waitForTimeout(400);

  // Build layers and world nodes through the real UI buttons (Command Bus).
  await page.locator('button.mini-add').click();
  await page.waitForTimeout(350);
  for (const label of ['قلمرو گنگ', 'ناحیهٔ امن', 'چک‌پوینت', 'پیکاپ', 'لیبل ۳بعدی', 'ورودی/خروجی', 'اینتریور']) {
    await page.locator('button.action-btn', { hasText: label }).first().click();
    await page.waitForTimeout(280);
  }
  // Add a few placed objects via the real search flow so budgets show scene objects.
  await page.locator('.search-input').fill('دیوار');
  await page.waitForTimeout(500);
  for (let i = 0; i < 2; i += 1) {
    await page.locator('.result-quick').nth(i).click();
    await page.waitForTimeout(350);
  }
  await page.locator('.search-input').fill('');
  await page.waitForTimeout(300);
  await shot('01-scene-layers-budget.png');

  // Close drawer for a clean map overview of zones/markers.
  await page.locator('aside.drawer .close').click();
  await page.waitForTimeout(450);
  // Zoom towards the placed cluster and select a zone to show inspector.
  await page.mouse.move(720, 460);
  for (let i = 0; i < 7; i += 1) {
    await page.mouse.wheel(0, -420);
    await page.waitForTimeout(130);
  }
  await page.waitForTimeout(900);
  await shot('02-world-depth-on-map.png');

  const metrics = await page.evaluate(async () => {
    const state = await (await fetch('/api/state')).json();
    const nodes = Object.values(state.ir.nodes);
    const canvas = document.querySelector('canvas#viewport');
    const rect = canvas?.getBoundingClientRect();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (window.innerWidth * window.innerHeight) : 0,
      layers: state.ir.systems?.layers?.length ?? 0,
      worldNodes: nodes.filter((n) => !['object', 'vehicle', 'spawn'].includes(n.node.type)).length,
      nodeTypes: nodes.map((n) => n.node.type),
      creator: document.querySelector('.creator')?.textContent?.includes('ساختهٔ امین') ?? false,
      budgetVisible: Boolean(document.querySelector('.budget-grid')),
    };
  });
  report.canvasShare = Number(metrics.canvasShare.toFixed(4));
  report.layers = metrics.layers;
  report.worldNodes = metrics.worldNodes;
  report.nodeTypes = metrics.nodeTypes;
  report.checks = {
    canvasAtLeast90: report.canvasShare >= 0.9,
    layerCreated: metrics.layers >= 1,
    worldNodesCreated: metrics.worldNodes >= 7,
    creatorPresent: metrics.creator,
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
} finally {
  await browser.close();
  await server.stop();
}
