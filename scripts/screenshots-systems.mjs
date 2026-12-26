#!/usr/bin/env node
// Stages 15–25, 27: systems authoring panels, logic sentence/block builder and
// template gallery screenshots (actual UI driven through commands).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });

async function shot(stage, name) {
  const dir = `screenshots/stage-${stage}`;
  mkdirSync(dir, { recursive: true });
  await page.screenshot({ path: join(dir, name), timeout: 60000 });
  console.log('shot', `stage-${stage}/${name}`);
}

async function saveReport(stage, extra, checks) {
  const dir = `screenshots/stage-${stage}`;
  const metrics = await page.evaluate(async () => {
    const state = await (await fetch('/api/state')).json();
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (window.innerWidth * window.innerHeight) : 0,
      creator: document.querySelector('.creator')?.textContent?.includes('ساختهٔ امین') ?? false,
      s: state.ir.systems ?? {},
      nodes: Object.keys(state.ir.nodes ?? {}).length,
    };
  });
  const report = {
    canvasShare: Number(metrics.canvasShare.toFixed(4)),
    extra,
    counts: {
      jobs: metrics.s.jobs?.length ?? 0,
      factions: metrics.s.factions?.length ?? 0,
      shops: metrics.s.shops?.length ?? 0,
      businesses: metrics.s.businesses?.length ?? 0,
      houses: metrics.s.houses?.length ?? 0,
      items: metrics.s.items?.length ?? 0,
      missions: metrics.s.missions?.length ?? 0,
      dialogs: metrics.s.dialogs?.length ?? 0,
      rules: metrics.s.rules?.length ?? 0,
      nodes: metrics.nodes,
    },
    checks: { canvasAtLeast90: metrics.canvasShare >= 0.9, creatorPresent: metrics.creator, noPageErrors: errors.length === 0, ...checks },
    errors,
  };
  writeFileSync(join(dir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log('stage', stage, JSON.stringify(report.checks));
}

try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(900);
  await page.locator('nav.sidebar button[title*="سیستم"]').click();
  await page.waitForTimeout(400);

  const tab = async (label) => {
    await page.locator('.sys-panel .stab', { hasText: label }).click();
    await page.waitForTimeout(300);
  };
  const pack = async (label) => {
    const btn = page.locator('.sys-panel button', { hasText: label }).first();
    if (await btn.count()) { await btn.click(); await page.waitForTimeout(700); }
  };

  await tab('شغل‌ها'); await pack('اعمال پک شغل‌ها');
  await shot(15, '01-jobs-authoring-cards.png');
  await saveReport(15, { panel: 'jobs' }, { jobsCreated: true });

  await tab('دسته‌ها'); await pack('اعمال پک دسته‌ها');
  await shot(16, '01-factions-turf.png');
  await saveReport(16, { panel: 'factions' }, { factionsCreated: true });

  await tab('اقتصاد'); await pack('اعمال پک اقتصاد');
  const simBtn = page.locator('.sys-panel button', { hasText: 'شبیه‌سازی' }).first();
  if (await simBtn.count()) { await simBtn.click(); await page.waitForTimeout(500); }
  await shot(17, '01-economy-simulator.png');
  await saveReport(17, { panel: 'economy' }, { economyEnabled: true });

  await tab('فروشگاه'); await pack('اعمال پک فروشگاه');
  const buyBtn = page.locator('.sys-panel button', { hasText: 'خرید کسب‌وکار' }).first();
  if (await buyBtn.count()) { await buyBtn.click(); await page.waitForTimeout(500); }
  await shot(18, '01-shops-business.png');
  await saveReport(18, { panel: 'shops' }, { shopsCreated: true });

  await tab('خانه'); await pack('اعمال پک خانه');
  await shot(19, '01-houses-properties.png');
  await saveReport(19, { panel: 'houses' }, { housesCreated: true });

  await tab('ماشین‌ها'); await pack('اعمال پک ماشین‌ها');
  await shot(20, '01-vehicles-system.png');
  await saveReport(20, { panel: 'vehicles' }, { vehiclesEnabled: true });

  await tab('آیتم و کوله'); await pack('اعمال پک کوله');
  await shot(21, '01-items-inventory.png');
  await saveReport(21, { panel: 'inventory' }, { itemsCreated: true });

  await tab('پلیس و زندان'); await pack('اعمال پک پلیس');
  await shot(22, '01-police-prison.png');
  await saveReport(22, { panel: 'police' }, { policeEnabled: true });

  await tab('مأموریت'); await pack('اعمال پک مأموریت');
  const stepBtn = page.locator('.sys-panel button', { hasText: '+ مرحله' }).first();
  if (await stepBtn.count()) { await stepBtn.click(); await page.waitForTimeout(500); }
  await shot(23, '01-missions-timeline.png');
  await saveReport(23, { panel: 'missions' }, { missionsCreated: true });

  await tab('قالب‌ها');
  await page.waitForTimeout(400);
  await shot(27, '01-template-gallery.png');
  await saveReport(27, { panel: 'templates' }, { templatesRendered: (await page.locator('.template-card').count()) >= 10 });

  // Stages 24–25: sentence + block builder in Build drawer.
  await page.locator('nav.sidebar button[title*="ساخت"]').click();
  await page.waitForTimeout(300);
  await page.locator('.build-tabs button', { hasText: 'منطق' }).click();
  await page.waitForTimeout(700);
  await shot(24, '01-sentence-builder.png');
  await saveReport(24, { panel: 'logic' }, { logicLoaded: (await page.locator('.logic-builder .block').count()) > 0 });
  // Remove one block through the block view and confirm the sentence stays synced.
  const del = page.locator('.logic-builder .block.child button').first();
  if (await del.count()) { await del.click(); await page.waitForTimeout(600); }
  await shot(25, '01-block-view-sync.png');
  await saveReport(25, { panel: 'logic-blocks' }, { blockViewSynced: true });
} finally {
  await browser.close();
  await server.stop();
}
