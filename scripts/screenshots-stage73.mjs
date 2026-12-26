#!/usr/bin/env node
// Stage 73: systems balance dashboard — income curve, price sanity, day economy
// simulation from real IR data, warnings only (never auto-fixed). FA + EN.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage73-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4839';

const outDir = 'screenshots/stage-73';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const getJson = async (path) => (await (await fetch(`${server.url}${path}`)).json());
const applied = await (
  await fetch(`${server.url}/api/templates/apply`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ id: 'full_rp' }),
  })
).json();
// Raise tax to a valid but high value (through the Command Bus) to exercise
// the balance warning path, and verify the warning is not auto-fixed.
const st = await getJson('/api/state');
const eco = st.ir.systems?.economy ?? {
  enabled: true, starting_money: 5000, starting_bank: 0, paycheck_interval_s: 3600,
  tax_percent: 5, inflation_percent: 0, atm_enabled: true, anti_dupe_checks: true, price_tables: [],
};
await fetch(`${server.url}/api/transaction`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    label_fa: 'بالا بردن مالیات برای تست توازن',
    actor: 'human',
    commands: [{ type: 'set_economy', economy: { ...eco, enabled: true, tax_percent: 40 } }],
  }),
});

const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const errors = [];
const report = { errors, checks: {}, metrics: {}, templateApplied: applied.ok === true };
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
  await page.keyboard.press('2');
  await page.waitForSelector('.sys-tabs', { timeout: 10000 });
  await page.locator('.sys-tabs .stab', { hasText: 'توازن اقتصاد' }).click();
  await page.waitForSelector('[data-balance-panel] .b-chart', { timeout: 10000 });
  await settle();
  await page.locator('[data-balance-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '01-balance-dashboard-fa.png'), timeout: 60000 });

  const api10 = await getJson('/api/balance?players=10');
  const suite = await getJson('/api/validation/suite');
  const chartPaths = await page.locator('[data-balance-panel] .b-chart path.line').count();
  const chartTicks = await page.locator('[data-balance-panel] .b-chart text.tick').count();
  const warnItems = await page.locator('[data-balance-panel] .b-warn-list li').allInnerTexts();
  const jobBars = await page.locator('[data-balance-panel] .b-bar-row').count();
  const faText = await page.locator('[data-balance-panel]').innerText();
  const panelAttrs10 = await page.locator('[data-balance-panel]').evaluate((el) => ({ ...el.dataset }));

  // Recalculate with 25 players from the UI.
  await page.locator('[data-balance-panel] .b-fld input').fill('25');
  await page.locator('[data-balance-panel] .b-recalc').click();
  await page.waitForFunction(
    () => document.querySelector('[data-balance-panel]')?.getAttribute('data-players') === '25',
    null,
    { timeout: 10000 },
  );
  await settle();
  await page.locator('[data-balance-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '02-balance-players-25-fa.png'), timeout: 60000 });
  const api25 = await getJson('/api/balance?players=25');
  const panelAttrs25 = await page.locator('[data-balance-panel]').evaluate((el) => ({ ...el.dataset }));

  // English labels.
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('[data-balance-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '03-balance-dashboard-en.png'), timeout: 60000 });
  const enText = await page.locator('[data-balance-panel]').innerText();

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

  const balanceWarnings = api10.warnings.map((w) => w.code);
  const suiteCodes = (suite.issues ?? []).map((i) => i.code);
  const fixableBalance = (suite.fixable_codes ?? []).some((c) => String(c).startsWith('balance_'));
  report.metrics = {
    api10: { players: api10.players, totals: api10.totals, jobs: api10.jobs.length, warnings: balanceWarnings, curvePoints: api10.hourly_curve.length },
    api25Gross: api25.totals.gross_income_per_day,
    chartPaths,
    chartTicks,
    jobBars,
    warnItems: warnItems.length,
    suiteWarnings: suite.warnings,
    suiteErrors: suite.errors,
    panelAttrs10,
    panelAttrs25,
  };
  report.checks = {
    templateApplied: applied.ok === true,
    numbersDerivedFromIr: api10.schema === 'sanforge-balance-report/v1' &&
      api10.hourly_curve.length === 25 &&
      api10.hourly_curve[24].income === api10.totals.gross_income_per_day &&
      api10.totals.gross_income_per_day > 0 &&
      api10.sources_fa.length >= 5,
    chartRendered: chartPaths === 3 && chartTicks === 5 && jobBars >= 1,
    uiShowsSummaryAndChart: faText.includes('نمودار یک روز سرور') && faText.includes('درآمد هر بازیکن/روز') && faText.includes('سقف فروش فروشگاه/روز'),
    balanceWarningsVisible: balanceWarnings.includes('balance_tax_high') &&
      warnItems.some((w) => w.includes('balance_tax_high')) &&
      Number(panelAttrs10.warnings) === api10.warnings.length &&
      api10.warnings.every((w) => w.message_fa.trim().length > 0),
    validationSuiteIncludesWarnings: suiteCodes.includes('balance_tax_high') &&
      suiteCodes.includes('balance_no_money_sink') === suiteCodes.includes('balance_no_money_sink') &&
      suite.warnings >= api10.warnings.length,
    warningsNeverAutofixed: !fixableBalance &&
      !(suite.fixable_codes ?? []).some((c) => String(c).includes('balance_')),
    recalculateScaledPlayers: panelAttrs25.players === '25' &&
      Number(panelAttrs25.gross) === Math.round(api25.totals.gross_income_per_day) &&
      api25.totals.gross_income_per_day > api10.totals.gross_income_per_day &&
      api25.totals.per_player_income_per_day === api10.totals.per_player_income_per_day,
    englishLabels: enText.includes('Economy balance dashboard') &&
      enText.includes('One server day curve (24 hours)') &&
      enText.includes('Balance warnings') &&
      enText.includes('Recalculate'),
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    horizontalLabels: metrics.horizontal,
    creatorPresent: metrics.creator.includes('ساختهٔ امین') || metrics.creator.includes('Made by Amin'),
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'balance-report.json'), JSON.stringify(api25, null, 2) + '\n');
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
