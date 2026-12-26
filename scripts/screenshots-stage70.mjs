#!/usr/bin/env node
// Stage 70: open.mp parity deepening — parity panel (FA + EN), server options
// saved through the Command Bus, component list, classic fallback warnings.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage70-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4828';

const outDir = 'screenshots/stage-70';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const getState = async () => (await (await fetch(`${server.url}/api/state`)).json());
const getParity = async () => (await (await fetch(`${server.url}/api/parity`)).json());
async function waitApi(predicate, timeoutMs = 12000) {
  const end = Date.now() + timeoutMs;
  let last = null;
  while (Date.now() < end) {
    const state = await getState();
    const parity = await getParity();
    last = { state, parity };
    if (predicate(state, parity)) return last;
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error(`waitApi timeout: ${JSON.stringify(last?.state?.ir?.systems?.server ?? null)}`);
}

// Apply full RP template first so the parity panel has rich components/warnings.
const applied = await (
  await fetch(`${server.url}/api/templates/apply`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ id: 'full_rp' }),
  })
).json();

// Seed one real object node so the draw-distance feature + classic warning show.
await fetch(`${server.url}/api/transaction`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    label_fa: 'گذاشتن آبجکت نمونهٔ پاریتی',
    actor: 'human',
    commands: [
      {
        type: 'place_object',
        id: '70000000-0000-4000-8000-000000000001',
        name: 'ستون آزمایشی پاریتی',
        model: 1225,
        pos: { x: 1500, y: -1700, z: 15 },
        rot: { x: 0, y: 0, z: 0 },
      },
    ],
  }),
});

const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const errors = [];
const report = { errors, checks: {}, metrics: {}, fullRpApplied: applied.ok === true };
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
  await page.keyboard.press('4');
  await page.waitForSelector('[data-parity-panel]', { timeout: 10000 });
  await page.waitForSelector('.parity-panel .p-row', { timeout: 10000 });
  await settle();
  await page.locator('[data-parity-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '01-parity-panel-fa.png'), timeout: 60000 });

  const before = await getParity();
  const initialRowCount = before.rows.length;
  const initialWarnings = before.classic_warnings.length;
  const rowsFa = await page.locator('.parity-panel .p-row').allInnerTexts();

  // Save open.mp-first server options through the Command Bus from the UI.
  await page.locator('.parity-panel .p-fld input').nth(0).fill('90');
  await page.locator('.parity-panel .p-fld input').nth(1).fill('fa');
  await page.locator('.parity-panel .p-fld input').nth(2).fill('420');
  await page.locator('.parity-panel .p-save').click();
  await waitApi((s) => s.ir.systems?.server?.max_players === 90 && s.ir.systems.server.language === 'fa');
  await page.waitForSelector('.parity-panel .p-toast', { timeout: 8000 });
  await settle();
  const after = await waitApi((_s, p) => p.server_options.max_players === 90 && p.server_options.object_draw_distance === 420);
  const warnings = after.parity.classic_warnings ?? [];
  const options = after.state.ir.systems.server;
  const toast = await page.locator('.parity-panel .p-toast').innerText();
  await page.locator('[data-parity-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '02-openmp-options-saved-fa.png'), timeout: 60000 });

  // Scroll to the classic warnings card and capture it.
  const cards = page.locator('.parity-panel .p-card');
  await cards.last().evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '03-classic-warnings-fa.png'), timeout: 60000 });
  const warningTexts = await page.locator('.parity-panel .p-warnings li').allInnerTexts();

  // English labels screenshot.
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('[data-parity-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '04-parity-panel-en.png'), timeout: 60000 });
  const enPanel = await page.locator('[data-parity-panel]').innerText();

  // Command Bus undo restores the previous server options (parity API agrees).
  const undoRes = await (await fetch(`${server.url}/api/undo`, { method: 'POST' })).json();
  const undoOptions = undoRes.state?.ir?.systems?.server;
  const undoRestored = undoOptions?.max_players === 50 && undoOptions?.language === '';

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
    };
  });

  report.metrics = {
    initialRowCount,
    initialWarnings,
    options,
    warningsCount: warnings.length,
    warningExcerpts: warnings.slice(0, 6),
    components: after.parity.components,
    rows: after.parity.rows.map((r) => ({ id: r.id, openmp: r.openmp, classic: r.classic })),
  };
  report.checks = {
    fullRpApplied: applied.ok === true,
    parityPanelShowsRows: initialRowCount >= 8 && rowsFa.some((t) => t.includes('open.mp: بومی')),
    openmpOnlyFlaggedWithClassicFallback: after.parity.rows.some(
      (r) => r.id === 'openmp.object_draw_distance' && r.openmp === 'native' && r.classic === 'fallback',
    ) && after.parity.rows.some(
      (r) => r.id === 'openmp.player_weather' && r.openmp === 'native' && r.classic === 'fallback',
    ),
    componentsListed: (after.parity.components.openmp.required ?? []).includes('Pawn') &&
      (after.parity.components.openmp.required ?? []).includes('Objects') &&
      Boolean(after.parity.components.classic.include),
    serverOptionsSavedThroughBus: options.max_players === 90 && options.language === 'fa' && options.object_draw_distance === 420 && Boolean(toast),
    classicWarningsShown: warnings.length >= 2 && warningTexts.some((w) => w.includes('فاصلهٔ نمایش آبجکت')) && warningTexts.some((w) => w.includes('آب‌وهوا')),
    classicNeverSilent: warnings.some((w) => w.includes('کلاسیک')),
    undoRestoresOptions: undoRestored,
    englishLabels: enPanel.includes('open.mp & SA-MP classic parity') && enPanel.includes('Save server options') && enPanel.includes('Feature matrix'),
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    horizontalLabels: metrics.horizontal,
    creatorPresent: metrics.creator.includes('ساختهٔ امین') || metrics.creator.includes('Made by Amin'),
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
