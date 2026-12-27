<script lang="ts">
  import { onMount } from 'svelte';
  import { project } from '$lib/project.svelte';
  import { newUuid, postTransaction } from '$lib/api';
  import EmptyState from './EmptyState.svelte';

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  type Rule = { id: string; name_fa: string; trigger: unknown; conditions: unknown[]; actions: unknown[]; enabled: boolean };
  type Block = { id: string; kind: string; label_fa: string; children: Block[] };

  let sentence = $state('وقتی بازیکن اسپاون شد؛ شرط‌ها: همیشه؛ عمل‌ها: 250 پول بده | پیام «خوش اومدی» بفرست');
  let name = $state('قانون خوش‌آمد');
  let ruleId = $state<string | null>(null);
  let rule = $state<Rule | null>(null);
  let blocks = $state<Block[]>([]);
  let toast = $state('');
  let busy = $state(false);

  let rules = $derived.by(() => {
    const raw = (project.state?.ir as { systems?: { rules?: Rule[] } } | undefined)?.systems;
    return raw?.rules ?? [];
  });

  async function callLogic(path: string, payload: Record<string, unknown>) {
    const res = await fetch(path, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
    });
    return (await res.json()) as { ok: boolean; rule?: Rule; blocks?: Block[]; sentence?: string; error?: string };
  }

  async function parseNow() {
    const res = await callLogic('/api/logic/parse', {
      sentence,
      id: ruleId ?? newUuid(),
      name_fa: name,
    });
    if (!res.ok || !res.rule) {
      toast = res.error ?? 'جمله ترجمه نشد.';
      return false;
    }
    rule = res.rule;
    blocks = res.blocks ?? [];
    if (res.sentence) sentence = res.sentence;
    toast = '';
    return true;
  }

  async function save() {
    busy = true;
    try {
      if (!(await parseNow())) return;
      if (!rule) return;
      const res = await postTransaction({
        label_fa: `ذخیرهٔ قانون «${name}»`,
        actor: 'human',
        commands: [{ type: 'rule_set', rule: { ...rule, id: ruleId ?? newUuid(), name_fa: name, enabled: true } }],
      });
      if (!res.ok) {
        toast = res.issues?.[0]?.message_fa ?? res.error ?? 'ذخیره نشد.';
        return;
      }
      project.applyResult(res);
      const savedRules = (res.state?.ir as { systems?: { rules?: Rule[] } } | undefined)?.systems?.rules ?? [];
      const saved = savedRules.find((r) => r.name_fa === name);
      if (saved) ruleId = saved.id;
      toast = 'قانون ذخیره شد؛ نمای جمله و بلوک هر دو از همین IR می‌خونن.';
    } finally {
      busy = false;
    }
  }

  async function loadRule(r: Rule) {
    ruleId = r.id;
    name = r.name_fa;
    const res = await callLogic('/api/logic/render', { rule: r });
    if (res.ok) {
      sentence = res.sentence ?? '';
      blocks = res.blocks ?? [];
      rule = r;
      toast = '';
    }
  }

  async function removeBlock(childIndex: number) {
    if (!rule) return;
    const next = blocks.map((b) => ({ ...b, children: b.children.filter((_, i) => i !== childIndex) }));
    const res = await callLogic('/api/logic/blocks', { blocks: next, base: rule });
    if (!res.ok || !res.rule) {
      toast = res.error ?? 'بلوک حذف نشد.';
      return;
    }
    rule = res.rule;
    blocks = blocks.map((b) => ({ ...b, children: b.children.filter((_, i) => i !== childIndex) }));
    sentence = res.sentence ?? sentence;
  }

  async function reparseBlocks() {
    const res = await parseNow();
    if (res) toast = 'نمای بلوک با جمله هم‌گام شد.';
  }

  onMount(() => {
    void parseNow();
  });
</script>

