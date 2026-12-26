<script lang="ts">
  import { onMount } from 'svelte';
  import { project } from '$lib/project.svelte';
  import { postTransaction } from '$lib/api';

  type Row = { id: string; openmp: string; classic: string; note_fa: string };
  type ServerOptions = {
    max_players: number;
    language: string;
    per_player_weather: boolean;
    object_draw_distance: number;
  };
  type Parity = {
    ok: boolean;
    openmp_primary: boolean;
    rows: Row[];
    server_options: ServerOptions;
    components: {
      openmp: { required: string[]; bundled_in: string; note_fa: string };
      classic: { include: string; plugins: string[]; note_fa: string };
      allow_037_clients: boolean;
    };
    classic_warnings: string[];
    openmp_version: string;
  };

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  let parity = $state<Parity | null>(null);
  let busy = $state(false);
  let toast = $state('');
  let frame = $state('');
  let maxPlayers = $state(50);
  let language = $state('');
  let perPlayerWeather = $state(true);
  let drawDistance = $state(300);

  async function load() {
    try {
      const res = await fetch('/api/parity');
      const data = (await res.json()) as Parity;
      if (!data.ok) return;
      parity = data;
      maxPlayers = data.server_options.max_players;
      language = data.server_options.language;
      perPlayerWeather = data.server_options.per_player_weather;
      drawDistance = data.server_options.object_draw_distance;
    } catch {
      frame = tr('پاریتی پاسخ نداد؛ اتصال هسته رو چک کن.', 'Parity endpoint failed; check the core connection.');
    }
  }

  async function saveOptions() {
    busy = true;
    toast = '';
    try {
      const res = await postTransaction({
        label_fa: 'ذخیرهٔ تنظیمات سرور open.mp',
        actor: 'human',
        commands: [
          {
            type: 'set_server_options',
            options: {
              max_players: Number(maxPlayers),
              language: language.trim(),
              per_player_weather: perPlayerWeather,
              object_draw_distance: Number(drawDistance),
            },
          },
        ],
      });
      if (!res.ok) {
        toast = res.issues?.[0]?.message_fa ?? res.error ?? 'تنظیمات ذخیره نشد.';
        return;
      }
      project.applyResult(res);
      toast = tr('تنظیمات سرور ذخیره شد؛ خروجی open.mp و کلاسیک از همین می‌خونن. با Ctrl+Z قابل برگشته.', 'Server options saved — open.mp and classic exports read them. Undo with Ctrl+Z.');
      await load();
    } catch {
      toast = tr('ارتباط با هستهٔ برقرار نشد.', 'Core connection failed.');
    } finally {
      busy = false;
    }
  }

  function badgeClass(status: string): string {
    if (status === 'native') return 'pbadge native';
    if (status === 'fallback') return 'pbadge fallback';
    if (status === 'plugin') return 'pbadge plugin';
    if (status === 'disabled') return 'pbadge disabled';
    return 'pbadge';
  }
  function statusLabel(status: string): string {
    if (lang === 'en') return status;
    if (status === 'native') return 'بومی';
    if (status === 'fallback') return 'جایگزین';
    if (status === 'plugin') return 'پلاگین';
    if (status === 'disabled') return 'خاموش';
    return status;
  }

  onMount(() => {
    void load();
  });
</script>

