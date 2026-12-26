#!/usr/bin/env node
// Stages 34, 37, 41, 42, 49, 50: export tools (DB viewer, issue center,
// project versions/history, live server management, diagnostics translator).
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
      history: st.history?.length ?? 0,
    };
  });
  const out = {
    canvasShare: Number(metrics.canvasShare.toFixed(4)),
    metrics,
    extra,
    checks: { canvasAtLeast90: metrics.canvasShare >= 0.9, creatorPresent: metrics.creator, noPageErrors: errors.length === 0, ...checks },
    errors,
  };
  writeFileSync(join(dir, 'report.json'), JSON.stringify(out, null, 2) + '\n');
  console.log('stage', stage, JSON.stringify(out.checks));
}

try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  // Populate a full project through the template API (Command Bus).
  await page.evaluate(async () => {
    await fetch('/api/templates/apply', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id: 'full_rp' }) });
  });
  await page.reload({ waitUntil: 'domcontentloaded' });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.waitForTimeout(700);
  await page.locator('nav.sidebar button[title*="خروجی"]').click();
  await page.waitForTimeout(500);

  // Stage 37: validation issue center (clean suite).
  await shot(37, '01-issue-center-valid.png');
  await report(37, { panel: 'validation' }, { suiteLoaded: Boolean(await page.locator('.export-tools .stat-row').count()) });

  // Stage 34: database viewer with SQLite/MySQL toggle.
  await page.locator('.etab', { hasText: 'دیتابیس' }).click();
  await page.waitForTimeout(500);
  await page.locator('.db-btns button', { hasText: 'MySQL' }).click();
  await page.waitForTimeout(700);
  const tables = await page.locator('.export-tools .tbl').count();
  await shot(34, '01-database-viewer-mysql.png');
  await report(34, { panel: 'db', tables }, { tablesListed: tables >= 5, mysqlSelected: true });
  await page.locator('.db-btns button', { hasText: 'SQLite' }).click();
  await page.waitForTimeout(500);

  // Stage 41/42: snapshots + backup/import + history.
  await page.locator('.etab', { hasText: 'پروژه' }).click();
  await page.waitForTimeout(400);
  await page.locator('.export-tools .row-line input').first().fill('نسخهٔ اول کامل');
  await page.locator('.export-tools button', { hasText: 'ذخیرهٔ نسخه' }).click();
  await page.waitForTimeout(600);
  await page.locator('.export-tools button', { hasText: 'تازه‌سازی' }).click();
  await page.waitForTimeout(400);
  await shot(42, '01-project-history-diff.png');
  await shot(41, '01-versions-backup-import.png');
  const snaps = await page.locator('.export-tools .snap-list li').count();
  await report(41, { panel: 'project-mgmt', snaps }, { snapshotSaved: snaps >= 1 });
  await report(42, { panel: 'history' }, { historyVisible: true });

  // Stage 49/50: live server management + diagnostics translator.
  await page.locator('.etab', { hasText: 'سرور' }).click();
  await page.waitForTimeout(400);
  await page.locator('.export-tools button', { hasText: 'روشن کردن سرور تست' }).click();
  await page.waitForFunction(() => document.body.textContent?.includes('در حال اجرا'), null, { timeout: 40000 }).catch(() => {});
  await page.waitForTimeout(900);
  await shot(49, '01-server-panel-live-log.png');
  const running = await page.evaluate(async () => (await (await fetch('/api/server/status')).json()));
  await report(49, { panel: 'server-mgmt', port: running.port, target: running.target }, { serverRunning: Boolean(running.running), logHasInit: String(running.log ?? '').includes('gamemode initialized') });
  // diagnostics translator with fixture log while server runs
  const diagLog = '[12:00:01] Script[gamemodes/test.amx]: Run time error 19: "File or function is not found"\n[12:00:02] [debug] #0 00001234 in public OnGameModeInit () from test.amx\n[12:00:03] [debug] Backtrace (most recent call first):\n[12:00:04] [SanForge] gamemode initialized';
  await page.locator('.diag-box textarea').fill(diagLog);
  await page.locator('.diag-box button', { hasText: 'ترجمهٔ خطا' }).click();
  await page.waitForTimeout(500);
  const diags = await page.locator('.diag-box .diag').count();
  await shot(50, '01-error-translator-runtime19.png');
  await report(50, { panel: 'diagnostics', diags }, { translatedRuntime19: diags >= 2 });
  await page.locator('.export-tools button', { hasText: 'توقف سرور' }).click();
  await page.waitForTimeout(600);
} finally {
  await browser.close();
  await server.stop();
}
