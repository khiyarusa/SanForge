<script lang="ts">
  import { onMount } from 'svelte';

  type Report = {
    ok: boolean;
    schema: string;
    target: 'openmp' | 'classic';
    generator: string;
    deterministic_hash: string;
    files: number;
    pawn_lines: number;
    comment_lines: number;
    comment_percent: number;
    sections: string[];
    persian_string_lines: number;
    user_region_markers: number;
    warnings: string[];
    checks: Record<string, boolean>;
  };

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  let target = $state<'openmp' | 'classic'>('openmp');
  let report = $state<Report | null>(null);
  let error = $state('');
  let busy = $state(false);

  const checkLabels: Record<string, [string, string]> = {
    validation_passed: ['اعتبارسنجی قبل از کدجن', 'Validation before codegen'],
    deterministic: ['خروجی تکرارپذیر (بایت‌به‌بایت)', 'Deterministic output (byte-identical)'],
    ir_unchanged: ['IR دست‌نخورده می‌مونه', 'IR stays untouched'],
    include_ok: ['اینکلود هدف درست است', 'Target include is correct'],
    sections_present: ['بخش‌بندی و تیترها', 'Sections and headings'],
    comments_present: ['کامنت‌های خوانا', 'Readable comments'],
    persian_strings_quoted: ['رشته‌های فارسی داخل کوتیشن', 'Persian strings quoted'],
    user_regions_preserved: ['ناحیه‌های کد کاربر حفظ شدن', 'User code regions preserved'],
    newline_terminated: ['فایل‌ها با خط جدید تموم می‌شن', 'Files end with newline'],
    no_placeholder_markers: ['بدون TODO/FIXME', 'No TODO/FIXME markers'],
  };

  async function load() {
    busy = true;
    error = '';
    try {
      const res = await fetch(`/api/codegen/quality?target=${target}`);
      const data = (await res.json()) as Report;
      if (!data.schema) throw new Error('bad');
      report = data;
    } catch {
      error = tr('گزارش کیفیت کدجن نیومد؛ اتصال هسته رو چک کن.', 'Codegen quality report failed; check the core connection.');
    } finally {
      busy = false;
    }
  }

  function setTarget(next: 'openmp' | 'classic') {
    target = next;
    void load();
  }

  onMount(() => {
    void load();
  });
</script>

<section class="quality-panel" data-quality-panel>
  <div class="q-head">
    <div>
      <strong>{tr('کیفیت و تکرارپذیری کدجن Pawn', 'Pawn codegen quality & determinism')}</strong>
      <p>
        {tr(
          'گزارش از خود هستهٔ Rust میاد: همون IR دو بار ساخته می‌شه تا خروجی بایت‌به‌بایت یکسان باشه؛ کامپایل بدون هشدار توی تست بوت هر دو سرور چک می‌شه.',
          'Report comes from the Rust core: the same IR is generated twice for byte-identical output; warning-free compile is verified by both servers’ boot tests.',
        )}
      </p>
    </div>
    <div class="q-targets">
      <button class={target === 'openmp' ? 'qt active' : 'qt'} onclick={() => setTarget('openmp')}>open.mp</button>
      <button class={target === 'classic' ? 'qt active' : 'qt'} onclick={() => setTarget('classic')}>SA-MP classic</button>
    </div>
  </div>
  {#if error}<p class="q-error" role="alert">{error}</p>{/if}
  {#if busy && !report}<p class="q-note">{tr('داره کیفیت کدجن رو اندازه می‌گیره…', 'Measuring codegen quality…')}</p>{/if}
  {#if report}
    <div class="q-card">
      <div class="q-stats">
        <span class={report.ok ? 'q-pill ok' : 'q-pill bad'}>{report.ok ? tr('همهٔ بررسی‌ها پاس', 'All checks pass') : tr('بررسی ناموفق', 'Check failed')}</span>
        <span class="q-pill" dir="ltr">{report.target} • {report.files} {tr('فایل', 'files')}</span>
        <span class="q-pill" dir="ltr">{report.pawn_lines} {tr('خط Pawn', 'Pawn lines')}</span>
        <span class="q-pill" dir="ltr">{report.comment_percent}% {tr('کامنت', 'comments')}</span>
        <span class="q-pill" dir="ltr">{report.sections.length} {tr('بخش', 'sections')}</span>
        <span class="q-pill" dir="ltr">{report.warnings.length} {tr('هشدار خروجی', 'export warnings')}</span>
      </div>
      <p class="q-hash" dir="ltr">{report.deterministic_hash}</p>
      <div class="q-checks">
        {#each Object.entries(report.checks) as [key, passed] (key)}
          <div class={passed ? 'q-check ok' : 'q-check bad'}>
            <span aria-hidden="true">{passed ? '✓' : '✕'}</span>
            <small>{checkLabels[key] ? tr(checkLabels[key][0], checkLabels[key][1]) : key}</small>
          </div>
        {/each}
      </div>
      <div class="q-sections">
        {#each report.sections as sec (sec)}
          <span class="q-sec">{sec}</span>
        {/each}
      </div>
      {#if report.warnings.length > 0}
        <ul class="q-warnings">
          {#each report.warnings as w, i (i)}<li>{w}</li>{/each}
        </ul>
      {/if}
    </div>
  {/if}
</section>

<style>
  .quality-panel { margin-top: 14px; display: grid; gap: 9px; }
  .q-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; }
  .q-head strong { font-size: 12px; color: #eef4fb; }
  .q-head p { margin: 4px 0 0; font-size: 9.5px; line-height: 1.8; color: #93a7bd; }
  .q-targets { display: flex; gap: 4px; flex-shrink: 0; }
  .qt { font-family: inherit; font-size: 8.5px; border-radius: 999px; border: 1px solid rgba(255,255,255,0.09); background: rgba(255,255,255,0.04); color: #b8c8db; padding: 3px 8px; cursor: pointer; }
  .qt.active { background: rgba(84,220,208,0.16); border-color: rgba(84,220,208,0.42); color: #e7fffc; }
  .q-error { margin: 0; font-size: 10px; color: #ffc4bd; }
  .q-note { margin: 0; font-size: 9.5px; color: #8fa3ba; }
  .q-card { padding: 10px; border-radius: 12px; border: 1px solid rgba(255,255,255,0.075); background: rgba(255,255,255,0.03); display: grid; gap: 7px; }
  .q-stats { display: flex; flex-wrap: wrap; gap: 4px; }
  .q-pill { font-size: 8.5px; padding: 2px 7px; border-radius: 999px; background: rgba(255,255,255,0.06); color: #adbfd2; }
  .q-pill.ok { background: rgba(52,211,153,0.14); color: #9be7c4; }
  .q-pill.bad { background: rgba(255,120,110,0.14); color: #ffc4bd; }
  .q-hash { margin: 0; font-size: 8.5px; color: #77ddd5; font-family: ui-monospace, monospace; }
  .q-checks { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; }
  .q-check { display: flex; align-items: center; gap: 4px; font-size: 8.5px; padding: 3px 6px; border-radius: 7px; background: rgba(0,0,0,0.2); }
  .q-check.ok { color: #9be7c4; }
  .q-check.bad { color: #ffc4bd; }
  .q-sections { display: flex; flex-wrap: wrap; gap: 4px; }
  .q-sec { font-size: 8px; padding: 2px 6px; border-radius: 999px; background: rgba(84,220,208,0.1); color: #b9f5ef; }
  .q-warnings { margin: 0; padding-inline-start: 16px; display: grid; gap: 3px; font-size: 8.5px; line-height: 1.7; color: #f1d798; }
</style>
