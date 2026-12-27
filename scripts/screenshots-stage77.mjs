#!/usr/bin/env node
// Stage 77: accessibility + fa/en completeness evidence — skip link, focus
// visibility, aria labels, RTL/LTR mirroring, dark/light contrast, screenshots.
import { mkdirSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage77-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4843';

const outDir = 'screenshots/stage-77';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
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
  const contrastInPage = (selector) =>
    page.evaluate((sel) => {
      const parse = (s) => {
        const m = s.match(/rgba?\(([^)]+)\)/);
        if (!m) return null;
        const p = m[1].split(',').map((x) => parseFloat(x));
        return { r: p[0], g: p[1], b: p[2], a: p.length > 3 ? p[3] : 1 };
      };
      const blend = (top, bottom) => ({
        r: top.r * top.a + bottom.r * (1 - top.a),
        g: top.g * top.a + bottom.g * (1 - top.a),
        b: top.b * top.a + bottom.b * (1 - top.a),
        a: 1,
      });
      const bgOf = (el) => {
        const layers = [];
        let n = el;
        while (n && n !== document.documentElement) {
          const c = parse(getComputedStyle(n).backgroundColor);
          if (c && c.a > 0) layers.push(c);
          n = n.parentElement;
        }
        let base = { r: 7, g: 10, b: 16, a: 1 };
        const htmlBg = parse(getComputedStyle(document.body).backgroundColor);
        if (htmlBg && htmlBg.a > 0) base = htmlBg;
        for (const l of layers.reverse()) base = blend(l, base);
        return base;
      };
      const lum = (c) => {
        const lin = [c.r, c.g, c.b].map((v) => {
          const x = v / 255;
          return x <= 0.03928 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4);
        });
        return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
      };
      const el = document.querySelector(sel);
      if (!el) return null;
      const fg = parse(getComputedStyle(el).color);
      const bg = bgOf(el);
      const l1 = lum(fg);
      const l2 = lum(bg);
      return { ratio: Number(((Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05)).toFixed(2)), fg: getComputedStyle(el).color };
    }, selector);

  await page.goto(`${server.url}/?quality=high`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(400);

  // Keyboard focus + skip link.
  await page.keyboard.press('Tab');
  const skipState = await page.evaluate(() => {
    const a = document.activeElement;
    return {
      cls: a?.className ?? '',
      text: a?.textContent?.trim() ?? '',
      outline: a ? getComputedStyle(a).outlineStyle : '',
      outlineWidth: a ? getComputedStyle(a).outlineWidth : '',
    };
  });
  await settle();
  await page.screenshot({ path: join(outDir, '01-skip-link-focus-dark-fa.png'), timeout: 60000 });
  await page.keyboard.press('Enter');
  const mapFocused = await page.evaluate(() => document.activeElement?.id ?? '');
  await page.keyboard.press('6');
  await page.waitForSelector('.help-panel .guide-card', { timeout: 10000 });
  await settle();
  await page.locator('.help-panel').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '02-help-dark-fa.png'), timeout: 60000 });
  const faText = await page.locator('.help-panel').innerText();
  const darkContrast = {
    strong: await contrastInPage('.help-panel .guide-card strong'),
    body: await contrastInPage('.help-panel .guide-card p'),
  };
  const rtlMetrics = await page.evaluate(() => {
    const shell = document.querySelector('.shell').getBoundingClientRect();
    const sidebar = document.querySelector('.sidebar').getBoundingClientRect();
    return {
      dir: getComputedStyle(document.querySelector('.shell')).direction,
      sidebarX: Math.round(sidebar.x),
      shellW: Math.round(shell.width),
      canvasShare: Number(
        ((document.querySelector('#viewport').getBoundingClientRect().width *
          document.querySelector('#viewport').getBoundingClientRect().height) /
          (innerWidth * innerHeight)).toFixed(4),
      ),
    };
  });

  // English + LTR mirroring.
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('.help-panel').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '03-help-dark-en.png'), timeout: 60000 });
  const enText = await page.locator('.help-panel').innerText();
  const ltrMetrics = await page.evaluate(() => {
    const shell = document.querySelector('.shell').getBoundingClientRect();
    const sidebar = document.querySelector('.sidebar').getBoundingClientRect();
    const canvas = document.querySelector('#viewport').getAttribute('aria-label');
    const labels = [...document.querySelectorAll('.area-label')].map((el) => {
      const r = el.getBoundingClientRect();
      return { w: Math.round(r.width), h: Math.round(r.height), writingMode: getComputedStyle(el).writingMode };
    });
    const ariaCount = document.querySelectorAll('[aria-label]').length;
    return {
      dir: getComputedStyle(document.querySelector('.shell')).direction,
      sidebarX: Math.round(sidebar.x),
      shellW: Math.round(shell.width),
      canvasAria: canvas,
      horizontal: labels.every((l) => l.writingMode === 'tabular-nums' || l.writingMode === 'horizontal-tb'),
      ariaCount,
      creator: document.querySelector('.creator')?.textContent?.trim() ?? '',
    };
  });

  // Light theme (EN then FA) with real contrast measurements.
  await page.locator('button.theme-toggle').click();
  await page.waitForTimeout(450);
  const themeState = await page.evaluate(() => ({
    html: document.documentElement.dataset.theme,
    shell: document.querySelector('.shell')?.getAttribute('data-theme'),
    pressed: document.querySelector('button.theme-toggle')?.getAttribute('aria-pressed'),
  }));
  await page.locator('.help-panel').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '04-help-light-en.png'), timeout: 60000 });
  const lightContrast = {
    strong: await contrastInPage('.help-panel .guide-card strong'),
    body: await contrastInPage('.help-panel .guide-card p'),
    topbar: await contrastInPage('.topbar .project'),
  };
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('.help-panel').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '05-help-light-fa.png'), timeout: 60000 });
  const lightFaText = await page.locator('.help-panel').innerText();

  // Focus visibility on a real keyboard-focused control (Tab to theme button / area).
  await page.evaluate(() => (document.activeElement instanceof HTMLElement ? document.activeElement.blur() : null));
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  await page.keyboard.press('Tab');
  const focusState = await page.evaluate(() => {
    const a = document.activeElement;
    const st = a ? getComputedStyle(a) : null;
    return {
      tag: a?.tagName ?? '',
      cls: a?.className ?? '',
      outlineStyle: st?.outlineStyle ?? '',
      outlineWidth: st?.outlineWidth ?? '',
    };
  });

  const auditPath = join(outDir, 'i18n-audit.json');
  const audit = existsSync(auditPath) ? JSON.parse(readFileSync(auditPath, 'utf8')) : null;
  report.metrics = {
    skipState,
    mapFocused,
    darkContrast,
    lightContrast,
    rtlDir: rtlMetrics.dir,
    ltrDir: ltrMetrics.dir,
    rtlSidebarX: rtlMetrics.sidebarX,
    ltrSidebarX: ltrMetrics.sidebarX,
    canvasShare: rtlMetrics.canvasShare,
    themeState,
    focusState,
    canvasAria: ltrMetrics.canvasAria,
    ariaCount: ltrMetrics.ariaCount,
    i18nAudit: audit
      ? { ok: audit.ok, catalogKeys: audit.catalog_keys, pairs: audit.bilingual_pairs, components: audit.components }
      : null,
  };
  report.checks = {
    skipLinkKeyboard:
      skipState.cls.includes('skip-link') &&
      skipState.outlineWidth === '2px' &&
      skipState.outline === 'solid' &&
      mapFocused === 'viewport',
    faDarkScreenshot: faText.includes('راهنمای کوتاه') && faText.includes('۱. نقشه و چیدمان'),
    enDarkScreenshot: enText.includes('Short, human SanForge guide') && enText.includes('1. Map & placement'),
    lightThemeActive: themeState.html === 'light' && themeState.shell === 'light' && themeState.pressed === 'true',
    lightFaScreenshot: lightFaText.includes('راهنمای کوتاه') && lightFaText.includes('۱. نقشه و چیدمان'),
    contrastAA:
      darkContrast.strong.ratio >= 4.5 &&
      darkContrast.body.ratio >= 4.5 &&
      lightContrast.strong.ratio >= 4.5 &&
      lightContrast.body.ratio >= 4.5,
    rtlLtrMirrored:
      rtlMetrics.dir === 'rtl' &&
      ltrMetrics.dir === 'ltr' &&
      Math.abs(rtlMetrics.sidebarX - ltrMetrics.sidebarX) > 1000,
    focusVisible: focusState.outlineStyle === 'solid' && focusState.outlineWidth === '2px',
    screenReaderLabels:
      ltrMetrics.ariaCount >= 15 &&
      ltrMetrics.canvasAria === '3D San Andreas map',
    i18nAuditClean: Boolean(audit && audit.ok === true && audit.catalog_parity === true && audit.bilingual_pairs >= 400),
    canvasAtLeast90: rtlMetrics.canvasShare >= 0.9,
    horizontalLabels: ltrMetrics.horizontal,
    creatorPresent:
      ltrMetrics.creator.includes('ساختهٔ امین') ||
      ltrMetrics.creator.includes('Made by Amin'),
    noPageErrors: errors.length === 0,
  };
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report.checks));
  if (Object.values(report.checks).some((v) => !v)) process.exitCode = 1;
} finally {
  await browser.close();
  await server.stop();
}