<section class="logic-builder" dir={lang === 'en' ? 'ltr' : 'rtl'}>
  <div class="lb-head">
    <strong>{tr('جمله‌ساز و بلوک‌ساز', 'Sentence & block builder')}</strong>
    <span class="tag">یک IR، سه نما</span>
  </div>
  <p class="hint">جملهٔ فارسی رو بنویس یا از قانون‌های موجود انتخاب کن؛ بلوک‌ها و کد از همین قانون ساخته می‌شن.</p>

  <div class="form-row">
    <label class="fld"><span>اسم قانون</span><input bind:value={name} /></label>
    <button class="mini" onclick={reparseBlocks}>{tr('ترجمه و هم‌گام‌سازی', 'Parse & sync')}</button>
  </div>
  <label class="fld">
    <span>جملهٔ فارسی</span>
    <textarea rows="3" bind:value={sentence} aria-label={tr('جملهٔ قانون', 'Rule sentence')}></textarea>
  </label>
  <div class="actions">
    <button class="save" disabled={busy} onclick={save}>{tr('ذخیره روی IR', 'Save to IR')}</button>
    <button class="mini" onclick={() => { sentence = 'وقتی بازیکن اسپاون شد؛ شرط‌ها: همیشه؛ عمل‌ها: 250 پول بده | پیام «خوش اومدی» بفرست'; void parseNow(); }}>{tr('نمونهٔ خوش‌آمد', 'Welcome example')}</button>
  </div>
  {#if toast}<p class="toast">{toast}</p>{/if}

  <div class="panes">
    <div class="pane">
      <span class="pane-title">نمای بلوک‌ها</span>
      {#each blocks as root (root.id)}
        <div class="block root">
          <div class="block-row"><span class="bkind">{root.kind}</span><strong>{root.label_fa}</strong></div>
          {#each root.children as child, i (child.id)}
            <div class="block child">
              <div class="block-row"><span class="bkind">{child.kind}</span><span>{child.label_fa}</span></div>
              <button class="mini danger" onclick={() => removeBlock(i)}>✕</button>
            </div>
          {/each}
        </div>
      {:else}
        <EmptyState compact title={tr('بلوکی نیست', 'No blocks yet')} text={tr('اول جمله رو ترجمه کن تا بلوک‌ها ساخته بشن.', 'Parse the sentence first to build blocks.')} />
      {/each}
    </div>
    <div class="pane">
      <span class="pane-title">قانون‌های ذخیره‌شده ({rules.length})</span>
      {#each rules as r (r.id)}
        <button class="rule-row" onclick={() => loadRule(r)}>
          <span>{r.name_fa}</span>
          <small dir="ltr">{r.actions.length} actions</small>
        </button>
      {:else}
        <EmptyState compact title={tr('قانونی ذخیره نشده', 'No saved rules')} text={tr('یا خودت بنویس یا از پک قانون‌ها استفاده کن.', 'Write your own or apply the rules pack.')} />
      {/each}
    </div>
  </div>
</section>

<style>
  .logic-builder { margin-top: 12px; display: grid; gap: 8px; }
  .lb-head { display: flex; justify-content: space-between; align-items: center; font-size: 11.5px; color: #eef4fb; }
  .tag { font-size: 9px; padding: 2px 6px; border-radius: 999px; background: rgba(84,220,208,0.16); color: #a9f4ee; }
  .hint { margin: 0; font-size: 9.5px; line-height: 1.75; color: #8fa3ba; }
  .form-row { display: grid; grid-template-columns: 1fr auto; gap: 6px; align-items: end; }
  .fld { display: grid; gap: 2px; font-size: 9.5px; color: #8fa3ba; }
  .fld input, .fld textarea { font-family: inherit; font-size: 10.5px; padding: 6px 8px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; width: 100%; }
  .actions { display: flex; gap: 6px; }
  .save { flex: 1; font-family: inherit; font-size: 10.5px; font-weight: 600; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: rgba(84,220,208,0.16); color: #dcfffb; padding: 6px; cursor: pointer; }
  .mini { font-family: inherit; font-size: 9.5px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 7px; cursor: pointer; }
  .mini.danger { color: #ffc4bd; border-color: rgba(255,120,110,0.3); }
  .toast { margin: 0; font-size: 10px; color: #9be7c4; line-height: 1.7; }
  .panes { display: grid; grid-template-columns: 1fr; gap: 7px; }
  .pane { display: grid; gap: 5px; padding: 7px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.03); }
  .pane-title { font-size: 9.5px; color: #8fa3ba; }
  .block { border-radius: 8px; background: rgba(255,255,255,0.04); border: 1px solid rgba(255,255,255,0.07); padding: 5px 7px; display: grid; gap: 4px; font-size: 10px; }
  .block.root { border-color: rgba(84,220,208,0.25); }
  .block.child { display: flex; justify-content: space-between; align-items: center; gap: 5px; background: rgba(5,10,17,0.5); }
  .block-row { display: flex; align-items: center; gap: 5px; color: #d7e4f3; }
  .bkind { font-size: 8px; padding: 1px 5px; border-radius: 999px; background: rgba(60,140,231,0.2); color: #a9d2ff; }
  .rule-row { font-family: inherit; display: flex; justify-content: space-between; gap: 6px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.035); color: #dbe7f4; padding: 5px 8px; cursor: pointer; font-size: 10px; text-align: right; }
  .rule-row small { color: #7f93aa; font-size: 8.5px; }
</style>
