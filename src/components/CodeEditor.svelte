<script lang="ts">
  import { onMount } from 'svelte';
  import { project } from '$lib/project.svelte';
  import { newUuid, postTransaction } from '$lib/api';

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  type Fragment = { id: string; name_fa: string; region_name: string; code: string; enabled: boolean };

  let fragments = $derived.by(() => {
    const raw = (project.state?.ir as { systems?: Record<string, unknown> } | undefined)?.systems;
    return ((raw ?? {}) as { code_fragments?: Fragment[] }).code_fragments ?? [];
  });
  let activeId = $state<string | null>(null);
  let name = $state('قطعهٔ کد جدید');
  let region = $state('player_helper');
  let code = $state('stock UserWelcome(playerid)\n{\n    SendClientMessage(playerid, 0x9BE7C4FF, "سلام!");\n    return 1;\n}\n');
  let generated = $state('');
  let generatedRegionCount = $state(0);
  let toast = $state('');
  let busy = $state(false);
  let editorHost: HTMLDivElement | undefined = $state();
  let editorView: { destroy: () => void; state: { doc: { toString: () => string } }; dispatch: (t: unknown) => void } | null = null;
  let cmLoaded = $state(false);
  let cmError = $state('');

  async function mountEditor() {
    if (!editorHost) return;
    try {
      const [{ EditorView, basicSetup }, { cpp }] = await Promise.all([
        import('codemirror'),
        import('@codemirror/lang-cpp'),
      ]);
      if (editorView) editorView.destroy();
      editorView = new EditorView({
        doc: code,
        parent: editorHost,
        extensions: [
          basicSetup,
          cpp(),
          EditorView.updateListener.of((u: { docChanged: boolean; state: { doc: { toString: () => string } } }) => {
            if (u.docChanged) code = u.state.doc.toString();
          }),
        ],
      }) as unknown as typeof editorView;
      cmLoaded = true;
    } catch (e) {
      console.error(e);
      cmError = 'CodeMirror بارگذاری نشد؛ از ویرایشگر ساده استفاده کن.';
    }
  }

  async function refreshGenerated() {
    try {
      const res = await fetch('/api/codegen/preview?target=openmp');
      const data = (await res.json()) as { ok: boolean; content?: string };
      generated = data.ok ? data.content ?? '' : '';
      generatedRegionCount = (generated.match(/SF-USER-BEGIN/g) ?? []).length;
    } catch {
      generated = '';
    }
  }

  function loadFragment(f: Fragment) {
    activeId = f.id;
    name = f.name_fa;
    region = f.region_name;
    code = f.code;
    if (editorView) {
      editorView.dispatch({ changes: { from: 0, to: editorView.state.doc.toString().length, insert: code } });
    }
    toast = '';
  }

  function newFragment() {
    activeId = null;
    name = 'قطعهٔ کد جدید';
    region = 'user_helper';
    code = 'stock UserHelper()\n{\n    return 1;\n}\n';
    editorView?.dispatch({ changes: { from: 0, to: editorView?.state.doc.toString().length ?? 0, insert: code } });
    toast = '';
  }

  async function saveFragment() {
    busy = true;
    toast = '';
    try {
      const res = await postTransaction({
        label_fa: `ذخیرهٔ قطعهٔ کد «${name}»`,
        actor: 'human',
        commands: [
          {
            type: 'code_fragment_set',
            fragment: {
              id: activeId ?? newUuid(),
              name_fa: name,
              region_name: region,
              code,
              enabled: true,
            },
          },
        ],
      });
      if (!res.ok) {
        toast = res.issues?.[0]?.message_fa ?? res.error ?? 'ذخیره نشد.';
        return;
      }
      project.applyResult(res);
      const state = res.state?.ir as { systems?: { code_fragments?: Fragment[] } } | undefined;
      const saved = state?.systems?.code_fragments?.find((f) => f.region_name === region);
      if (saved) activeId = saved.id;
      toast = 'قطعهٔ کد ذخیره شد؛ ناحیهٔ نشان‌دار توی خروجی حفظ می‌شه.';
      await refreshGenerated();
    } catch (e) {
      console.error(e);
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    } finally {
      busy = false;
    }
  }

  async function removeFragment(id: string) {
    busy = true;
    try {
      const res = await postTransaction({
        label_fa: 'حذف قطعهٔ کد',
        actor: 'human',
        commands: [{ type: 'code_fragment_delete', id }],
      });
      if (res.ok) {
        project.applyResult(res);
        if (activeId === id) newFragment();
        toast = 'قطعهٔ کد حذف شد.';
        await refreshGenerated();
      }
    } finally {
      busy = false;
    }
  }

  onMount(() => {
    void mountEditor();
    void refreshGenerated();
  });
</script>

