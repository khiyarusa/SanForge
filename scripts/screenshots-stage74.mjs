#!/usr/bin/env node
// Stage 74: share/import project packs — SHA-256 signed-by-hash pack export,
// sandboxed preview, hash mismatch rejection, confirm + import with Undo. FA/EN.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

process.env.SANFORGE_PROJECT_DB ||= join(tmpdir(), `sanforge-stage74-${Date.now()}.sqlite`);
process.env.SANFORGE_PORT ||= '4840';

const outDir = 'screenshots/stage-74';
mkdirSync(outDir, { recursive: true });
const server = await ensureServer();
const getState = async () => (await (await fetch(`${server.url}/api/state`)).json());
const applied = await (
  await fetch(`${server.url}/api/templates/apply`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ id: 'full_rp' }),
  })
).json();
await fetch(`${server.url}/api/transaction`, {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    label_fa: 'آبجکت نمونهٔ پک',
    actor: 'human',
    commands: [
      {
        type: 'place_object',
        id: '74000000-0000-4000-8000-000000000001',
        name: 'ستون پک',
        model: 1225,
        pos: { x: 1500, y: -1700, z: 15 },
        rot: { x: 0, y: 0, z: 0 },
      },
    ],
  }),
});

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
  await page.keyboard.press('4');
  await page.waitForSelector('.export-tools .et-tabs', { timeout: 10000 });
  await page.locator('.export-tools .etab', { hasText: 'پک‌ها' }).click();
  await page.waitForSelector('[data-pack-panel]', { timeout: 10000 });
  await settle();
  await page.locator('[data-pack-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));

  // Build pack from UI with provenance + license.
  await page.locator('.pack-title').fill('پک تستی گاراژ');
  await page.locator('.pack-desc').fill('نمونهٔ قابل اشتراک برای تست ایمنی پک');
  await page.locator('.pack-license').fill('CC-BY-SA-4.0');
  await page.locator('.pack-source').fill('تست واحد SanForge — منبع عمومی');
  await page.locator('.pack-author').fill('تیم تست');
  await page.locator('.pack-export-btn').click();
  await page.waitForSelector('.pack-result', { timeout: 10000 });
  await settle();
  await page.locator('[data-pack-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '01-pack-export-fa.png'), timeout: 60000 });
  const uiHash = await page.locator('.pack-hash').innerText();

  const [download] = await Promise.all([
    page.waitForEvent('download', { timeout: 10000 }),
    page.locator('.pack-download').click(),
  ]);
  const packPath = join(outDir, 'pack.json');
  await download.saveAs(packPath);
  const packRaw = readFileSync(packPath, 'utf8');
  const pack = JSON.parse(packRaw);
  const packNodeCount = Object.keys(pack.payload.ir.nodes ?? {}).length;

  // Mutate current project (add an extra object) so preview shows a real diff,
  // then test a tampered pack (hash mismatch) and the valid pack.
  await fetch(`${server.url}/api/transaction`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({
      label_fa: 'آبجکت اضافه برای تست دیف',
      actor: 'human',
      commands: [
        {
          type: 'place_object',
          id: '74000000-0000-4000-8000-000000000099',
          name: 'آبجکت اضافه',
          model: 1337,
          pos: { x: 1520, y: -1710, z: 15 },
          rot: { x: 0, y: 0, z: 0 },
        },
      ],
    }),
  });
  const tampered = JSON.parse(packRaw);
  tampered.payload.title_fa = 'عنوان دست‌کاری‌شده';
  const tamperedPath = join(tmpdir(), `sanforge-tampered-${Date.now()}.json`);
  writeFileSync(tamperedPath, JSON.stringify(tampered));
  await page.locator('.pack-file').setInputFiles(tamperedPath);
  await page.waitForFunction(
    () => (document.querySelector('.pack-import-text')?.value ?? '').includes('عنوان دست‌کاری‌شده'),
    null,
    { timeout: 8000 },
  );
  await page.locator('.pack-preview-btn').click();
  await page.waitForSelector('.pack-preview.invalid', { timeout: 10000 });
  await settle();
  await page.locator('.pack-preview').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '02-hash-mismatch-fa.png'), timeout: 60000 });
  const tamperedText = await page.locator('.pack-preview').innerText();
  const tamperedApi = await (await fetch(`${server.url}/api/pack/preview`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ pack: tampered }),
  })).json();

  // Valid pack preview: diff shows removed object, hash ok, confirmation needed.
  await page.locator('.pack-file').setInputFiles(packPath);
  await page.waitForFunction(
    () => (document.querySelector('.pack-import-text')?.value ?? '').includes('پک تستی گاراژ'),
    null,
    { timeout: 8000 },
  );
  await page.locator('.pack-preview-btn').click();
  await page.waitForSelector('.pack-preview.valid', { timeout: 10000 });
  await settle();
  await page.locator('.pack-preview').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '03-import-preview-fa.png'), timeout: 60000 });
  const importDisabledBefore = await page.locator('.pack-import-btn').isDisabled();
  const previewText = await page.locator('.pack-preview').innerText();
  const previewApi = await (await fetch(`${server.url}/api/pack/preview`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ pack }),
  })).json();

  // Confirm + import through the Command Bus, then verify Undo restores.
  await page.locator('.pack-confirm-check').check();
  await page.waitForFunction(() => {
    const b = document.querySelector('.pack-import-btn');
    return b && !b.disabled;
  }, null, { timeout: 5000 });
  await page.locator('.pack-import-btn').click();
  await page.waitForFunction(
    () => [...document.querySelectorAll('.pack-ok')].some((el) => (el.textContent ?? '').includes('پک وارد شد')),
    null,
    { timeout: 10000 },
  );
  const afterImport = await getState();
  const importedNodes = Object.keys(afterImport.ir.nodes ?? {}).length;
  const extraRemoved = !afterImport.ir.nodes?.['74000000-0000-4000-8000-000000000099'];
  const undoRes = await (await fetch(`${server.url}/api/undo`, { method: 'POST' })).json();
  const afterUndo = undoRes.state ?? (await getState());
  const extraRestored = Boolean(afterUndo.ir?.nodes?.['74000000-0000-4000-8000-000000000099']);
  const nodesAfterUndo = Object.keys(afterUndo.ir?.nodes ?? {}).length;

  // English labels screenshot.
  await page.locator('button.lang-toggle').click();
  await page.waitForTimeout(450);
  await page.locator('[data-pack-panel]').evaluate((el) => el.scrollIntoView({ block: 'start' }));
  await settle();
  await page.screenshot({ path: join(outDir, '04-pack-panel-en.png'), timeout: 60000 });
  const enPanel = await page.locator('[data-pack-panel]').innerText();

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

  report.metrics = {
    format: pack.format,
    hash: pack.content_hash,
    uiHash: uiHash.trim(),
    license: pack.payload.license,
    source: pack.payload.source,
    payloadKeys: Object.keys(pack.payload),
    codeFragmentsInPack: (pack.payload.ir?.systems?.code_fragments ?? []).length,
    tamperedIssues: tamperedApi.issues?.map((i) => i.code) ?? [],
    preview: {
      valid: previewApi.valid,
      hash_ok: previewApi.hash_ok,
      diff: previewApi.diff,
      counts: previewApi.counts,
      previewLines: previewApi.preview_fa?.length,
    },
    packNodeCount,
    importedNodes,
    nodesAfterUndo,
  };
  report.checks = {
    templateApplied: applied.ok === true,
    packExportSignedByHash:
      pack.format === 'sanforge-pack/v1' &&
      pack.hash_alg === 'sha256' &&
      /^[0-9a-f]{64}$/.test(pack.content_hash) &&
      uiHash.trim() === pack.content_hash &&
      pack.payload.license === 'CC-BY-SA-4.0' &&
      pack.payload.source.includes('تست واحد SanForge'),
    packDownloadedFromUi: packRaw.includes('sanforge-pack/v1') && pack.payload.title_fa === 'پک تستی گاراژ',
    noCodeOrAssetsInPack:
      report.metrics.codeFragmentsInPack === 0 &&
      !packRaw.includes('SF-USER-BEGIN') &&
      !previewApi.issues?.length,
    hashMismatchRejected:
      tamperedApi.valid === false &&
      tamperedApi.hash_ok === false &&
      report.metrics.tamperedIssues.includes('pack_hash_mismatch') &&
      tamperedText.includes('هش ناجور') &&
      tamperedText.includes('دست‌کاری'),
    previewValidWithDiff:
      previewApi.valid === true &&
      previewApi.diff.removed >= 1 &&
      previewApi.requires_confirmation === true &&
      previewApi.security_checks_fa.length >= 4 &&
      previewText.includes('هش درست') &&
      previewText.includes('لایسنس / منبع'),
    confirmationRequiredBeforeImport: importDisabledBefore === true,
    importAppliedThroughBus:
      importedNodes === packNodeCount && extraRemoved &&
      afterImport.history?.length >= 1,
    importUndoRestoresProject:
      extraRestored && nodesAfterUndo === packNodeCount + 1 && Boolean(undoRes.state),
    englishLabels:
      enPanel.includes('Build a shareable pack') &&
      enPanel.includes('Import pack (sandboxed preview first)') &&
      enPanel.includes('Download pack file') &&
      enPanel.includes('SHA-256'),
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
