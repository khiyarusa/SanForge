#!/usr/bin/env node
// Stage 64: DFF/TXD fidelity proof on a labelled synthetic fixture:
// multi-material DFF, prelit vertex colors, alpha cutout/blend textures,
// mip levels, COL bounds preview and night-lighting approximation.
import { mkdirSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';
import { writeSyntheticGtaFidelity } from './fixture-gta.mjs';

const outDir = 'screenshots/stage-64';
mkdirSync(outDir, { recursive: true });
const tmpBase = process.env.TMPDIR || join(homedir(), 'workspace', 'sanforge-tmp');
const fixtureRoot = join(tmpBase, 'sanforge-gta-fixture-stage64');
const fixtureInfo = writeSyntheticGtaFidelity(fixtureRoot);
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
const report = {
  fixture: true,
  note: 'Synthetic multi-material fixture with original procedural meshes/textures/COL — NOT a GTA installation and no Rockstar data',
  fixtureInfo,
  checks: {},
};
try {
  // Direct API checks: alpha modes, mip level request and COL bounds endpoint.
  const texUrl = `${server.url}/api/gta/texture?path=${encodeURIComponent(fixtureRoot)}&txd=fixture_multi_txd`;
  const signRes = await fetch(`${texUrl}&texture=fixture_sign`);
  const glassRes = await fetch(`${texUrl}&texture=fixture_glass`);
  const wallRes = await fetch(`${texUrl}&texture=fixture_wall`);
  const mipRes = await fetch(`${texUrl}&texture=fixture_wall&level=1`);
  const colRes = await (await fetch(`${server.url}/api/gta/col?path=${encodeURIComponent(fixtureRoot)}&name=fixture_multi`)).json();
  report.api = {
    signAlpha: signRes.headers.get('X-Texture-Alpha-Mode'),
    glassAlpha: glassRes.headers.get('X-Texture-Alpha-Mode'),
    wallAlpha: wallRes.headers.get('X-Texture-Alpha-Mode'),
    wallLevels: wallRes.headers.get('X-Texture-Levels'),
    mipWidth: mipRes.headers.get('X-Texture-Width'),
    mipHeight: mipRes.headers.get('X-Texture-Height'),
    colOk: colRes.ok === true,
    colMin: colRes.bounds?.min,
    colMax: colRes.bounds?.max,
  };

  await page.goto(`${server.url}/?quality=high&fixture=1`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(800);
  await page.locator('.gta-input').fill(fixtureRoot);
  await page.locator('.gta-btn').click();
  await page.waitForSelector('.gta-ok', { timeout: 20000 });
  await page.waitForFunction(() => {
    const s = window.__SANFORGE_SCENE?.realMapStats?.();
    return Boolean(s && s.models === 1 && s.materials === 4 && s.pendingTextures === 0 && s.texturedMaterials === 4 && s.maxMipLevels >= 2);
  }, null, { timeout: 30000 });
  await page.evaluate(() => {
    window.__SANFORGE_SCENE?.setCameraPose([240, 260, 460], [0, 280, 0]);
  });
  await page.waitForTimeout(900);
  const stats = await page.evaluate(() => window.__SANFORGE_SCENE?.realMapStats?.());
  await page.screenshot({ path: join(outDir, '01-fidelity-multi-material-fa.png'), timeout: 60000 });

  // Toggle COL collision preview.
  await page.getByRole('button', { name: 'پیش‌نمایش برخورد (COL)' }).click();
  await page.waitForFunction(() => (window.__SANFORGE_SCENE?.realMapStats?.()?.colPreviewBoxes ?? 0) > 0, null, { timeout: 15000 });
  await page.waitForTimeout(500);
  const colStats = await page.evaluate(() => window.__SANFORGE_SCENE?.realMapStats?.());
  await page.screenshot({ path: join(outDir, '02-col-preview-fa.png'), timeout: 60000 });

  // Night lighting approximation + English screenshot.
  await page.getByRole('button', { name: 'نور شب (تقریبی)' }).click();
  await page.waitForTimeout(500);
  const nightStats = await page.evaluate(() => window.__SANFORGE_SCENE?.realMapStats?.());
  await page.screenshot({ path: join(outDir, '03-night-lighting-fa.png'), timeout: 60000 });
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(400);
  await page.screenshot({ path: join(outDir, '04-night-lighting-en.png'), timeout: 60000 });

  const metrics = await page.evaluate(() => {
    const cr = document.querySelector('#viewport').getBoundingClientRect();
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      return { w: Math.round(r.width), h: Math.round(r.height), writingMode: getComputedStyle(el).writingMode };
    });
    return {
      canvasShare: Number(((cr.width * cr.height) / (innerWidth * innerHeight)).toFixed(4)),
      banner: document.querySelector('.fixture-banner')?.textContent?.trim() ?? '',
      horizontal: labels.every((l) => l.writingMode === 'horizontal-tb'),
      creator: document.querySelector('.creator')?.textContent?.trim() ?? '',
      fidelityText: document.querySelector('.fidelity-line')?.textContent?.trim() ?? '',
    };
  });
  report.stats = stats;
  report.colStats = colStats;
  report.nightStats = nightStats;
  report.metrics = metrics;
  report.checks = {
    fixtureBannerVisible: metrics.banner.includes('دادهٔ ساختگی'),
    multiMaterial4: stats?.materials === 4,
    textures4: stats?.texturedMaterials === 4 && stats?.missingTextures === 0,
    cutoutBlendModes: stats?.cutoutMaterials === 1 && stats?.blendMaterials === 1,
    prelitVertexColors: stats?.vertexColoredModels === 1,
    mipLevelsExposed: stats?.maxMipLevels >= 2 && wallRes.headers.get('X-Texture-Levels') === '2' && mipRes.headers.get('X-Texture-Width') === '32',
    apiAlphaClassifies: report.api.signAlpha === 'cutout' && report.api.glassAlpha === 'blend' && report.api.wallAlpha === 'opaque',
    apiColEndpoint: report.api.colOk && report.api.colMin?.[0] === -40,
    colPreviewBoxes: (colStats?.colPreviewBoxes ?? 0) === 4,
    nightLightingToggled: nightStats?.nightLighting === true,
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    horizontalLabels: metrics.horizontal,
    creatorPresent: metrics.creator.includes('Made by Amin') || metrics.creator.includes('ساختهٔ امین'),
    noPageErrors: errors.length === 0,
  };
  report.pageErrors = errors;
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
