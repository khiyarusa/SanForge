#!/usr/bin/env node
// Stage 66: UI liveliness pass 2 — empty states, loading skeletons, pane
// transitions, hover micro-interactions, reduced-motion respect (FA + EN).
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

// Fresh project DB by default so the empty-state screenshot is deterministic.
process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage66-${Date.now()}.sqlite`);

const outDir = 'screenshots/stage-66';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const errors = [];
const report = { errors, checks: {}, before: {}, metrics: {} };
try {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  page.on('pageerror', (e) => errors.push(e.message));
  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(700);

  const settle = async (p) => {
    await p.evaluate(() => {
      for (const a of document.getAnimations()) {
        try {
          const end = a.effect?.getComputedTiming?.().endTime;
          if (typeof end === 'number' && Number.isFinite(end)) a.finish();
        } catch {
          // infinite / already-finished animations are left alone
        }
      }
    });
    await p.waitForTimeout(80);
  };

  // 1) Systems drawer: page transition + empty state with life.
  await page.keyboard.press('2');
  await page.waitForSelector('.sys-panel', { timeout: 10000 });
  await page.waitForTimeout(300);
  const paneAnim = await page.evaluate(() => {
    const el = document.querySelector('.drawer-pane');
    const cs = el ? getComputedStyle(el) : null;
    return { name: cs?.animationName ?? '', duration: cs?.animationDuration ?? '', width: el ? Math.round(el.closest('.drawer').getBoundingClientRect().width) : 0 };
  });
  const emptyText = await page.locator('.empty-state').first().innerText();
  const emptyVisualCount = await page.locator('.empty-state .empty-visual').count();
  await settle(page);
  await page.screenshot({ path: join(outDir, '01-empty-state-jobs-fa.png'), timeout: 60000 });

  // 2) Apply a pack, then check card hover/press micro-interaction and stagger.
  await page.locator('button.pack').first().click();
  await page.waitForSelector('.sys-panel .card', { timeout: 10000 });
  await settle(page);
  const firstCard = page.locator('.sys-panel .card').first();
  const transformBefore = await firstCard.evaluate((el) => getComputedStyle(el).transform);
  await firstCard.hover();
  const hover = await firstCard.evaluate((el) => {
    for (const a of el.getAnimations()) {
      try {
        if (Number.isFinite(a.effect?.getComputedTiming?.().endTime)) a.finish();
      } catch {
        // ignore
      }
    }
    return { hovered: el.matches(':hover'), transform: getComputedStyle(el).transform };
  });
  const transformAfter = hover.transform;
  await settle(page);
  const cardStagger = await page.locator('.sys-panel .card.rise-item').nth(1).evaluate((el) => {
    const cs = getComputedStyle(el);
    return { name: cs.animationName, delay: cs.animationDelay };
  });
  await page.screenshot({ path: join(outDir, '02-live-panel-jobs-fa.png'), timeout: 60000 });

  // 3) Loading skeleton: hold validation API in-flight and capture the shimmer.
  let releaseValidation = () => {};
  const validationGate = new Promise((resolve) => {
    releaseValidation = resolve;
  });
  await page.route('**/api/validation/suite', async (route) => {
    await validationGate;
    await route.continue().catch(() => {});
  });
  await page.keyboard.press('4');
  await page.waitForSelector('.export-tools .skeleton-block .skeleton', { timeout: 10000 });
  const skeleton = await page.evaluate(() => {
    const block = document.querySelector('.skeleton-block');
    const shard = document.querySelector('.skeleton');
    const after = shard ? getComputedStyle(shard, '::after') : null;
    return {
      blocks: document.querySelectorAll('.skeleton-block').length,
      bars: document.querySelectorAll('.skeleton-block .skeleton').length,
      busy: block?.getAttribute('aria-busy') ?? '',
      role: block?.getAttribute('role') ?? '',
      shimmer: after?.animationName ?? '',
    };
  });
  await settle(page);
  await page.waitForTimeout(120);
  await page.screenshot({ path: join(outDir, '03-loading-skeleton-fa.png'), timeout: 60000 });
  const suiteLoaded = page.waitForResponse((r) => r.url().includes('/api/validation/suite'), { timeout: 15000 });
  releaseValidation();
  await suiteLoaded;
  await page.unroute('**/api/validation/suite');
  await page.waitForSelector('.export-tools .clean, .export-tools .issue-list, .export-tools .stat-row', { timeout: 15000 });
  await settle(page);
  const cleanShown = await page.locator('.export-tools .clean').count();
  await page.screenshot({ path: join(outDir, '04-clean-validation-fa.png'), timeout: 60000 });

  // 4) Tab transition + templates gallery (FA), then EN screenshot.
  await page.keyboard.press('2');
  await page.waitForSelector('.sys-tabs', { timeout: 10000 });
  const tabs = page.locator('.sys-tabs .stab');
  await tabs.last().click();
  await page.waitForSelector('.template-card', { timeout: 10000 });
  await settle(page);
  const tabStagger = await page.locator('.template-card.rise-item').nth(1).evaluate((el) => {
    const cs = getComputedStyle(el);
    return { name: cs.animationName, delay: cs.animationDelay };
  });
  await page.screenshot({ path: join(outDir, '05-templates-fa.png'), timeout: 60000 });
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(500);
  await settle(page);
  await page.screenshot({ path: join(outDir, '06-templates-en.png'), timeout: 60000 });
  const enToggleText = await page.locator('.drawer-head h2').innerText();

  // Metrics on normal-motion page.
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
      drawerWidth: Math.round(document.querySelector('.drawer')?.getBoundingClientRect().width ?? 0),
    };
  });
  await page.close();

  // 5) Reduced motion: animations off / near-zero, empty visual static.
  const rmPage = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
  rmPage.on('pageerror', (e) => errors.push(e.message));
  await rmPage.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await rmPage.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await rmPage.evaluate(() => document.fonts.ready);
  await rmPage.waitForTimeout(500);
  await rmPage.keyboard.press('5');
  await rmPage.waitForSelector('.ai-panel .empty-state .orbit', { timeout: 10000 });
  await rmPage.waitForTimeout(500);
  const rmSettle = async (p) => {
    await p.evaluate(() => {
      for (const a of document.getAnimations()) {
        try {
          const end = a.effect?.getComputedTiming?.().endTime;
          if (typeof end === 'number' && Number.isFinite(end)) a.finish();
        } catch {
          // ignore
        }
      }
    });
  };
  await rmSettle(rmPage);
  const reduced = await rmPage.evaluate(() => {
    const pane = document.querySelector('.drawer-pane');
    const orbit = document.querySelector('.empty-state .orbit');
    const core = document.querySelector('.empty-state .core');
    return {
      paneDuration: pane ? getComputedStyle(pane).animationDuration : '',
      orbitName: orbit ? getComputedStyle(orbit).animationName : '',
      coreName: core ? getComputedStyle(core).animationName : '',
      btnTransition: getComputedStyle(document.querySelector('.area')).transitionDuration,
    };
  });
  await rmPage.screenshot({ path: join(outDir, '07-reduced-motion-fa.png'), timeout: 60000 });
  await rmPage.close();

  const beforeFiles = ['00-before-empty-jobs-fa.png', '00-before-jobs-cards-fa.png', '00-before-export-panel-fa.png'];
  const beforeOk = beforeFiles.every((f) => existsSync(join(outDir, f)));

  // duration strings look like "0.001ms" or "1e-06s"; normalise to seconds.
  const durationSeconds = (v) => {
    if (v.endsWith('ms')) return parseFloat(v) / 1000;
    if (v.endsWith('s')) return parseFloat(v);
    return Number.NaN;
  };

  report.before = { files: beforeFiles, present: beforeOk };
  report.metrics = {
    canvasShare: metrics.canvasShare,
    drawerWidth: metrics.drawerWidth,
    paneAnimation: paneAnim,
    transformBefore,
    transformAfter,
    cardStagger,
    tabStagger,
    skeleton,
    cleanShown,
    enHeading: enToggleText,
    reduced,
  };
  const isIdentity = (t) => t === 'none' || t === 'matrix(1, 0, 0, 1, 0, 0)';
  const hoverY = transformAfter.match(/matrix\(([^)]+)\)/)?.[1]?.split(',').map(Number)[5] ?? 0;
  report.checks = {
    drawerPaneTransition: (paneAnim.name ?? '').includes('paneIn') && durationSeconds(paneAnim.duration) > 0.05,
    emptyStateLively: emptyVisualCount > 0 && emptyText.includes('هنوز شغلی نساختی'),
    hoverMicroInteraction: isIdentity(transformBefore) && hover.hovered && hoverY < -1 && !isIdentity(transformAfter),
    cardStaggerBounded: cardStagger.name === 'riseIn' && cardStagger.delay === '0.03s',
    skeletonVisibleDuringLoad: skeleton.blocks > 0 && skeleton.bars >= 3 && skeleton.busy === 'true' && skeleton.role === 'status',
    skeletonShimmerCheap: skeleton.shimmer.includes('skeletonSweep'),
    validationCleanAnimated: cleanShown > 0,
    tabStaggerBounded: tabStagger.name === 'riseIn' && tabStagger.delay === '0.03s',
    englishToggleTranslated: enToggleText.includes('Game Systems'),
    reducedMotionRespected:
      durationSeconds(reduced.paneDuration) <= 0.01 &&
      reduced.orbitName === 'none' &&
      reduced.coreName === 'none' &&
      durationSeconds(reduced.btnTransition) <= 0.01,
    spaciousDrawer: paneAnim.width >= 350 && paneAnim.width <= 380,
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    horizontalLabels: metrics.horizontal,
    creatorPresent: metrics.creator.includes('ساختهٔ امین') || metrics.creator.includes('Made by Amin'),
    beforeAfterEvidence: beforeOk,
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
