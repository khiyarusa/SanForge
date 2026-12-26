#!/usr/bin/env node
// Stage 72: Pawn codegen quality + determinism panel (FA + EN), target switch
// open.mp/classic, checks from real Rust quality report.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage72-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4830';

const outDir = 'screenshots/stage-72';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const getQuality = async (target) => (await (await fetch(`${server.url}/api/codegen/quality?target=${target}`)).json());

const applied = await (
  await fetch(`${server.url}/api/templates/apply`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ id: 'full_rp' }),
  })
).json();
await fetch(`${server.url}/api/transaction`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    label_fa: 'نمونهٔ کیفیت کدجن',
    actor: 'human',
    commands: [
      {
        type: 'place_object',
        id: '72000000-0000-4000-8000-000000000001',
        name: 'ستون کیفیت',
        model: 1225,
        pos: { x: 1500, y: -1700, z: 15 },
        rot: { x: 0, y: 0, z: 0 },
      },
    ],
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
  await page.keyboard.press('4');
  await page.waitForSelector('[data-quality-panel]', { timeout: 10000 });
  await page.waitForSelector('.quality-panel .q-stats', { timeout: 15000 });
  await page.locator('[data-quality-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '01-codegen-quality-fa.png'), timeout: 60000 });

  const qOmp = await getQuality('openmp');
  const qClassic = await getQuality('classic');
  const uiChecksOmp = await page.locator('.quality-panel .q-check').count();
  const uiChecksOk = (await page.locator('.quality-panel .q-check.ok').count()) === uiChecksOmp;
  const hashOmp = await page.locator('.quality-panel .q-hash').innerText();

  // Switch to SA-MP classic target and capture.
  await page.locator('.quality-panel .qt').nth(1).click();
  await page.waitForFunction(
    () => [...document.querySelectorAll('.quality-panel .q-pill')].some((el) => (el.textContent ?? '').includes('classic')),
    null,
    { timeout: 15000 },
  );
  await settle();
  await page.screenshot({ path: join(outDir, '02-codegen-quality-classic-fa.png'), timeout: 60000 });
  const classicWarnText = await page.locator('.quality-panel .q-warnings').innerText().catch(() => '');

  // English labels.
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('[data-quality-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '03-codegen-quality-en.png'), timeout: 60000 });
  const enPanel = await page.locator('[data-quality-panel]').innerText();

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

  const allChecks = (q) => Object.values(q.checks ?? {}).every((v) => v === true);
  report.metrics = {
    openmp: { ok: qOmp.ok, hash: qOmp.deterministic_hash, lines: qOmp.pawn_lines, comments: qOmp.comment_percent, sections: qOmp.sections, warnings: qOmp.warnings.length },
    classic: { ok: qClassic.ok, hash: qClassic.deterministic_hash, lines: qClassic.pawn_lines, comments: qClassic.comment_percent, warnings: qClassic.warnings.length },
    uiChecksOmp,
    hashShown: hashOmp.trim(),
  };
  report.checks = {
    templateApplied: applied.ok === true,
    qualityOpenmpAllChecks: qOmp.ok === true && allChecks(qOmp) && qOmp.deterministic_hash.startsWith('fnv1a64:'),
    qualityClassicAllChecks: qClassic.ok === true && allChecks(qClassic) &&
      qClassic.warnings.length >= 1 && classicWarnText.includes('کلاسیک'),
    deterministicHashDiffersByTargetOrStable: qOmp.deterministic_hash !== qClassic.deterministic_hash,
    qualityUiChecksAllPass: uiChecksOmp >= 9 && uiChecksOk && hashOmp.includes('fnv1a64:'),
    readableOutputMetrics: qOmp.pawn_lines > 100 && qOmp.comment_percent >= 3 && qOmp.sections.length >= 3,
    englishLabels: enPanel.includes('Pawn codegen quality & determinism') && enPanel.includes('All checks pass'),
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    horizontalLabels: metrics.horizontal,
    creatorPresent: metrics.creator.includes('ساختهٔ امین') || metrics.creator.includes('Made by Amin'),
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'quality-openmp.json'), JSON.stringify(qOmp, null, 2) + '\n');
  writeFileSync(join(outDir, 'quality-classic.json'), JSON.stringify(qClassic, null, 2) + '\n');
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
