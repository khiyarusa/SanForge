#!/usr/bin/env node
// Map-fix2 chunk 3b: exercises the read-only GTA-folder connect flow with a
// SYNTHETIC fixture folder (no Rockstar data) and records honest screenshots.
import { mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/map-fix2';
mkdirSync(outDir, { recursive: true });
const tmpBase = process.env.TMPDIR || join(homedir(), 'workspace', 'sanforge-tmp');
const fixtureRoot = join(tmpBase, 'sanforge-gta-fixture');
rmSync(fixtureRoot, { recursive: true, force: true });
mkdirSync(join(fixtureRoot, 'data/maps'), { recursive: true });
mkdirSync(join(fixtureRoot, 'models'), { recursive: true });

function chunk(kind, payload) {
  const out = Buffer.alloc(12 + payload.length);
  out.writeUInt32LE(kind, 0);
  out.writeUInt32LE(12 + payload.length, 4);
  out.writeUInt32LE(0x36003, 8);
  payload.copy(out, 12);
  return out;
}

function triangleDff() {
  const gs = Buffer.alloc(16 + 9 * 4 + 9 * 4 + 6 * 4 + 8);
  let o = 0;
  for (const v of [0x40 | 0x80, 1, 3, 1]) {
    gs.writeUInt32LE(v, o);
    o += 4;
  }
  for (const v of [0, 0, 0, 200, 0, 0, 0, 200, 0, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1]) {
    gs.writeFloatLE(v, o);
    o += 4;
  }
  for (const v of [0, 1, 2, 0]) {
    gs.writeUInt16LE(v, o);
    o += 2;
  }
  const geometry = chunk(0x0f, chunk(0x01, gs));
  const gl = Buffer.alloc(4 + geometry.length);
  gl.writeUInt32LE(1, 0);
  geometry.copy(gl, 4);
  const frameChunk = chunk(0x03, Buffer.from('fixture_triangle\0'));
  const frames = Buffer.alloc(4 + 52 + frameChunk.length);
  frames.writeUInt32LE(1, 0);
  let f = 4;
  for (const v of [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]) {
    frames.writeFloatLE(v, f);
    f += 4;
  }
  frames.writeUInt32LE(0xffffffff, f);
  f += 4;
  frameChunk.copy(frames, f);
  return chunk(0x10, Buffer.concat([chunk(0x0e, frames), chunk(0x1a, gl)]));
}

const dff = triangleDff();
const img = Buffer.alloc(4096);
img.write('VER2', 0, 'ascii');
img.writeUInt32LE(1, 4);
img.writeUInt32LE(1, 8); // offset sector 1
img.writeUInt16LE(1, 12); // size sector 1
img.writeUInt16LE(0, 14);
img.write('fixture_triangle.dff', 16, 'ascii');
dff.copy(img, 2048);
writeFileSync(join(fixtureRoot, 'models/gta3.img'), img);
writeFileSync(join(fixtureRoot, 'data/gta.dat'), 'IDE data/maps/fixture.ide\nIPL data/maps/fixture.ipl\n');
writeFileSync(
  join(fixtureRoot, 'data/maps/fixture.ide'),
  'objs\n100, fixture_triangle, fixture_txd, 100, 0\nend\n',
);
writeFileSync(
  join(fixtureRoot, 'data/maps/fixture.ipl'),
  'inst\n100, fixture_triangle, 0, 0, 0, 120, 0, 0, 0, 1, -1\nend\n',
);

const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});
const report = { fixture: true, note: 'Synthetic fixture folder, not a GTA installation', checks: {} };

async function shot(name) {
  await page.screenshot({ path: join(outDir, name), timeout: 60000 });
  console.log('shot', name);
}

try {
  await page.goto(`${server.url}/?quality=high&fixture=1`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(1200);
  await shot('01-connect-ui-fixture-mode.png');

  await page.locator('.gta-input').fill(fixtureRoot);
  await page.locator('.gta-btn').click();
  await page.waitForSelector('.gta-ok', { timeout: 20000 });
  await page.waitForTimeout(1000);
  const stats = await page.evaluate(() => window.__SANFORGE_SCENE?.realMapStats());
  const okText = (await page.locator('.gta-ok').textContent())?.trim() ?? '';
  report.stats = stats;
  report.connectedText = okText;
  await shot('02-fixture-real-geometry.png');

  await page.evaluate(() => window.__SANFORGE_SCENE?.flyToGround(60, 60, 700));
  await page.waitForTimeout(1400);
  await shot('03-fixture-geometry-close.png');

  const metrics = await page.evaluate(() => {
    const cr = document.querySelector('#viewport').getBoundingClientRect();
    return {
      canvasShare: Number(((cr.width * cr.height) / (window.innerWidth * window.innerHeight)).toFixed(4)),
      banner: document.querySelector('.fixture-banner')?.textContent?.trim() ?? '',
      panelVisible: Boolean(document.querySelector('.gta-panel')),
      fixtureMode: new URLSearchParams(window.location.search).get('fixture') === '1',
    };
  });
  report.metrics = metrics;
  report.checks = {
    fixtureBannerVisible: metrics.banner.includes('دادهٔ ساختگی'),
    connectPanelVisible: metrics.panelVisible,
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    syntheticTriangleRendered: stats?.instances === 1 && stats?.models === 1 && stats?.triangles === 1,
    connectedUiShowsCounts: okText.includes('۱') || okText.includes('1'),
    noPageErrors: errors.length === 0,
  };
  report.pageErrors = errors;
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report, null, 2));
  if (Object.values(report.checks).some((v) => !v)) {
    console.error('FAIL: map-fix2 screenshot checks failed');
    process.exitCode = 1;
  }
} finally {
  await browser.close();
  await server.stop();
}
