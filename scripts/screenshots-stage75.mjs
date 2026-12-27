#!/usr/bin/env node
// Stage 75: sandboxed plugin manager — declared permissions, approval before
// install, enable/disable through Command Bus, apply blueprint + Undo, denied
// sensitive capabilities (GTA folder / keyring / network / shell). FA/EN.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage75-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4841';

const outDir = 'screenshots/stage-75';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const getState = async () => await (await fetch(`${server.url}/api/state`)).json();
const manifest = (extra = {}) => ({
  id: crypto.randomUUID(),
  extension_id: 'starter_jobs',
  name_fa: 'پک شغل‌های شروع',
  kind: 'template',
  capabilities: ['command.propose'],
  approved: false,
  enabled: false,
  source_json:
    '{"commands":[{"type":"job_set","job":{"id":"00000000-0000-4000-8000-000000000075","name_fa":"رانندهٔ افزونه","enabled":true,"ranks":[{"level":1,"title_fa":"کارآموز","paycheck":500,"skin":0}],"work_points":[{"label_fa":"نقطه","pos":{"x":1500.0,"y":-1700.0,"z":15.0},"radius":3.0,"vehicle_model":null}],"uniform_skin":null,"duty_vehicle":null,"description_fa":""}}]}',
  ...extra,
});

// API-level sandbox checks (never mutate state).
const catalog = await (await fetch(`${server.url}/api/extensions/catalog`)).json();
const deniedPreview = await (await fetch(`${server.url}/api/extensions/preview`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ extension: manifest({ extension_id: 'evil_gta', capabilities: ['gta.read'] }) }),
})).json();
const networkPreview = await (await fetch(`${server.url}/api/extensions/preview`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ extension: manifest({ extension_id: 'evil_net', capabilities: ['network.request'] }) }),
})).json();
const noConfirm = await fetch(`${server.url}/api/extensions/install`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ extension: manifest() }),
});
const noConfirmBody = await noConfirm.json();
const stateBefore = await getState();

