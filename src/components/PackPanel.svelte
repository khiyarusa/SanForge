<script lang="ts">
  import { onMount } from 'svelte';
  import { project } from '$lib/project.svelte';

  type PackFile = { format: string; hash_alg: string; content_hash: string; exported_by: string; payload: Record<string, unknown> };
  type Issue = { code: string; message_fa: string; node?: string };
  type Counts = { nodes: number; objects: number; vehicles: number; spawns: number; jobs: number; factions: number; shops: number; businesses: number; houses: number; items: number; missions: number; dialogs: number; textdraws: number; rules: number; layers: number };
  type Preview = {
    valid: boolean; schema: string; hash_ok: boolean; expected_hash: string; actual_hash: string;
    kind: string; title_fa: string; description_fa: string; license: string; source: string; author_fa: string;
    ir_version_from: number; ir_version_to: number; migrated: boolean; migration_notes_fa: string[];
    counts: Counts; current_counts: Counts; diff: { added: number; removed: number; changed: number; systems_changed: boolean; meta_changed: boolean };
    validation_issues: Issue[]; issues: Issue[]; security_checks_fa: string[]; preview_fa: string[]; requires_confirmation: boolean;
  };

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  let kind = $state<'project' | 'template'>('template');
  let title = $state('پک پروژهٔ من');
  let description = $state('');
  let license = $state('CC-BY-SA-4.0');
  let source = $state('');
  let author = $state('');
  let exported = $state<PackFile | null>(null);
  let exportError = $state('');
  let exportToast = $state('');
  let busy = $state(false);

  let importText = $state('');
  let preview = $state<Preview | null>(null);
  let previewError = $state('');
  let confirmed = $state(false);
  let importToast = $state('');
  let importBusy = $state(false);

  async function doExport() {
    busy = true;
    exportError = '';
    exportToast = '';
    exported = null;
    try {
      const res = await fetch('/api/pack/export', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ kind, title_fa: title, description_fa: description, license, source, author_fa: author }),
      });
      const data = await res.json();
      if (!res.ok) {
        exportError = data.issues?.[0]?.message_fa ?? data.error ?? 'ساختن پک انجام نشد.';
        return;
      }
      exported = data as PackFile;
      exportToast = tr('پک ساخته شد؛ هش SHA-256 ثبت شد و آمادهٔ دانلود/اشتراکه.', 'Pack built — SHA-256 recorded and ready to download/share.');
    } catch {
      exportError = tr('ارتباط با هستهٔ برنامه برقرار نشد.', 'Core connection failed.');
    } finally {
      busy = false;
    }
  }

  function downloadPack() {
    if (!exported) return;
    const blob = new Blob([JSON.stringify(exported, null, 2) + '\n'], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `sanforge-pack-${kind}.sfpack.json`;
    a.click();
    URL.revokeObjectURL(url);
  }

  async function copyPack() {
    if (!exported) return;
    try {
      await navigator.clipboard.writeText(JSON.stringify(exported));
      exportToast = tr('JSON پک کپی شد.', 'Pack JSON copied.');
    } catch {
      exportToast = tr('کپی نشد؛ از دکمهٔ دانلود استفاده کن.', 'Copy failed; use Download instead.');
    }
  }

  function loadFile(ev: Event) {
    const file = (ev.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      importText = String(reader.result ?? '');
      preview = null;
      previewError = '';
      confirmed = false;
    };
    reader.readAsText(file);
  }

  async function doPreview() {
    preview = null;
    previewError = '';
    confirmed = false;
    importToast = '';
    let pack: unknown;
    try {
      pack = JSON.parse(importText);
    } catch {
      previewError = tr('متن پک JSON معتبر نیست؛ فایل پک رو کامل کپی کن.', 'Pack text is not valid JSON; paste the whole pack file.');
      return;
    }
    importBusy = true;
    try {
      const res = await fetch('/api/pack/preview', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ pack }),
      });
      const data = await res.json();
      if (!data.schema && !data.issues) {
        previewError = data.error ?? tr('پیش‌نمایش پک انجام نشد.', 'Pack preview failed.');
        return;
      }
      if (!data.schema) {
        previewError = data.issues?.[0]?.message_fa ?? tr('فایل پک معتبر نیست.', 'Invalid pack file.');
        return;
      }
      preview = data as Preview;
    } catch {
      previewError = tr('ارتباط با هستهٔ برنامه برقرار نشد.', 'Core connection failed.');
    } finally {
      importBusy = false;
    }
  }

  async function doImport() {
    if (!preview?.valid || !confirmed) return;
    importBusy = true;
    importToast = '';
    previewError = '';
    try {
      const res = await fetch('/api/pack/import', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ pack: JSON.parse(importText), confirm: true }),
      });
      const data = await res.json();
      if (!data.ok) {
        previewError = data.issues?.[0]?.message_fa ?? data.error ?? 'وارد کردن پک انجام نشد.';
        return;
      }
      if (data.state) project.applyResult({ ok: true, state: data.state });
      importToast = tr('پک وارد شد و پروژهٔ قبلی با Ctrl+Z برمی‌گرده.', 'Pack imported — the previous project comes back with Ctrl+Z.');
      preview = null;
      confirmed = false;
      importText = '';
    } catch {
      previewError = tr('ارتباط با هستهٔ برنامه برقرار نشد.', 'Core connection failed.');
    } finally {
      importBusy = false;
    }
  }

  onMount(() => {
    const name = project.state?.ir.project.name;
    if (name && name !== 'پروژهٔ بدون نام') title = `پک ${name}`;
  });