<section class="parity-panel" data-parity-panel>
  <div class="p-head">
    <div>
      <strong>{tr('پاریتی open.mp و SA-MP کلاسیک', 'open.mp & SA-MP classic parity')}</strong>
      <p>
        {tr(
          `هدف اصلی open.mp ${parity?.openmp_version ?? ''} است؛ هر قابلیت open.mp-only برای کلاسیک جایگزین یا هشدار صریح داره.`,
          `Primary target is open.mp ${parity?.openmp_version ?? ''}; every open.mp-only feature gets a classic fallback or a clear warning.`,
        )}
      </p>
    </div>
    <span class="primary-pill">{tr('هدف اصلی: open.mp', 'Primary: open.mp')}</span>
  </div>

  {#if frame}<p class="p-error" role="alert">{frame}</p>{/if}

  <div class="p-card">
    <strong>{tr('تنظیمات سرور و خروجی', 'Server & export options')}</strong>
    <div class="p-form">
      <label class="p-fld">
        <span>{tr('حداکثر بازیکن', 'Max players')}</span>
        <input type="number" min="1" max="1000" bind:value={maxPlayers} />
      </label>
      <label class="p-fld">
        <span>{tr('زبان سرور (خالی یا fa/en)', 'Server language (empty or fa/en)')}</span>
        <input dir="ltr" bind:value={language} placeholder="fa" />
      </label>
      <label class="p-fld">
        <span>{tr('فاصلهٔ نمایش آبجکت (m)', 'Object draw distance (m)')}</span>
        <input type="number" min="50" max="2000" bind:value={drawDistance} />
      </label>
      <label class="p-check">
        <input type="checkbox" bind:checked={perPlayerWeather} />
        <span>{tr('آب‌وهوای هر بازیکن (SetPlayerWeather مخصوص open.mp)', 'Per-player weather (open.mp SetPlayerWeather)')}</span>
      </label>
    </div>
    <button class="p-save" disabled={busy} onclick={saveOptions}>
      {busy ? tr('داره ذخیره می‌کنه…', 'Saving…') : tr('ذخیرهٔ تنظیمات سرور', 'Save server options')}
    </button>
    {#if toast}<p class="p-toast" role="status">{toast}</p>{/if}
  </div>

  {#if parity}
    <div class="p-card">
      <strong>{tr('کامپوننت‌های لازم', 'Required components')}</strong>
      <div class="p-comp-row">
        <span class="p-comp-label">open.mp</span>
        <div class="p-chips">
          {#each parity.components.openmp.required as comp (comp)}
            <span class="p-chip">{comp}</span>
          {/each}
        </div>
      </div>
      <p class="p-note">{parity.components.openmp.note_fa} ({parity.components.openmp.bundled_in})</p>
      <div class="p-comp-row">
        <span class="p-comp-label">classic</span>
        <div class="p-chips">
          <span class="p-chip soft">{parity.components.classic.include}</span>
          {#each parity.components.classic.plugins as plug (plug)}
            <span class="p-chip plugin">{plug}</span>
          {:else}
            <span class="p-chip soft">{tr('بدون پلاگین اضافه', 'no extra plugin')}</span>
          {/each}
        </div>
      </div>
      <p class="p-note">{parity.components.classic.note_fa}</p>
    </div>

    <div class="p-card">
      <strong>{tr('جدول قابلیت‌ها', 'Feature matrix')}</strong>
      <div class="p-rows">
        {#each parity.rows as row (row.id)}
          <div class="p-row">
            <div class="p-row-top">
              <b>{row.note_fa}</b>
              <div class="p-badges">
                <span class={badgeClass(row.openmp)}>open.mp: {statusLabel(row.openmp)}</span>
                <span class={badgeClass(row.classic)}>classic: {statusLabel(row.classic)}</span>
              </div>
            </div>
          </div>
        {/each}
      </div>
    </div>

    <div class="p-card">
      <strong>{tr(`هشدارهای خروجی کلاسیک (${parity.classic_warnings.length})`, `Classic export warnings (${parity.classic_warnings.length})`)}</strong>
      {#if parity.classic_warnings.length === 0}
        <p class="p-note">{tr('خروجی کلاسیک بدون هشدار جایگزینی است.', 'Classic export has no fallback warnings.')}</p>
      {:else}
        <ul class="p-warnings">
          {#each parity.classic_warnings as w, i (i)}
            <li>{w}</li>
          {/each}
        </ul>
      {/if}
    </div>
  {/if}
</section>

<style>
  .parity-panel { margin-top: 14px; display: grid; gap: 9px; }
  .p-head { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; }
  .p-head strong { font-size: 12px; color: #eef4fb; }
  .p-head p { margin: 4px 0 0; font-size: 9.5px; line-height: 1.8; color: #93a7bd; }
  .primary-pill { font-size: 8.5px; padding: 2px 7px; border-radius: 999px; background: rgba(84, 220, 208, 0.16); color: #a9f4ee; white-space: nowrap; }
  .p-card { padding: 10px; border-radius: 12px; border: 1px solid rgba(255, 255, 255, 0.075); background: rgba(255, 255, 255, 0.03); display: grid; gap: 7px; }
  .p-card strong { font-size: 11px; color: #e8f2fb; }
  .p-form { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .p-fld { display: grid; gap: 2px; font-size: 9px; color: #8fa3ba; }
  .p-fld input { font-family: inherit; font-size: 10px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255, 255, 255, 0.12); background: rgba(255, 255, 255, 0.05); color: #eef4fb; width: 100%; }
  .p-check { grid-column: span 2; display: flex; align-items: center; gap: 6px; font-size: 9.5px; color: #b8c8db; }
  .p-save { font-family: inherit; font-size: 10px; font-weight: 600; border-radius: 9px; border: 1px solid rgba(84, 220, 208, 0.4); background: rgba(84, 220, 208, 0.16); color: #dcfffb; padding: 6px; cursor: pointer; }
  .p-save:disabled { opacity: 0.5; cursor: default; }
  .p-toast { margin: 0; font-size: 9.5px; color: #9be7c4; line-height: 1.7; }
  .p-error { margin: 0; font-size: 10px; color: #ffc4bd; line-height: 1.7; }
  .p-comp-row { display: flex; align-items: flex-start; gap: 7px; }
  .p-comp-label { font-family: ui-monospace, monospace; font-size: 8.5px; color: #77ddd5; min-width: 44px; }
  .p-chips { display: flex; flex-wrap: wrap; gap: 4px; }
  .p-chip { font-size: 8.5px; padding: 2px 6px; border-radius: 999px; background: rgba(84, 220, 208, 0.13); color: #b9f5ef; }
  .p-chip.soft { background: rgba(255, 255, 255, 0.06); color: #b8c7da; }
  .p-chip.plugin { background: rgba(246, 196, 83, 0.12); color: #f6d58f; }
  .p-note { margin: 0; font-size: 8.5px; line-height: 1.7; color: #8296ad; }
  .p-rows { display: grid; gap: 4px; max-height: 230px; overflow-y: auto; padding-inline-end: 2px; }
  .p-row { padding: 6px 7px; border-radius: 8px; background: rgba(0, 0, 0, 0.2); border: 1px solid rgba(255, 255, 255, 0.05); }
  .p-row-top { display: grid; gap: 4px; }
  .p-row b { font-size: 9px; color: #cbd9e8; font-weight: 500; line-height: 1.65; }
  .p-badges { display: flex; flex-wrap: wrap; gap: 4px; }
  .pbadge { font-size: 8px; padding: 1px 6px; border-radius: 999px; }
  .pbadge.native { background: rgba(52, 211, 153, 0.14); color: #9be7c4; }
  .pbadge.fallback { background: rgba(246, 196, 83, 0.14); color: #f6d58f; }
  .pbadge.plugin { background: rgba(60, 140, 231, 0.16); color: #b7d8ff; }
  .pbadge.disabled { background: rgba(255, 255, 255, 0.07); color: #9eb1c6; }
  .p-warnings { margin: 0; padding-inline-start: 16px; display: grid; gap: 4px; font-size: 8.5px; line-height: 1.7; color: #f1d798; }
</style>
