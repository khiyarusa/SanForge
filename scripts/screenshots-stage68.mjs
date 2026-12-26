#!/usr/bin/env node
// Stage 68: AI multi-step plan checklist, per-transaction diff preview,
// delete confirmation inside plan, batch undo/redo of whole plan,
// stop + resume. Test-only mock provider + memory keyring, clearly labelled.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { spawn } from 'node:child_process';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_KEYRING_BACKEND ||= 'memory';
process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage68-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4819';
const mockPort = 4832;
const mockLog = join(tmpdir(), 'sanforge-mock68.log');
const mock = spawn(process.execPath, ['scripts/mock-ai-provider.mjs'], {
  env: { ...process.env, SANFORGE_MOCK_AI_PORT: String(mockPort), SANFORGE_MOCK_AI_LOG: mockLog },
  stdio: 'ignore',
});

const outDir = 'screenshots/stage-68';
mkdirSync(outDir, { recursive: true });
await new Promise((r) => setTimeout(r, 500));
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const errors = [];
const report = { errors, checks: {}, steps: {}, fixture: 'mock provider + memory keyring (test only, no real key)', metrics: {} };
const oldId = '30000000-0000-4000-8000-000000000099';

async function getState() {
  return (await (await fetch(`${server.url}/api/state`)).json());
}
async function getAi() {
  return (await (await fetch(`${server.url}/api/ai/state`)).json());
}
async function waitApi(predicate, timeoutMs = 15000) {
  const end = Date.now() + timeoutMs;
  let last = null;
  while (Date.now() < end) {
    const state = await getState();
    const ai = await getAi();
    last = { state, ai };
    if (predicate(state, ai)) return last;
    await new Promise((r) => setTimeout(r, 200));
  }
  throw new Error(`waitApi timeout; last=${JSON.stringify({ stopped: last?.ai?.stopped, resumable: last?.ai?.resumable, nodes: Object.keys(last?.state?.ir?.nodes ?? {}).length })}`);
}

