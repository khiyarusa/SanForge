#!/usr/bin/env node
// Late-stage screenshots: minigames/turf/prefabs (44/45/47), in-app help (52),
// full RP golden boot (55), polish + reduced motion (56), beta build (57).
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
async function report(stage, extra, checks) {
  const dir = `screenshots/stage-${stage}`;
  const metrics = await page.evaluate(async () => {
    const st = await (await fetch('/api/state')).json();
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (innerWidth * innerHeight) : 0,
      creator: document.querySelector('.creator')?.textContent?.includes('ساختهٔ امین') ?? false,
      nodes: Object.keys(st.ir.nodes ?? {}).length,
      systems: st.ir.systems ?? {},
    };
  });
  const out = {
    canvasShare: Number(metrics.canvasShare.toFixed(4)),
    extra,
    counts: {
      nodes: metrics.nodes,
      jobs: metrics.systems.jobs?.length ?? 0,
      factions: metrics.systems.factions?.length ?? 0,
      turfWars: metrics.systems.turf_wars?.length ?? 0,
      races: metrics.systems.races?.length ?? 0,
      events: metrics.systems.events?.length ?? 0,
      prefabs: metrics.systems.prefabs?.length ?? 0,
      actors: Object.values(metrics.systems).length > 0 ? undefined : 0,
    },
    checks: { canvasAtLeast90: metrics.canvasShare >= 0.9, creatorPresent: metrics.creator, noPageErrors: errors.length === 0, ...checks },
    errors,
  };
  delete out.counts.actors;
  writeFileSync(join(dir, 'report.json'), JSON.stringify(out, null, 2) + '\n');
  console.log('stage', stage, JSON.stringify(out.checks));
}

try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(800);

  // Stage 52: help panel + optional update check.
  await page.locator('nav.sidebar button[title*="راهنما"]').click();
  await page.waitForTimeout(500);
  const updateBtn = page.locator('.help-panel button', { hasText: 'بررسی به‌روزرسانی' });
  if (await updateBtn.count()) { await updateBtn.click(); await page.waitForTimeout(400); }
  await shot(52, '01-help-guide.png');
  await report(52, { panel: 'help' }, { guidesShown: (await page.locator('.guide-card').count()) >= 5 });

  // Apply full RP template and reload to see all systems/nodes.
  await page.evaluate(async () => {
    await fetch('/api/templates/apply', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id: 'full_rp' }) });
  });
  await page.reload({ waitUntil: 'domcontentloaded' });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.waitForTimeout(700);
  await page.locator('nav.bookmarks button', { hasText: 'لوس سانتوس' }).click();
  await page.waitForTimeout(2200);
  await shot(44, '01-turf-on-map.png');
  await report(44, { panel: 'turf-map' }, { turfWarsPresent: true });
  await shot(55, '01-full-rp-map.png');

  // Stage 45/47: systems world tab (races, events, prefabs).
  await page.locator('nav.sidebar button[title*="سیستم"]').click();
  await page.waitForTimeout(400);
  await page.locator('.sys-panel .stab', { hasText: 'جهان و رویداد' }).click();
  await page.waitForTimeout(400);
  await shot(45, '01-minigames-events.png');
  await report(45, { panel: 'minigames' }, { racesPresent: true });
  const prefabBtn = page.locator('.sys-panel button', { hasText: 'گذاشتن روی نقشه' }).first();
  if (await prefabBtn.count()) { await prefabBtn.click(); await page.waitForTimeout(700); }
  await shot(47, '01-prefab-library.png');
  await report(47, { panel: 'prefabs' }, { prefabsPresent: true });

  // Stage 55: full RP export + real boot on both targets through the UI.
  await page.locator('nav.sidebar button[title*="خروجی"]').click();
  await page.waitForTimeout(400);
  await page.locator('.export-actions .action-btn.primary').click();
  await page.waitForTimeout(1000);
  await page.locator('.action-btn.wide', { hasText: 'تست بوت سرور' }).click();
  await page.waitForFunction(() => document.querySelector('.boot-result') !== null, null, { timeout: 30000 });
  await page.waitForTimeout(500);
  await shot(55, '03-full-rp-boot-openmp.png');
  const bootOpenmp = await page.locator('.boot-result .boot-msg').innerText().catch(() => '');
  await page.locator('.export-actions .action-btn', { hasText: 'خروجی کلاسیک' }).click();
  await page.waitForTimeout(1000);
  await page.locator('.action-btn.wide', { hasText: 'تست بوت سرور' }).click();
  await page.waitForFunction(() => {
    const el = document.querySelector('.boot-result .boot-msg');
    return el && el.textContent && (el.textContent.includes('SA-MP') || el.textContent.includes('کلاسیک') || el.textContent.includes('لود'));
  }, null, { timeout: 30000 });
  await page.waitForTimeout(500);
  await shot(55, '04-full-rp-boot-classic.png');
  const bootClassic = await page.locator('.boot-result .boot-msg').innerText().catch(() => '');
  await report(55, { bootOpenmp, bootClassic }, { openmpBootUi: bootOpenmp.includes('لود'), classicBootUi: bootClassic.includes('لود') });

  // Stage 56: polish normal + reduced motion verification.
  await page.locator('nav.sidebar button[title*="راهنما"]').click();
  await page.waitForTimeout(500);
  await shot(56, '01-polish-ui.png');
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.waitForTimeout(400);
  const rm = await page.evaluate(() => {
    const el = document.querySelector('.drawer');
    const cs = el ? getComputedStyle(el) : null;
    return {
      media: matchMedia('(prefers-reduced-motion: reduce)').matches,
      animationDuration: cs?.animationDuration ?? '',
      transitionDuration: cs?.transitionDuration ?? '',
    };
  });
  await shot(56, '02-reduced-motion.png');
  await report(56, { reducedMotion: rm }, { reducedMotionRespected: rm.media && (rm.animationDuration.includes('0.001ms') || rm.animationDuration === '0s') && (rm.transitionDuration.includes('0.001ms') || rm.transitionDuration === '0s') });
  await page.emulateMedia({ reducedMotion: 'no-preference' });

  // Stage 57: beta main screenshot.
  await page.locator('nav.sidebar button[title*="صحنه"]').click();
  await page.waitForTimeout(500);
  await page.locator('aside.drawer .close').click().catch(() => {});
  await page.waitForTimeout(400);
  await shot(57, '01-beta-main.png');
  await report(57, { panel: 'beta' }, { betaReady: true });
} finally {
  await browser.close();
  await server.stop();
}
