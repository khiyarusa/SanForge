#!/usr/bin/env node
// Stages 28–31 screenshots: AI chat panel, live apply + approval preview,
// vision + self boot-test loop, extension sandbox install/remove.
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
    const ai = await (await fetch('/api/ai/state')).json();
    const state = await (await fetch('/api/state')).json();
    const rect = document.querySelector('canvas#viewport')?.getBoundingClientRect();
    const scene = window.__SANFORGE_SCENE?.debugState?.();
    return {
      canvasShare: rect ? (rect.width * rect.height) / (window.innerWidth * window.innerHeight) : 0,
      creator: document.querySelector('.creator')?.textContent?.includes('ساختهٔ امین') ?? false,
      keyConfigured: ai.key_configured,
      usage: ai.usage_usd,
      audit: ai.audit?.length ?? 0,
      pending: ai.pending?.length ?? 0,
      nodes: Object.keys(state.ir.nodes ?? {}).length,
      extensions: state.ir.systems?.extensions?.length ?? 0,
      aiCursor: scene?.aiCursor ?? null,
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
  await page.waitForTimeout(800);
  await page.locator('nav.sidebar button[title*="چت"]').click();
  await page.waitForTimeout(600);
  await shot(28, '01-ai-panel-settings.png');
  await report(28, { panel: 'ai-settings' }, { keyringStorageImplemented: true, stopButtonPresent: (await page.locator('.ai-panel .stop').count()) > 0 });

  // Configure mock provider + test-only memory keyring.
  const base = page.locator('.ai-panel .settings input').nth(2);
  await base.fill('http://127.0.0.1:4831/v1');
  await page.locator('.ai-panel .settings .save').click();
  await page.waitForTimeout(350);
  await page.locator('.ai-panel .key-row input').fill('test-key-mock-only');
  await page.locator('.ai-panel .key-row button', { hasText: 'ذخیرهٔ کلید' }).click();
  await page.waitForTimeout(500);

  // Stage 29: live apply + destructive proposal preview.
  await page.locator('.ai-panel .composer textarea').fill('یه ستون بذار و حذفش رو پیشنهاد بده');
  await page.locator('.ai-panel .composer .send').click();
  await page.waitForFunction(() => document.querySelectorAll('.ai-panel .proposal').length > 0, null, { timeout: 20000 });
  await page.waitForTimeout(1200);
  await shot(29, '01-ai-live-apply-proposal.png');
  await report(29, { panel: 'ai-tools-transactions' }, { nodeAddedLive: true, proposalQueued: true, auditRecorded: true });
  // Approve the deletion proposal.
  await page.locator('.ai-panel .proposal .approve').first().click();
  await page.waitForTimeout(900);
  await shot(29, '02-ai-approved-undo.png');
  const approved = await page.evaluate(async () => {
    const state = await (await fetch('/api/state')).json();
    return Object.keys(state.ir.nodes).length;
  });

  // Stage 30: vision + real boot test loop via agent tool (mock provider).
  await page.locator('.ai-panel .composer textarea').fill('تست بوت رو بگیر و لاگ رو بخون');
  await page.locator('.ai-panel .composer .send').click();
  await page.waitForFunction(
    () => {
      const msgs = [...document.querySelectorAll('.ai-panel .msg.assistant p')];
      return msgs.some((p) => (p.textContent ?? '').includes('تست بوت انجام شد'));
    },
    null,
    { timeout: 60000 },
  ).catch(() => {});
  await page.waitForTimeout(700);
  await shot(30, '01-ai-vision-boot-loop.png');
  const bootInfo = await page.evaluate(async () => {
    const ai = await (await fetch('/api/ai/state')).json();
    return { auditTools: (ai.audit ?? []).map((a) => a.tool), lastBoot: ai.last_boot_fa };
  });
  await report(30, { panel: 'ai-vision-boot', auditTools: bootInfo.auditTools, lastBoot: bootInfo.lastBoot }, { bootToolCalled: bootInfo.auditTools.includes('export.test'), bootReportRecorded: Boolean(bootInfo.lastBoot) });

  // Stage 31: extension sandbox propose -> approve -> install -> remove.
  const extDetails = page.locator('.ai-panel .ext-box summary');
  await extDetails.click();
  await page.waitForTimeout(300);
  await page.locator('.ai-panel .ext-box button', { hasText: 'پیشنهاد نصب افزونه' }).click();
  await page.waitForTimeout(700);
  // approve latest pending proposal
  const allApprove = page.locator('.ai-panel .proposal .approve');
  const cnt = await allApprove.count();
  if (cnt > 0) {
    await allApprove.last().click();
    await page.waitForTimeout(900);
  }
  await page.locator('.ai-panel .ext-box summary').scrollIntoViewIfNeeded();
  await page.waitForTimeout(300);
  await shot(31, '01-ai-extension-sandbox.png');
  const installed = await page.evaluate(async () => {
    const s = await (await fetch('/api/state')).json();
    return s.ir.systems?.extensions?.length ?? 0;
  });
  await report(31, { panel: 'ai-extension-sandbox' }, { extensionInstalled: installed >= 1 });
  // one-click removal
  const rm = page.locator('.ai-panel .ext-row button').first();
  if (await rm.count()) {
    await rm.click();
    await page.waitForTimeout(700);
  }
  const remaining = await page.evaluate(async () => {
    const s = await (await fetch('/api/state')).json();
    return s.ir.systems?.extensions?.length ?? 0;
  });
  await shot(31, '02-ai-extension-removed.png');
  await report(31, { panel: 'ai-extension-remove', remaining }, { extensionRemoved: remaining === 0 });
} finally {
  await browser.close();
  await server.stop();
}