try {
  // Pre-seed the old column the plan's destructive step will delete.
  await fetch(`${server.url}/api/transaction`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      label_fa: 'گذاشتن ستون قدیمی برای آزمایش',
      actor: 'human',
      commands: [
        {
          type: 'place_object',
          id: oldId,
          name: 'ستون قدیمی',
          model: 1337,
          pos: { x: 1490, y: -1680, z: 15 },
          rot: { x: 0, y: 0, z: 0 },
        },
      ],
    }),
  });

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
  await page.waitForTimeout(500);
  await page.keyboard.press('5');
  await page.waitForSelector('.ai-panel', { timeout: 10000 });
  await settle();

  // Configure test-only mock provider + ephemeral memory keyring.
  await page.locator('.ai-panel .settings input').nth(2).fill(`http://127.0.0.1:${mockPort}/v1`);
  await page.locator('.ai-panel .settings .save').click();
  await page.waitForTimeout(300);
  await page.locator('.ai-panel .key-row input').fill('test-key-mock-only');
  await page.locator('.ai-panel .key-row button', { hasText: 'ذخیرهٔ کلید' }).click();
  await page.waitForFunction(() => document.querySelector('.ai-panel .badge.ok') !== null, null, { timeout: 8000 });

  // Send plan request that pauses mid-way so we can test instant stop.
  await page.locator('.ai-panel .composer textarea').fill('یه برنامه برای گاراژ بساز و وسط کار توقف کن');
  await page.locator('.ai-panel .composer .send').click();
  await page.waitForSelector('.plan-box', { timeout: 15000 });
  await page.waitForFunction(() => document.querySelectorAll('.plan-step').length >= 3, null, { timeout: 8000 });
  await settle();
  await page.screenshot({ path: join(outDir, '01-plan-checklist-fa.png'), timeout: 60000 });
  const planStepsDuring = await page.locator('.plan-step').allInnerTexts();

  // Instant stop mid-plan (mock is delaying the next step).
  await page.waitForSelector('.ai-panel .stop', { timeout: 5000 });
  await page.locator('.ai-panel .stop').click();
  await page.waitForSelector('.ai-panel .resume', { timeout: 8000 });
  await waitApi((_state, ai) => ai.stopped === true && ai.resumable === true, 25000);
  await settle();
  await page.screenshot({ path: join(outDir, '02-stopped-resume-fa.png'), timeout: 60000 });
  const aiStopped = await getAi();
  const nodesAtStop = Object.keys((await getState()).ir.nodes).length;

  // Resume from where it stopped -> completes steps and queues delete approval.
  await page.locator('.ai-panel .resume').click();
  await page.waitForSelector('.plan-box[data-plan-status="waiting_approval"]', { timeout: 20000 });
  await page.waitForSelector('.proposal', { timeout: 10000 });
  await settle();
  await page.screenshot({ path: join(outDir, '03-plan-diff-proposal-fa.png'), timeout: 60000 });
  const afterResume = await getState();
  const afterResumeAi = await getAi();
  const afterResumeNodes = Object.keys(afterResume.ir.nodes).length;
  const proposalDiff = await page.locator('.proposal-diff').first().innerText();
  const diffBoxes = await page.locator('.diff-box').count();
  const diffText = await page.evaluate(() =>
    [...document.querySelectorAll('.diff-box')].map((el) => el.textContent ?? '').join('\n'),
  );
  const stepStatuses = afterResumeAi.plan?.steps?.map((s) => s.status) ?? [];

  // Approve the destructive step -> plan completed, old column removed.
  await page.locator('.proposal .approve').first().click();
  await page.waitForSelector('.plan-box[data-plan-status="completed"]', { timeout: 10000 });
  await settle();
  await page.screenshot({ path: join(outDir, '04-plan-approved-fa.png'), timeout: 60000 });
  const afterApprove = await getState();
  const afterApproveNodes = Object.keys(afterApprove.ir.nodes).length;
  const oldRemoved = !afterApprove.ir.nodes[oldId];

  // Batch undo whole plan -> all 3 transactions undone back to the exact
  // pre-plan IR (old column restored, added column + vehicle removed).
  await page.waitForFunction(() => {
    const b = document.querySelector('.plan-undo');
    return b && !b.disabled;
  }, null, { timeout: 5000 });
  await page.locator('.plan-undo').click();
  await waitApi((s) => {
    const ids = Object.keys(s.ir.nodes);
    return ids.length === 1 && Boolean(s.ir.nodes[oldId]);
  }, 12000);
  await settle();
  await page.screenshot({ path: join(outDir, '05-plan-batch-undo-fa.png'), timeout: 60000 });
  const afterUndo = await getState();
  const afterUndoAi = await getAi();
  const nodesAfterUndo = Object.keys(afterUndo.ir.nodes).length;
  const oldRestored = Boolean(afterUndo.ir.nodes[oldId]);
  const redoEnabled = !(await page.locator('.plan-redo').isDisabled());

  // Batch redo whole plan -> state restored again, then EN screenshot.
  await page.locator('.plan-redo').click();
  await waitApi((s) => Object.keys(s.ir.nodes).length === 2 && !s.ir.nodes[oldId], 12000);
  const afterRedo = await getState();
  const nodesAfterRedo = Object.keys(afterRedo.ir.nodes).length;
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(500);
  await settle();
  await page.screenshot({ path: join(outDir, '06-plan-redo-en.png'), timeout: 60000 });
  const enPlanText = await page.locator('.plan-box').innerText();

  const auditTools = (afterResumeAi.audit ?? []).map((a) => a.tool);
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
  const allAudit = (await getAi()).audit ?? [];
  const allAuditTools = allAudit.map((a) => a.tool);
  const usage = (await getAi()).usage_usd;
  const cap = (await getAi()).cost_cap_usd;

  report.steps = {
    aiStopped: { stopped: aiStopped.stopped, resumable: aiStopped.resumable, plan: aiStopped.plan?.status },
    planStepsDuring,
    nodesAtStop,
    afterResumeNodes,
    afterApproveNodes,
    nodesAfterUndo,
    nodesAfterRedo,
    stepStatuses,
    auditTools,
    usage,
    cap,
  };
  report.metrics = metrics;
  report.checks = {
    planChecklistShownBeforeActing: planStepsDuring.length === 3 && planStepsDuring.some((t) => t.includes('ستون نگهبان')),
    stopMidPlanAndResumable: aiStopped.stopped === true && aiStopped.resumable === true && nodesAtStop === 1,
    resumeAfterStopContinued: afterResumeNodes === 3 && stepStatuses.slice(0, 2).every((s) => s === 'done'),
    deleteStepNeedsApproval: stepStatuses[2] === 'waiting_approval' && oldId in afterResume.ir.nodes && afterResumeAi.pending.length === 1,
    perTransactionDiffPreview:
      diffBoxes >= 2 &&
      diffText.includes('+ افزوده شد') &&
      diffText.includes('− حذف شد') &&
      (proposalDiff.includes('−') || proposalDiff.includes('-') || proposalDiff.includes('حذف شد')),
    approveCompletesPlan: afterApproveNodes === 2 && oldRemoved && (await getAi()).plan?.status === 'completed',
    batchUndoWholePlan: afterUndoAi.plan?.undone === true && nodesAfterUndo === 1 && oldRestored && allAuditTools.includes('plan.undo'),
    batchRedoWholePlan: nodesAfterRedo === 2 && allAuditTools.includes('plan.redo') && redoEnabled,
    stopResumeAudited: allAuditTools.includes('stop') && allAuditTools.includes('resume') && allAuditTools.includes('plan.create'),
    costCapAndUsageTracked: usage > 0 && usage <= cap,
    englishPlanLabels: enPlanText.includes('Work plan') && enPlanText.includes('Undo whole plan'),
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