<section class="code-editor" dir={lang === 'en' ? 'ltr' : 'rtl'}>
  <div class="head-row">
    <div>
      <strong>{tr('کد مستقیم و ناحیه‌های محافظت‌شده', 'Direct code & protected regions')}</strong>
      <p>کدی که می‌نویسی توی ناحیهٔ مشخص ذخیره می‌شه و موقع تولید دوباره دست‌نخورده می‌مونه.</p>
    </div>
    <span class="cm-badge">{cmLoaded ? 'CodeMirror 6' : 'در حال بارگذاری…'}</span>
  </div>

  <div class="form-row">
    <label class="fld"><span>اسم</span><input bind:value={name} /></label>
    <label class="fld"><span>نام ناحیه (انگلیسی)</span><input dir="ltr" bind:value={region} /></label>
  </div>

  {#if cmError}<p class="warn">{cmError}</p>{/if}
  <div class="cm-host" bind:this={editorHost} aria-label={tr('ویرایشگر کد قطعه', 'Snippet code editor')}></div>
  {#if !cmLoaded}
    <textarea class="fallback" rows="8" bind:value={code} aria-label={tr('ویرایشگر سادهٔ کد', 'Simple code editor')}></textarea>
  {/if}

  <div class="actions">
    <button class="save" disabled={busy} onclick={saveFragment}>{tr('ذخیره روی IR', 'Save to IR')}</button>
    <button class="mini" onclick={newFragment}>{tr('قطعهٔ جدید', 'New snippet')}</button>
    <button class="mini" onclick={refreshGenerated}>{tr('تازه‌سازی خروجی', 'Refresh generated')}</button>
  </div>
  {#if toast}<p class="toast">{toast}</p>{/if}

  {#if fragments.length > 0}
    <div class="frag-list">
      {#each fragments as f (f.id)}
        <div class="frag-row">
          <button class="frag-main" onclick={() => loadFragment(f)}>
            <span>{f.name_fa}</span>
            <small dir="ltr">SF-USER-BEGIN {f.region_name}</small>
          </button>
          <button class="mini danger" onclick={() => removeFragment(f.id)}>✕</button>
        </div>
      {/each}
    </div>
  {/if}

  <div class="gen-head">
    <strong>{tr('خروجی تولیدی (open.mp)', 'Generated output (open.mp)')}</strong>
    <span class="region-count" dir="ltr">{generatedRegionCount} protected regions</span>
  </div>
  <pre class="gen-preview" dir="ltr">{generated.slice(
    Math.max(0, generated.indexOf('SF-USER-BEGIN') - 260),
    Math.max(0, generated.indexOf('SF-USER-BEGIN') - 260) + 2600
  ) || 'هنوز خروجی آماده نیست.'}</pre>
</section>

<style>
  .code-editor { margin-top: 12px; display: grid; gap: 8px; }
  .head-row { display: flex; justify-content: space-between; gap: 8px; align-items: flex-start; font-size: 11px; color: #e8f1fb; }
  .head-row p { margin: 4px 0 0; font-size: 9.5px; line-height: 1.7; color: #8fa3ba; }
  .cm-badge { flex-shrink: 0; font-size: 9px; padding: 2px 6px; border-radius: 999px; background: rgba(84,220,208,0.14); color: #a9f4ee; }
  .form-row { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .fld { display: grid; gap: 2px; font-size: 9.5px; color: #8fa3ba; }
  .fld input { font-family: inherit; font-size: 10.5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; }
  .cm-host { border-radius: 10px; border: 1px solid rgba(255,255,255,0.12); overflow: hidden; max-height: 190px; font-size: 10.5px; }
  .cm-host :global(.cm-editor) { min-height: 120px; background: #08111d; color: #dbe8f5; }
  .cm-host :global(.cm-gutters) { background: #07101a; color: #5e7389; border: none; }
  .fallback { font-family: ui-monospace, monospace; font-size: 10px; width: 100%; border-radius: 9px; border: 1px solid rgba(255,255,255,0.12); background: #08111d; color: #dbe8f5; padding: 7px; }
  .actions { display: flex; gap: 5px; }
  .save { flex: 1; font-family: inherit; font-size: 10.5px; font-weight: 600; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: rgba(84,220,208,0.16); color: #dcfffb; padding: 7px; cursor: pointer; }
  .mini { font-family: inherit; font-size: 9.5px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 6px; cursor: pointer; }
  .mini.danger { color: #ffc4bd; border-color: rgba(255,120,110,0.3); }
  .toast { margin: 0; font-size: 10.5px; color: #9be7c4; line-height: 1.7; }
  .warn { margin: 0; color: #ffc4bd; font-size: 10px; }
  .frag-list { display: grid; gap: 4px; }
  .frag-row { display: grid; grid-template-columns: 1fr auto; gap: 4px; }
  .frag-main { font-family: inherit; display: flex; justify-content: space-between; gap: 6px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.035); color: #dbe7f4; padding: 5px 8px; cursor: pointer; font-size: 10px; text-align: right; }
  .frag-main small { color: #7f93aa; font-size: 8.5px; }
  .gen-head { display: flex; justify-content: space-between; align-items: center; font-size: 10px; color: #cfdcea; }
  .region-count { font-size: 8.5px; color: #8fa3ba; }
  .gen-preview { margin: 0; max-height: 220px; overflow: auto; padding: 8px 9px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(3,7,12,0.75); color: #cfe0f2; font-family: ui-monospace, monospace; font-size: 9px; line-height: 1.6; white-space: pre; text-align: left; }
</style>
