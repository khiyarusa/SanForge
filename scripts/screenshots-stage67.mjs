#!/usr/bin/env node
// Stage 67: Rust core profiling end-to-end — landuse mask served from Rust,
// Help panel core profile (FA + EN), map parity screenshot (real public OSAM
// data only; no GTA folder / no Rockstar assets).
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage67-${Date.now()}.sqlite`);

const outDir = 'screenshots/stage-67';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const errors = [];
const report = { errors, checks: {}, metrics: {}, profile: null, bench: {} };
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  page.on('pageerror', (e) => errors.push(e.message));
  const t0 = Date.now();
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  const readyMs = Date.now() - t0;
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(400);

  const settle = async () => {
    await page.evaluate(() => {
      for (const a of document.getAnimations()) {
        try {
          const end = a.effect?.getComputedTiming?.().endTime;
          if (typeof end === 'number' && Number.isFinite(end)) a.finish();
        } catch {
          // ignore
        }
      }
    });
    await page.waitForTimeout(80);
  };
  await settle();
  await page.screenshot({ path: join(outDir, '01-map-rust-landuse-fa.png'), timeout: 60000 });

  const mask = await page.evaluate(async () => {
    const buf = await (await fetch('/api/map/landuse-mask.bin')).arrayBuffer();
    const bytes = new Uint8Array(buf);
    let tinted = 0;
    for (const b of bytes) if (b > 0) tinted += 1;
    const resource = performance
      .getEntriesByType('resource')
      .map((r) => r.name)
      .find((n) => n.includes('/api/map/landuse-mask.bin'));
    return { length: bytes.byteLength, tinted, resourceLoaded: Boolean(resource) };
  });

  // Before/after benchmark: old TS Canvas2D rasterizer (from git history,
  // inlined only in this test) vs Rust `landuse_mask` timing in the profile.
  const oldTsMs = await page.evaluate(async () => {
    const placements = await (await fetch('/api/map/placements')).json();
    const ORDER = ['sand', 'forest', 'grass', 'residential', 'industrial', 'farm'];
    const COLORS = { sand: [216, 197, 141], forest: [53, 95, 62], grass: [88, 122, 74], residential: [143, 145, 136], industrial: [126, 131, 137], farm: [147, 152, 95] };
    const rgb = ORDER.map((k) => COLORS[k]);
    const size = 256;
    const run = () => {
      const cells = new Uint8Array(size * size);
      const canvas = document.createElement('canvas');
      canvas.width = size;
      canvas.height = size;
      const ctx = canvas.getContext('2d');
      if (!ctx) return cells;
      ctx.fillStyle = '#000000';
      ctx.fillRect(0, 0, size, size);
      for (const area of placements.landuse) {
        if (!COLORS[area.kind] || area.pts.length < 3) continue;
        ctx.fillStyle = `rgb(${COLORS[area.kind].join(',')})`;
        ctx.beginPath();
        area.pts.forEach((p, i) => {
          const px = ((p[0] + 3000) / 6000) * size;
          const py = ((3000 - p[1]) / 6000) * size;
          if (i === 0) ctx.moveTo(px, py);
          else ctx.lineTo(px, py);
        });
        ctx.closePath();
        ctx.fill();
      }
      const data = ctx.getImageData(0, 0, size, size).data;
      for (let i = 0; i < size * size; i += 1) {
        const r = data[i * 4];
        const g = data[i * 4 + 1];
        const b = data[i * 4 + 2];
        if (r + g + b < 30) continue;
        let best = 0;
        let bestD = Infinity;
        for (let k = 0; k < rgb.length; k += 1) {
          const [cr, cg, cb] = rgb[k];
          const d = (r - cr) ** 2 + (g - cg) ** 2 + (b - cb) ** 2;
          if (d < bestD) {
            bestD = d;
            best = k;
          }
        }
        if (bestD < 6000) cells[i] = best + 1;
      }
      return cells;
    };
    let best = Infinity;
    let last = null;
    for (let i = 0; i < 4; i += 1) {
      const t = performance.now();
      last = run();
      const dt = performance.now() - t;
      if (dt < best) best = dt;
    }
    let tinted = 0;
    for (const b of last) if (b > 0) tinted += 1;
    return { ms: best, tinted };
  });

  // Help panel: run Rust core profile via the real endpoint.
  await page.keyboard.press('6');
  await page.waitForSelector('.perf-run', { timeout: 10000 });
  const profileResponse = page.waitForResponse((r) => r.url().includes('/api/perf/profile'), { timeout: 30000 });
  await page.locator('.perf-run').click();
  const profileJson = await (await profileResponse).json();
  await page.waitForSelector('.perf-row', { timeout: 10000 });
  await page.locator('[data-perf-card]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '02-core-profile-fa.png'), timeout: 60000 });
  const rows = await page.locator('.perf-row').allInnerTexts();
  const allRowsOk = (await page.locator('.perf-row.fail').count()) === 0;
  const verdict = await page.locator('.perf-verdict').innerText();
  const memText = await page.locator('.perf-mem').innerText();

  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(400);
  await page.locator('[data-perf-card]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '03-core-profile-en.png'), timeout: 60000 });
  const enCard = await page.locator('[data-perf-card]').innerText();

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

  const landuseRustMs = profileJson.entries?.find((e) => e.id === 'landuse_mask')?.ms ?? -1;
  report.profile = profileJson;
  report.metrics = { readyMs, mask, rows: rows.length, verdict, memText, oldTsMs };
  report.bench = {
    landuseMask: { before_ts_canvas_ms: Number(oldTsMs.ms.toFixed(2)), after_rust_ms: Number(landuseRustMs.toFixed(2)) },
    bundle: { before_total_kib: 1627.5, before_js_kib: 1363.8, before_entry_kib: 270.2 },
  };
  report.checks = {
    landuseMaskFromRust: mask.length === 65536 && mask.tinted > 1000 && mask.resourceLoaded,
    coreProfileEndpointOk: profileJson.ok === true && Array.isArray(profileJson.entries) && profileJson.entries.length >= 9,
    profileShowsAllRows: rows.length >= 9 && allRowsOk,
    profileVerdictOk: verdict.includes('همه داخل بودجه') || verdict.includes('All within budget'),
    memoryBudgetShown: memText.includes('budget') && memText.includes('docs/09-performance-weak-pc.md'),
    enProfileCard: enCard.includes('Rust core profile') && enCard.includes('Command apply'),
    landuseBeforeAfterMeasured: oldTsMs.ms > 0 && landuseRustMs > 0,
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    horizontalLabels: metrics.horizontal,
    creatorPresent: metrics.creator.includes('ساختهٔ امین') || metrics.creator.includes('Made by Amin'),
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'profile-report.json'), JSON.stringify(profileJson, null, 2) + '\n');
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  console.log(JSON.stringify(report.bench));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
