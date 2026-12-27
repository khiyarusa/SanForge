#!/usr/bin/env node
// Stage 76: security + fuzz corpus hardening evidence — real app Help card
// showing the Rust fuzz corpus report and real project export security scan.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage76-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4842';

const outDir = 'screenshots/stage-76';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const applied = await (await fetch(`${server.url}/api/templates/apply`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ id: 'full_rp' }),
})).json();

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
  await page.keyboard.press('6');
  await page.waitForSelector('[data-security-card]', { timeout: 10000 });
  await page.waitForSelector('[data-security-card] .sec-row[data-parser="dff"]', { timeout: 15000 });
  await settle();
  await page.locator('[data-security-card]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '01-security-fuzz-fa.png'), timeout: 60000 });
  const faText = await page.locator('[data-security-card]').innerText();

  const status = await (await fetch(`${server.url}/api/security/status`)).json();
  writeFileSync(join(outDir, 'security-status.json'), JSON.stringify(status, null, 2) + '\n');

  // Toggle to English and capture the same card.
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('[data-security-card]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '02-security-fuzz-en.png'), timeout: 60000 });
  const enText = await page.locator('[data-security-card]').innerText();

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

  const parserIds = (status.fuzz?.parsers ?? []).map((p) => p.id);
  report.metrics = {
    fuzzOk: status.fuzz?.ok,
    totalCases: status.fuzz?.total_cases,
    totalPanics: status.fuzz?.total_panics,
    fixture: status.fuzz?.fixture,
    corpusLicense: status.fuzz?.corpus_license,
    parserIds,
    exportOk: status.export?.ok,
    exportFiles: status.export?.files_scanned,
    exportTargets: status.export?.targets,
    exportIssues: status.export?.issues,
    secretRules: status.export?.rules_fa?.length,
  };
  report.checks = {
    fuzzCorpusClean:
      status.fuzz?.ok === true &&
      status.fuzz?.total_cases >= 60 &&
      status.fuzz?.total_panics === 0 &&
      status.fuzz?.fixture === true &&
      ['dff', 'txd', 'col', 'img', 'ipl_text', 'ipl_binary', 'json', 'command'].every((id) => parserIds.includes(id)),
    exportScanClean:
      status.export?.ok === true &&
      (status.export?.files_scanned ?? 0) > 20 &&
      status.export?.targets?.includes('openmp') &&
      status.export?.targets?.includes('classic') &&
      (status.export?.issues ?? []).length === 0,
    secretRulesWidened:
      (status.export?.rules_fa ?? []).some((r) => r.includes('npm_')) &&
      (status.export?.rules_fa ?? []).some((r) => r.includes('github_pat_')) &&
      (status.export?.rules_fa ?? []).length >= 9,
    faCardShowsRealData:
      faText.includes('امنیت و فازینگ') &&
      faText.includes('پنیک') &&
      faText.includes(String(status.fuzz?.total_cases)) &&
      faText.includes('فایل خروجی اسکن‌شده'),
    englishLabels:
      enText.includes('Security and fuzzing (Rust core)') &&
      enText.includes('synthetic cases') &&
      enText.includes('panics') &&
      enText.includes('export files scanned') &&
      enText.includes('Clean'),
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
