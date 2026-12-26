<script lang="ts">
  import { onMount } from 'svelte';

  type Target = {
    status: string;
    codegen: string;
    note_fa: string;
    warning_fa?: string | null;
  };
  type Row = {
    id: string;
    label_fa: string;
    present: boolean;
    openmp: Target;
    classic: Target;
  };
  type Summary = {
    total: number;
    present: number;
    openmp_works: number;
    openmp_fallback: number;
    classic_works: number;
    classic_fallback: number;
    classic_warned: number;
    classic_plugin: number;
    classic_disabled: number;
  };
  type Matrix = {
    schema: string;
    generator: string;
    target_primary: string;
    target_compat: string;
    openmp_version: string;
    classic_version: string;
    rows: Row[];
    summary: Summary;
    classic_export_warnings: string[];
  };

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  let matrix = $state<Matrix | null>(null);
  let error = $state('');
  let toast = $state('');
  let filter = $state<'all' | 'present' | 'issue'>('all');

  let rows = $derived.by(() => {
    const all = matrix?.rows ?? [];
    if (filter === 'present') return all.filter((r) => r.present);
    if (filter === 'issue') {
      return all.filter(
        (r) => r.classic.status !== 'works' || r.openmp.status !== 'works',
      );
    }
    return all;
  });

  function statusLabel(status: string): string {
    if (lang === 'en') return status;
    if (status === 'works') return 'کار می‌کنه';
    if (status === 'fallback') return 'جایگزین';
    if (status === 'warned') return 'با هشدار';
    if (status === 'plugin') return 'پلاگین';
    if (status === 'disabled') return 'خاموش';
    return status;
  }

  async function load() {
    try {
      const res = await fetch('/api/compat-matrix');
      const data = (await res.json()) as Matrix;
      if (!data.schema) throw new Error('bad');
      matrix = data;
      error = '';
    } catch {
      error = tr('ماتریس سازگاری از هسته نیومد؛ یک بار دیگه امتحان کن.', 'Compat matrix did not load from the core; try again.');
    }
  }

  function download() {
    if (!matrix) return;
    const blob = new Blob([JSON.stringify(matrix, null, 2) + '\n'], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = 'sanforge-compat-matrix.json';
    a.click();
    URL.revokeObjectURL(url);
    toast = tr('ماتریس کامل به‌صورت JSON دانلود شد (از خروجی واقعی کدجن).', 'Full matrix downloaded as JSON (generated from real codegen metadata).');
  }

  onMount(() => {
    void load();
  });
</script>

<section class="compat-panel" data-compat-panel>
  <div class="c-head">
    <div>
      <strong>{tr('ماتریس کامل سازگاری SA-MP کلاسیک', 'Full SA-MP classic compatibility matrix')}</strong>
      <p>
        {tr(
          'همهٔ سیستم‌ها و قابلیت‌ها از روی متادیتای واقعی کدجن ساخته شده؛ هر ردیف می‌گه open.mp و کلاسیک کار می‌کنن، جایگزین دارن یا هشدار می‌دن.',
          'Every system and feature is generated from real codegen metadata; each row says whether open.mp and classic work, fall back, or warn.',
        )}
      </p>
    </div>
    <button class="mini compat-download" disabled={!matrix} onclick={download}>{tr('دانلود JSON', 'Download JSON')}</button>
  </div>
  {#if error}<p class="c-error" role="alert">{error}</p>{/if}
  {#if toast}<p class="c-toast" role="status">{toast}</p>{/if}

  {#if matrix}
    <div class="c-summary">
      <span class="c-chip">{tr('کل قابلیت‌ها', 'Total')} <b dir="ltr">{matrix.summary.total}</b></span>
      <span class="c-chip on">{tr('فعال در این پروژه', 'In this project')} <b dir="ltr">{matrix.summary.present}</b></span>
      <span class="c-chip ok">open.mp <b dir="ltr">{matrix.summary.openmp_works}</b> {tr('بی‌مشکل', 'works')}</span>
      <span class="c-chip warn">classic <b dir="ltr">{matrix.summary.classic_fallback}</b> {tr('جایگزین', 'fallback')}</span>
      <span class="c-chip bad">classic <b dir="ltr">{matrix.summary.classic_warned}</b> {tr('با هشدار', 'warned')}</span>
    </div>

    <div class="c-filters" role="tablist" aria-label={tr('فیلتر ماتریس', 'Matrix filter')}>
      <button class={filter === 'all' ? 'cf active' : 'cf'} onclick={() => (filter = 'all')}>{tr('همه', 'All')}</button>
      <button class={filter === 'present' ? 'cf active' : 'cf'} onclick={() => (filter = 'present')}>{tr('فعال در پروژه', 'Present')}</button>
      <button class={filter === 'issue' ? 'cf active' : 'cf'} onclick={() => (filter = 'issue')}>{tr('جایگزین/هشدار', 'Fallback / warned')}</button>
    </div>

    <div class="c-rows">
      {#each rows as row (row.id)}
        <div class="c-row" data-compat-id={row.id} data-present={row.present}>
          <div class="c-row-head">
            <b>{row.label_fa}</b>
            {#if row.present}<span class="c-active">{tr('فعال', 'active')}</span>{/if}
          </div>
          <div class="c-badges">
            <span class={`cs ${row.openmp.status}`}>open.mp: {statusLabel(row.openmp.status)}</span>
            <span class={`cs ${row.classic.status}`}>classic: {statusLabel(row.classic.status)}</span>
          </div>
          {#if row.classic.warning_fa}
            <p class="c-warning">{row.classic.warning_fa}</p>
          {:else}
            <p class="c-note">{row.classic.note_fa}</p>
          {/if}
        </div>
      {/each}
      {#if rows.length === 0}
        <p class="c-note">{tr('با این فیلتر ردیفی نیست.', 'No rows for this filter.')}</p>
      {/if}
    </div>

    <p class="c-source" dir="ltr">
      {matrix.schema} • {matrix.generator} • open.mp {matrix.openmp_version} • classic {matrix.classic_version} •
      {tr('هشدارهای واقعی خروجی کلاسیک:', 'real classic export warnings:')} {matrix.classic_export_warnings.length}
    </p>
  {/if}
</section>

<style>
  .compat-panel { margin-top: 14px; display: grid; gap: 9px; }
  .c-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; }
  .c-head strong { font-size: 12px; color: #eef4fb; }
  .c-head p { margin: 4px 0 0; font-size: 9.5px; line-height: 1.8; color: #93a7bd; }
  .compat-download { white-space: nowrap; }
  .c-error { margin: 0; font-size: 10px; color: #ffc4bd; }
  .c-toast { margin: 0; font-size: 9.5px; color: #9be7c4; line-height: 1.7; }
  .c-summary { display: flex; flex-wrap: wrap; gap: 4px; }
  .c-chip { font-size: 8.5px; padding: 3px 7px; border-radius: 999px; background: rgba(255,255,255,0.06); color: #adbfd2; }
  .c-chip b { color: #eef4fb; font-weight: 600; }
  .c-chip.on { background: rgba(84,220,208,0.13); color: #a9f4ee; }
  .c-chip.ok { background: rgba(52,211,153,0.13); color: #9be7c4; }
  .c-chip.warn { background: rgba(246,196,83,0.13); color: #f6d58f; }
  .c-chip.bad { background: rgba(255,120,110,0.13); color: #ffc4bd; }
  .c-filters { display: flex; gap: 4px; flex-wrap: wrap; }
  .cf { font-family: inherit; font-size: 8.5px; border-radius: 999px; border: 1px solid rgba(255,255,255,0.09); background: rgba(255,255,255,0.04); color: #b8c8db; padding: 3px 8px; cursor: pointer; }
  .cf.active { background: rgba(84,220,208,0.16); border-color: rgba(84,220,208,0.42); color: #e7fffc; }
  .c-rows { display: grid; gap: 4px; max-height: 280px; overflow-y: auto; padding-inline-end: 2px; }
  .c-row { padding: 6px 8px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.06); background: rgba(255,255,255,0.03); display: grid; gap: 4px; }
  .c-row[data-present="true"] { border-color: rgba(84,220,208,0.18); background: rgba(47,184,173,0.045); }
  .c-row-head { display: flex; justify-content: space-between; align-items: center; gap: 6px; }
  .c-row-head b { font-size: 9.5px; color: #dbe8f5; font-weight: 500; }
  .c-active { font-size: 8px; padding: 1px 6px; border-radius: 999px; background: rgba(84,220,208,0.14); color: #a9f4ee; white-space: nowrap; }
  .c-badges { display: flex; flex-wrap: wrap; gap: 4px; }
  .cs { font-size: 8px; padding: 1px 6px; border-radius: 999px; }
  .cs.works { background: rgba(52,211,153,0.14); color: #9be7c4; }
  .cs.fallback { background: rgba(246,196,83,0.14); color: #f6d58f; }
  .cs.warned { background: rgba(255,120,110,0.14); color: #ffc4bd; }
  .cs.plugin { background: rgba(60,140,231,0.16); color: #b7d8ff; }
  .cs.disabled { background: rgba(255,255,255,0.07); color: #9eb1c6; }
  .c-warning { margin: 0; font-size: 8.5px; line-height: 1.7; color: #f1d798; }
  .c-note { margin: 0; font-size: 8.5px; line-height: 1.7; color: #8296ad; }
  .c-source { margin: 0; font-size: 8px; color: #6f8298; line-height: 1.7; text-align: left; }
</style>