const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const errors = [];
const report = { errors, checks: {}, metrics: {} };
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
  await page.waitForSelector('.export-tools .et-tabs', { timeout: 10000 });
  await page.locator('.export-tools .etab', { hasText: 'افزونه‌ها' }).click();
  await page.waitForSelector('[data-plugin-panel]', { timeout: 10000 });
  await settle();

  // Preview shows declared permissions + requires explicit approval.
  await page.locator('.plugin-name').fill('پک شغل‌های شروع');
  await page.locator('.plugin-id').fill('starter_jobs');
  await page.locator('.plugin-preview-btn').click();
  await page.waitForSelector('.plugin-preview.ok', { timeout: 10000 });
  await settle();
  await page.locator('.plugin-preview').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '01-plugin-preview-fa.png'), timeout: 60000 });
  const previewText = await page.locator('.plugin-preview').innerText();
  const previewApi = await (await fetch(`${server.url}/api/extensions/preview`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ extension: manifest() }),
  })).json();
  const installDisabledBefore = await page.locator('.plugin-install-btn').isDisabled();
  const stateAfterPreview = await getState();

  // Explicit approval checkbox enables install; install goes through the bus disabled.
  await page.locator('.plugin-confirm-check').check();
  await page.waitForFunction(() => {
    const b = document.querySelector('.plugin-install-btn');
    return b && !b.disabled;
  }, null, { timeout: 5000 });
  await page.locator('.plugin-install-btn').click();
  await page.waitForSelector('.installed-row[data-plugin-id="starter_jobs"]', { timeout: 10000 });
  await settle();
  await page.locator('.plugin-panel').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '02-plugin-installed-fa.png'), timeout: 60000 });
  const stateInstalled = await getState();
  const installed = stateInstalled.ir?.systems?.extensions?.[0];
  const applyDisabledBeforeEnable = await page.locator('.plugin-apply-btn').count();

  // Enable, then apply blueprint through the Command Bus (job appears).
  await page.locator('.plugin-enable-btn').click();
  await page.waitForSelector('.plugin-apply-btn', { timeout: 10000 });
  await page.waitForTimeout(250);
  const stateEnabled = await getState();
  await page.locator('.plugin-apply-btn').click();
  await page.waitForFunction(
    () => [...document.querySelectorAll('.plugin-ok')].some((el) => (el.textContent ?? '').includes('Command Bus')),
    null,
    { timeout: 10000 },
  );
  const stateApplied = await getState();
  const jobAdded = (stateApplied.ir?.systems?.jobs ?? []).some((j) => j.name_fa === 'رانندهٔ افزونه');
  await page.locator('.installed-row').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '03-plugin-applied-fa.png'), timeout: 60000 });

  // Undo removes the applied job; disable turns plugin off through the bus.
  const undoRes = await (await fetch(`${server.url}/api/undo`, { method: 'POST' })).json();
  await page.waitForTimeout(200);
  const jobsAfterUndo = (undoRes.state?.ir?.systems?.jobs ?? []).length;
  await page.locator('.plugin-disable-btn').click();
  await page.waitForSelector('.plugin-enable-btn', { timeout: 10000 });
  await page.waitForTimeout(250);
  const stateDisabled = await getState();

  // English labels screenshot.
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('[data-plugin-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '04-plugin-manager-en.png'), timeout: 60000 });
  const enPanel = await page.locator('[data-plugin-panel]').innerText();

  const metrics = await page.evaluate(() => {
    const cr = document.querySelector('#viewport').getBoundingClientRect();
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      return { w: Math.round(r.width), h: Math.round(r.height), writingMode: getComputedStyle(el).writingMode };
    });
    return {
      canvasShare: Number(((cr.width * cr.height) / (innerWidth * innerHeight)).toFixed(4)),
      horizontal: labels.every((l) => l.writingMode === 'tabular-nums' || l.writingMode === 'horizontal-tb'),
      creator: document.querySelector('.creator')?.textContent?.trim() ?? '',
    };
  });

  const blockedIds = (catalog.permissions ?? []).filter((p) => !p.allowed).map((p) => p.id);
  report.metrics = {
    catalogPermissions: (catalog.permissions ?? []).length,
    blockedPermissions: blockedIds,
    previewIssues: previewApi.issues ?? [],
    deniedIssues: deniedPreview.issues?.map((i) => i.code) ?? [],
    networkIssues: networkPreview.issues?.map((i) => i.code) ?? [],
    noConfirmStatus: noConfirm.status,
    noConfirmCode: noConfirmBody.issues?.[0]?.code ?? null,
    pluginsBefore: stateBefore.ir?.systems?.extensions?.length ?? 0,
    installed: installed
      ? {
          approved: installed.approved,
          enabled: installed.enabled,
          capabilities: installed.capabilities,
        }
      : null,
    enabledState: stateEnabled.ir?.systems?.extensions?.[0]?.enabled ?? null,
    jobAdded,
    jobsAfterUndo,
    disabledState: stateDisabled.ir?.systems?.extensions?.[0]?.enabled ?? null,
  };
  report.checks = {
    permissionsCatalogDeclared:
      blockedIds.includes('gta.read') &&
      blockedIds.includes('keyring.read') &&
      blockedIds.includes('network.request') &&
      blockedIds.includes('shell.exec') &&
      (catalog.permissions ?? []).some((p) => p.id === 'command.propose' && p.allowed && p.approval_required),
    sensitivePermissionsDenied:
      deniedPreview.ok === false &&
      report.metrics.deniedIssues.includes('extension_capability_denied') &&
      networkPreview.ok === false &&
      report.metrics.networkIssues.includes('extension_capability_denied'),
    installRequiresConfirmation:
      noConfirm.status === 422 &&
      noConfirmBody.issues?.[0]?.code === 'extension_confirm_required' &&
      installDisabledBefore === true &&
      (stateAfterPreview.ir?.systems?.extensions?.length ?? 0) === 0,
    previewShowsDeclaredPermissions:
      previewApi.ok === true &&
      previewApi.permissions?.length === 1 &&
      previewApi.permissions[0].id === 'command.propose' &&
      previewApi.permissions[0].approval_required === true &&
      previewText.includes('مجاز با تأیید') &&
      previewText.includes('نیاز به تأیید کاربر'),
    installThroughBusDisabled:
      Boolean(installed) &&
      installed.approved === true &&
      installed.enabled === false &&
      (stateInstalled.history?.length ?? 0) >= 1,
    enableDisableThroughBus:
      stateEnabled.ir?.systems?.extensions?.[0]?.enabled === true &&
      stateDisabled.ir?.systems?.extensions?.[0]?.enabled === false &&
      applyDisabledBeforeEnable === 0,
    applyBlueprintThroughBusAndUndo:
      jobAdded === true && jobsAfterUndo === 0 && Boolean(undoRes.state),
    englishLabels:
      enPanel.includes('Plugin manager (sandboxed)') &&
      enPanel.includes('Always blocked for plugins') &&
      enPanel.includes('Installed plugins') &&
      enPanel.includes('Enable'),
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
