#!/usr/bin/env node
// Stage 26 screenshot gate: lazy CodeMirror 6 code editor + protected regions.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';
const outDir = 'screenshots/stage-26';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
const report = { checks: {}, errors };
try {
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(900);
  await page.locator('nav.sidebar button[title*="ساخت"]').click();
  await page.waitForTimeout(250);
  await page.locator('.build-tabs button', { hasText: 'کد مستقیم' }).click();
  await page.waitForFunction(() => document.querySelector('.cm-host .cm-editor') !== null, null, { timeout: 15000 });
  await page.waitForTimeout(500);
  await page.locator('.code-editor button.save').click();
  await page.waitForTimeout(900);
  await page.screenshot({ path: join(outDir, '01-code-editor-regions.png'), timeout: 60000 });
  const metrics = await page.evaluate(async () => {
    const state = await (await fetch('/api/state')).json();
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (window.innerWidth * window.innerHeight) : 0,
      cm: Boolean(document.querySelector('.cm-host .cm-editor')),
      cmBadge: document.querySelector('.cm-badge')?.textContent ?? '',
      fragments: state.ir.systems?.code_fragments?.length ?? 0,
      regionCount: document.querySelector('.region-count')?.textContent ?? '',
      creator: document.querySelector('.creator')?.textContent?.includes('ساختهٔ امین') ?? false,
    };
  });
  report.canvasShare = Number(metrics.canvasShare.toFixed(4));
  report.metrics = metrics;
  report.checks = {
    canvasAtLeast90: report.canvasShare >= 0.9,
    codeMirrorLoaded: metrics.cm && metrics.cmBadge.includes('CodeMirror'),
    fragmentSaved: metrics.fragments >= 1,
    protectedRegionShown: metrics.regionCount.includes('1'),
    creatorPresent: metrics.creator,
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
} finally { await browser.close(); await server.stop(); }