</script>

<section class="pack-panel" dir={lang === 'en' ? 'ltr' : 'rtl'} data-pack-panel>
  <div class="pack-card">
    <strong>{tr('ساختن پک قابل اشتراک', 'Build a shareable pack')}</strong>
    <p class="pack-note">{tr('پک یک فایل JSON با هش SHA-256، لایسنس و منبع است؛ قطعه‌کد و افزونهٔ شخصی توش قرار نمی‌گیره.', 'A pack is a JSON file with SHA-256 hash, license and source; personal code fragments and extensions are stripped.')}</p>
    <div class="pack-form">
      <label class="pfld"><span>{tr('نوع', 'Kind')}</span>
        <select class="pack-kind" bind:value={kind}>
          <option value="template">{tr('قالب', 'Template')}</option>
          <option value="project">{tr('پروژه', 'Project')}</option>
        </select>
      </label>
      <label class="pfld"><span>{tr('عنوان', 'Title')}</span><input class="pack-title" bind:value={title} /></label>
      <label class="pfld wide"><span>{tr('توضیح کوتاه', 'Short description')}</span><input class="pack-desc" bind:value={description} /></label>
      <label class="pfld"><span>{tr('لایسنس (الزامی)', 'License (required)')}</span><input class="pack-license" dir="ltr" bind:value={license} placeholder="CC-BY-SA-4.0" /></label>
      <label class="pfld"><span>{tr('منبع/نویسنده (الزامی)', 'Source/author (required)')}</span><input class="pack-source" bind:value={source} placeholder={tr('مثلاً گیت‌هاب خودم', 'e.g. my GitHub')} /></label>
      <label class="pfld"><span>{tr('سازنده (اختیاری)', 'Author (optional)')}</span><input class="pack-author" bind:value={author} /></label>
    </div>
    <button class="save pack-export-btn" disabled={busy} onclick={doExport}>
      {busy ? tr('داره پک رو می‌سازه…', 'Building pack…') : tr('ساختن پک', 'Build pack')}
    </button>
    {#if exportError}<p class="pack-error" role="alert">{exportError}</p>{/if}
    {#if exportToast}<p class="pack-ok" role="status">{exportToast}</p>{/if}
    {#if exported}
      <div class="pack-result">
        <div class="pack-row"><span>format</span><b dir="ltr">{exported.format}</b></div>
        <div class="pack-row"><span>SHA-256</span><b dir="ltr" class="pack-hash">{exported.content_hash}</b></div>
        <div class="pack-row"><span>{tr('لایسنس', 'License')}</span><b dir="ltr">{String(exported.payload.license ?? '')}</b></div>
        <div class="pack-row"><span>{tr('منبع', 'Source')}</span><b>{String(exported.payload.source ?? '')}</b></div>
        <div class="pack-actions">
          <button class="mini pack-download" onclick={downloadPack}>{tr('دانلود فایل پک', 'Download pack file')}</button>
          <button class="mini pack-copy" onclick={copyPack}>{tr('کپی JSON', 'Copy JSON')}</button>
        </div>
      </div>
    {/if}
  </div>

  <div class="pack-card">
    <strong>{tr('وارد کردن پک (اول پیش‌نمایش ایمن)', 'Import pack (sandboxed preview first)')}</strong>
    <p class="pack-note">{tr('محتوای پک فقط دادهٔ IR است؛ هیچ کد یا اسکریپتی اجرا نمی‌شه. هش ناجور یا فایل/قطعه‌کد رد می‌شه و ورود فقط با تأیید تو انجام می‌شه.', 'Pack content is pure IR data; no code or script runs. Bad hashes or embedded code/assets are rejected; import only after your confirmation.')}</p>
    <input class="pack-file" type="file" accept=".json,application/json" onchange={loadFile} aria-label={tr('انتخاب فایل پک', 'Choose pack file')} />
    <textarea class="pack-import-text" rows="4" dir="ltr" bind:value={importText} placeholder={'{"format":"sanforge-pack/v1", ...}'} aria-label={tr('متن پک', 'Pack JSON')}></textarea>
    <button class="mini pack-preview-btn" disabled={importBusy || !importText.trim()} onclick={doPreview}>
      {importBusy ? tr('داره بررسی می‌کنه…', 'Checking…') : tr('پیش‌نمایش ایمن', 'Sandboxed preview')}
    </button>
    {#if previewError}<p class="pack-error pack-preview-error" role="alert">{previewError}</p>{/if}
    {#if preview}
      <div class={preview.valid ? 'pack-preview valid' : 'pack-preview invalid'}>
        <div class="pack-pill-row">
          <span class={preview.valid ? 'ppill ok' : 'ppill bad'}>{preview.valid ? tr('پک معتبر', 'Valid pack') : tr('پک رد شد', 'Rejected')}</span>
          <span class={preview.hash_ok ? 'ppill ok' : 'ppill bad'}>{preview.hash_ok ? tr('هش درست', 'Hash OK') : tr('هش ناجور', 'Hash mismatch')}</span>
          <span class="ppill" dir="ltr">IR {preview.ir_version_from}→{preview.ir_version_to}</span>
          {#if preview.migrated}<span class="ppill warn">{tr('مهاجرت شد', 'Migrated')}</span>{/if}
        </div>
        <div class="pack-row"><span>{tr('عنوان', 'Title')}</span><b>{preview.title_fa}</b></div>
        <div class="pack-row"><span>{tr('لایسنس / منبع', 'License / source')}</span><b dir="ltr">{preview.license} • {preview.source}</b></div>
        <div class="pack-row"><span>{tr('محتوا', 'Content')}</span><b dir="ltr">{preview.counts.nodes} nodes • {preview.counts.jobs} jobs • {preview.counts.shops} shops • {preview.counts.houses} houses</b></div>
        <div class="pack-row"><span>{tr('تفاوت با پروژهٔ فعلی', 'Diff vs current project')}</span><b dir="ltr">+{preview.diff.added} / −{preview.diff.removed} / ~{preview.diff.changed}</b></div>
        {#each preview.migration_notes_fa as note (note)}<p class="pack-note">{note}</p>{/each}
        {#if preview.issues.length > 0}
          <ul class="pack-issues">
            {#each preview.issues as iss (iss.code + (iss.node ?? ''))}
              <li><b dir="ltr">{iss.code}</b> {iss.message_fa}</li>
            {/each}
          </ul>
        {/if}
        <details class="pack-sec"><summary>{tr('بررسی‌های امنیتی و پیش‌نمایش', 'Security checks and preview')}</summary>
          <ul>{#each preview.security_checks_fa as c (c)}<li>{c}</li>{/each}</ul>
          <ul>{#each preview.preview_fa as line (line)}<li>{line}</li>{/each}</ul>
        </details>
        {#if preview.valid}
          <label class="pack-confirm-label">
            <input class="pack-confirm-check" type="checkbox" bind:checked={confirmed} />
            <span>{tr('می‌دونم پروژهٔ فعلی جایگزین می‌شه (با Ctrl+Z برمی‌گرده) — تأیید می‌کنم.', 'I understand the current project is replaced (Ctrl+Z restores it) — confirm.')}</span>
          </label>
          <button class="save pack-import-btn" disabled={!confirmed || importBusy} onclick={doImport}>
            {importBusy ? tr('داره وارد می‌کنه…', 'Importing…') : tr('وارد کردن پک', 'Import pack')}
          </button>
        {/if}
      </div>
    {/if}
    {#if importToast}<p class="pack-ok" role="status">{importToast}</p>{/if}
  </div>
</section>

<style>
  .pack-panel { display: grid; gap: 9px; }
  .pack-card { padding: 10px; border-radius: 12px; border: 1px solid rgba(255,255,255,0.075); background: rgba(255,255,255,0.03); display: grid; gap: 7px; }
  .pack-card > strong { font-size: 11px; color: #e8f2fb; }
  .pack-note { margin: 0; font-size: 9px; line-height: 1.8; color: #8fa3ba; }
  .pack-form { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .pfld { display: grid; gap: 2px; font-size: 9px; color: #8fa3ba; }
  .pfld.wide { grid-column: span 2; }
  .pfld input, .pfld select, .pack-import-text { font-family: inherit; font-size: 10px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; width: 100%; }
  .pack-import-text { resize: vertical; font-family: ui-monospace, monospace; font-size: 8.5px; }
  .pack-file { font-size: 8.5px; color: #9fb2c8; }
  .save { font-family: inherit; font-size: 10px; font-weight: 600; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: rgba(84,220,208,0.16); color: #dcfffb; padding: 6px; cursor: pointer; }
  .save:disabled { opacity: 0.5; cursor: default; }
  .mini { font-family: inherit; font-size: 9.5px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 8px; cursor: pointer; }
  .mini:disabled { opacity: 0.5; cursor: default; }
  .pack-error { margin: 0; font-size: 9.5px; color: #ffc4bd; line-height: 1.7; }
  .pack-ok { margin: 0; font-size: 9.5px; color: #9be7c4; line-height: 1.7; }
  .pack-result { padding: 8px; border-radius: 10px; border: 1px solid rgba(84,220,208,0.25); background: rgba(47,184,173,0.06); display: grid; gap: 4px; }
  .pack-row { display: flex; justify-content: space-between; gap: 8px; font-size: 9px; color: #93a7bd; }
  .pack-row b { color: #e8f2fb; font-weight: 500; text-align: end; overflow-wrap: anywhere; }
  .pack-hash { font-family: ui-monospace, monospace; font-size: 7.5px; color: #77ddd5 !important; }
  .pack-actions { display: flex; gap: 5px; flex-wrap: wrap; margin-top: 3px; }
  .pack-preview { padding: 8px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(0,0,0,0.2); display: grid; gap: 5px; }
  .pack-preview.valid { border-color: rgba(52,211,153,0.3); }
  .pack-preview.invalid { border-color: rgba(255,120,110,0.35); }
  .pack-pill-row { display: flex; flex-wrap: wrap; gap: 4px; }
  .ppill { font-size: 8px; padding: 2px 7px; border-radius: 999px; background: rgba(255,255,255,0.06); color: #adbfd2; }
  .ppill.ok { background: rgba(52,211,153,0.14); color: #9be7c4; }
  .ppill.bad { background: rgba(255,120,110,0.14); color: #ffc4bd; }
  .ppill.warn { background: rgba(246,196,83,0.14); color: #f6d58f; }
  .pack-issues { margin: 0; padding-inline-start: 15px; display: grid; gap: 4px; font-size: 8.5px; line-height: 1.7; color: #ffc4bd; }
  .pack-issues b { font-size: 7.5px; color: #e8a59d; }
  .pack-sec { font-size: 8.5px; color: #93a7bd; }
  .pack-sec summary { cursor: pointer; }
  .pack-sec ul { margin: 4px 0 0; padding-inline-start: 15px; display: grid; gap: 2px; line-height: 1.7; }
  .pack-confirm-label { display: flex; align-items: flex-start; gap: 6px; font-size: 8.5px; line-height: 1.7; color: #c7d6e6; }
  .pack-confirm-label input { margin-top: 2px; }
</style>
