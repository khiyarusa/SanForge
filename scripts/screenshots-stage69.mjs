#!/usr/bin/env node
// Stage 69: AI cost meter + cap warning, provider profiles (user API),
// visual QA feedback loop (fresh canvas screenshot -> model), full audit log
// export with key redaction. Test-only mock provider + memory keyring.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawn } from 'node:child_process';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_KEYRING_BACKEND ||= 'memory';
process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage69-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4827';
const mockPort = 4838;
const mockLog = join(tmpdir(), 'sanforge-mock69.log');
const mock = spawn(process.execPath, ['scripts/mock-ai-provider.mjs'], {
  env: { ...process.env, SANFORGE_MOCK_AI_PORT: String(mockPort), SANFORGE_MOCK_AI_LOG: mockLog },
  stdio: 'ignore',
});
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
await sleep(500);

const outDir = 'screenshots/stage-69';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const errors = [];
const report = { errors, checks: {}, metrics: {}, fixture: 'mock provider + memory keyring (test only, no real key)' };
const api = async (path, body) => {
  const res = await fetch(`${server.url}${path}`, {
    method: body === undefined ? 'GET' : 'POST',
    headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  return res.json();
};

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
  await page.keyboard.press('5');
  await page.waitForSelector('.ai-panel', { timeout: 10000 });
  await settle();

  // 1) Provider profiles: save a user profile for the mock endpoint, apply it.
  await page.locator('.ai-panel .settings input').nth(2).fill(`http://127.0.0.1:${mockPort}/v1`);
  await page.locator('.ai-panel .profile-name').fill('پروفایل آزمایشی من');
  await page.locator('.ai-panel .profile-save').click();
  await page.waitForFunction(() => document.querySelectorAll('.profile-select option').length >= 4, null, { timeout: 8000 });
  await page.locator('.ai-panel .profile-select').selectOption({ label: 'پروفایل آزمایشی من' });
  await page.locator('.ai-panel .profile-apply').click();
  await page.waitForTimeout(400);
  const profilesState = await api('/api/ai/state');
  const profileCount = profilesState.settings.profiles?.length ?? 0;
  const selectedProfile = profilesState.settings.active_profile_id;

  // Set a tiny cap to exercise the >=80% warning, then persist settings.
  await page.locator('.ai-panel .settings input').nth(3).fill('0.00005');
  await page.locator('.ai-panel .settings .save').click();
  await page.waitForTimeout(350);

  // Save the test-only key for the selected provider.
  await page.locator('.ai-panel .key-row input').fill('test-key-mock-only');
  await page.locator('.ai-panel .key-row button', { hasText: 'ذخیرهٔ کلید' }).click();
  await page.waitForSelector('.ai-panel .badge.ok', { timeout: 8000 });

  // 2) Cost meter with cap warning: one cheap reply against cap 0.00005 (~84%).
  await page.locator('.ai-panel .composer textarea').fill('فقط جواب بده');
  await page.locator('.ai-panel .composer .send').click();
  await page.waitForFunction(
    () => {
      const els = [...document.querySelectorAll('.ai-panel .msg.assistant p')];
      return els.some((p) => (p.textContent ?? '').includes('آماده‌ام'));
    },
    null,
    { timeout: 15000 },
  );
  // collapse settings to show the live cost meter + chat clearly
  const details = page.locator('.ai-panel details.settings');
  if (await details.evaluate((el) => el.open)) await details.locator('summary').click();
  await settle();
  await page.screenshot({ path: join(outDir, '01-cost-warning-fa.png'), timeout: 60000 });
  const meter = await page.evaluate(async () => {
    const ai = await (await fetch('/api/ai/state')).json();
    const usage = document.querySelector('.ai-panel .usage')?.innerText ?? '';
    const warn = document.querySelector('.ai-panel .cap-warning')?.innerText ?? '';
    return { usage, warn, ai };
  });

  // 3) Raise cap, run the visual-QA feedback loop with a fresh screenshot.
  await details.locator('summary').click();
  await page.locator('.ai-panel .settings input').nth(3).fill('5');
  await page.locator('.ai-panel .settings .save').click();
  await page.waitForTimeout(350);
  await details.locator('summary').click();
  await page.locator('.ai-panel .vision-qa').click();
  await page.waitForFunction(
    () => [...document.querySelectorAll('.ai-panel .msg.assistant p')].some((p) => (p.textContent ?? '').includes('تصویر صحنه رو دیدم')),
    null,
    { timeout: 15000 },
  );
  await settle();
  await page.screenshot({ path: join(outDir, '02-vision-qa-fa.png'), timeout: 60000 });
  const afterQa = await api('/api/ai/state');
  const auditTools = (afterQa.audit ?? []).map((a) => a.tool);
  const mockLogText = readFileSync(mockLog, 'utf8');
  const visionQaRequests = mockLogText.split('\n').filter((l) => l.includes('qa=true') && l.includes('vision=true')).length;

  // 4) Audit export via the real UI download button (JSON) + Markdown endpoint.
  await page.locator('.ai-panel .audit-box summary').click();
  await page.locator('.ai-panel .audit-export-json').scrollIntoViewIfNeeded();
  await settle();
  const [download] = await Promise.all([
    page.waitForEvent('download', { timeout: 10000 }),
    page.locator('.ai-panel .audit-export-json').click(),
  ]);
  const auditPath = join(outDir, 'audit-export.json');
  await download.saveAs(auditPath);
  const exportedRaw = readFileSync(auditPath, 'utf8');
  const exported = JSON.parse(exportedRaw);
  const mdRes = await fetch(`${server.url}/api/ai/audit/export?format=md`);
  const mdText = await mdRes.text();
  writeFileSync(join(outDir, 'audit-export.md'), mdText);

  // 5) Profiles + audit UI in English (FA/EN screenshot pair).
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(400);
  await details.locator('summary').click();
  await page.locator('.ai-panel .profile-box').scrollIntoViewIfNeeded();
  await settle();
  await page.screenshot({ path: join(outDir, '03-profiles-audit-en.png'), timeout: 60000 });
  const enProfileBox = await page.locator('.ai-panel .profile-box').innerText();
  const enAuditActions = await page.locator('.ai-panel .audit-actions').innerText();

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

  report.metrics = {
    meter: { usage: meter.usage, warn: meter.warn, usage_usd: meter.ai.usage_usd, cap: meter.ai.cost_cap_usd, prompt_tokens: meter.ai.prompt_tokens, completion_tokens: meter.ai.completion_tokens, provider_calls: meter.ai.provider_calls, cap_percent: meter.ai.cap_percent },
    profiles: { count: profileCount, selected: selectedProfile, names: profilesState.settings.profiles?.map((p) => p.name_fa) },
    visionQaRequests,
    auditTools,
    auditSchema: exported.schema,
    auditEntries: exported.audit?.length ?? 0,
    mdHasTitle: mdText.includes('# لاگ کامل کارهای ایجنت SanForge'),
  };
  report.checks = {
    providerProfileSavedAndApplied: profileCount >= 4 && Boolean(selectedProfile) && profilesState.settings.base_url.includes(`:${mockPort}/v1`),
    costMeterLiveWarning: meter.usage.includes('هزینهٔ این سشن') && meter.usage.includes('توکن') && meter.ai.prompt_tokens > 0 && meter.ai.provider_calls >= 1 && meter.warn.includes('هشدار') && meter.ai.stopped === false,
    capPercentRecorded: meter.ai.cap_percent >= 80 && meter.ai.cap_percent <= 100,
    visionQaFeedbackLoop: visionQaRequests >= 1 && auditTools.includes('vision.qa') && afterQa.prompt_tokens > meter.ai.prompt_tokens,
    auditExportDownloaded: exported.schema === 'sanforge-ai-audit/v1' && (exported.audit?.length ?? 0) >= 3,
    auditHasFullEvents: auditTools.includes('provider.chat') && auditTools.includes('vision.qa') && auditTools.includes('profile.select') && mdText.includes('vision.qa'),
    auditKeyRedacted: !exportedRaw.includes('test-key-mock-only') && !mdText.includes('test-key-mock-only') && exported.settings?.key === undefined,
    englishLabels: enProfileBox.includes('Provider profiles') && enProfileBox.includes('Apply profile') && enAuditActions.includes('Download full audit'),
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
  mock.kill('SIGTERM');
}
