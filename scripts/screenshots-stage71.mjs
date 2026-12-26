#!/usr/bin/env node
// Stage 71: automated classic SA-MP compatibility matrix (full, generated from
// codegen metadata + real classic warnings), shown in-tool FA/EN + JSON export.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage71-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4829';

const outDir = 'screenshots/stage-71';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const getMatrix = async () => (await (await fetch(`${server.url}/api/compat-matrix`)).json());

const apply = await (
  await fetch(`${server.url}/api/templates/apply`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ id: 'full_rp' }),
  })
).json();
// Seed an object + vehicle so the fallback/warned rows are active in project.
await fetch(`${server.url}/api/transaction`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    label_fa: 'نمونه‌های ماتریس سازگاری',
    actor: 'human',
    commands: [
      {
        type: 'place_object',
        id: '71000000-0000-4000-8000-000000000001',
        name: 'ستون ماتریس',
        model: 1225,
        pos: { x: 1500, y: -1700, z: 15 },
        rot: { x: 0, y: 0, z: 0 },
      },
      {
        type: 'place_vehicle',
        id: '71000000-0000-4000-8000-000000000002',
        name: 'Infernus',
        model: 411,
        pos: { x: 1510, y: -1700, z: 15 },
        rot: { x: 0, y: 0, z: 0 },
        color1: 1,
        color2: 1,
      },
    ],
  }),
});

const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const errors = [];
const report = { errors, checks: {}, metrics: {}, templateApplied: apply.ok === true };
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
  await page.waitForSelector('[data-compat-panel]', { timeout: 10000 });
  await page.waitForSelector('.compat-panel .c-row', { timeout: 10000 });
  await page.locator('[data-compat-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '01-compat-matrix-fa.png'), timeout: 60000 });

  const apiMatrix = await getMatrix();
  const faSummary = await page.locator('.compat-panel .c-summary').innerText();

  // Filter to fallback/warned rows and capture real classic warnings.
  await page.locator('.compat-panel .cf').nth(2).click();
  await page.waitForTimeout(250);
  await settle();
  await page.screenshot({ path: join(outDir, '02-compat-warnings-fa.png'), timeout: 60000 });
  const filteredRows = await page.locator('.compat-panel .c-row').count();
  const warningTexts = await page.locator('.compat-panel .c-warning').allInnerTexts();

  // Download the generated matrix JSON via the real UI button.
  await page.locator('.compat-panel .cf').first().click();
  const [download] = await Promise.all([
    page.waitForEvent('download', { timeout: 10000 }),
    page.locator('.compat-download').click(),
  ]);
  const matrixPath = join(outDir, 'compat-matrix.json');
  await download.saveAs(matrixPath);
  const exported = JSON.parse(readFileSync(matrixPath, 'utf8'));

  // English labels + full matrix view.
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('[data-compat-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '03-compat-matrix-en.png'), timeout: 60000 });
  const enPanel = await page.locator('[data-compat-panel]').innerText();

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

  const rowIds = apiMatrix.rows.map((r) => r.id);
  const requiredIds = [
    'placement.object', 'placement.vehicle', 'placement.spawn', 'include.stdlib',
    'database.sqlite', 'database.mysql', 'map.dynamic_objects',
    'openmp.object_draw_distance', 'openmp.player_weather', 'openmp.components_config',
    'world.depth', 'system.accounts', 'ui.dialogs', 'ui.textdraws', 'system.jobs',
    'system.factions', 'system.economy', 'system.shops', 'system.houses',
    'system.vehicles', 'system.inventory', 'system.police', 'system.missions',
    'logic.rules', 'world.atmosphere', 'system.admin', 'system.races', 'code.fragments',
  ];
  const classicWarnings = apiMatrix.rows.filter((r) => r.classic.warning_fa).map((r) => r.classic.warning_fa);
  const apiWarnings = apiMatrix.classic_export_warnings ?? [];
  report.metrics = {
    summary: apiMatrix.summary,
    rows: apiMatrix.rows.length,
    filteredRows,
    warningRows: classicWarnings.length,
    warningExcerpts: classicWarnings.slice(0, 5),
    classicExportWarnings: apiWarnings.length,
    exportedMatchesApi: JSON.stringify(exported.rows?.length) === JSON.stringify(apiMatrix.rows.length),
  };
  report.checks = {
    matrixSchemaOk: apiMatrix.schema === 'sanforge-compat-matrix/v1' && apiMatrix.target_primary === 'open.mp',
    matrixCoversEverySystem: requiredIds.every((id) => rowIds.includes(id)) && apiMatrix.rows.length >= 26,
    generatedStatusesConsistent:
      apiMatrix.rows.every((r) => ['works', 'fallback', 'warned', 'plugin', 'disabled'].includes(r.openmp.status) && ['works', 'fallback', 'warned', 'plugin', 'disabled'].includes(r.classic.status)) &&
      apiMatrix.summary.total === apiMatrix.rows.length &&
      apiMatrix.summary.classic_fallback > 0 && apiMatrix.summary.classic_warned > 0,
    warningsFromClassicMetadata:
      classicWarnings.length >= 3 &&
      classicWarnings.every((w) => apiWarnings.includes(w)) &&
      warningTexts.some((w) => w.includes('فاصلهٔ نمایش آبجکت')) &&
      warningTexts.some((w) => w.includes('AddStaticVehicleEx') || w.includes('آب‌وهوا')),
    activeProjectRowsMarked: apiMatrix.rows.some((r) => r.id === 'placement.object' && r.present) &&
      apiMatrix.rows.some((r) => r.id === 'system.jobs' && r.present) &&
      apiMatrix.rows.some((r) => !r.present),
    uiSummaryMatches: faSummary.includes('کل قابلیت‌ها') && faSummary.includes(String(apiMatrix.summary.total)),
    uiShowsFilteredWarnings: filteredRows > 0 && filteredRows < apiMatrix.rows.length,
    jsonDownloadedFromUi: exported.schema === 'sanforge-compat-matrix/v1' &&
      exported.rows.length === apiMatrix.rows.length &&
      exported.summary.classic_fallback === apiMatrix.summary.classic_fallback,
    englishLabels: enPanel.includes('Full SA-MP classic compatibility matrix') &&
      enPanel.includes('Download JSON') && enPanel.includes('Fallback / warned'),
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
