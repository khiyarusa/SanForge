<script lang="ts">
  import { project } from '$lib/project.svelte';
  import { newUuid, postTransaction } from '$lib/api';
  import { formatCount } from '$lib/format';

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  type Td = {
    id: string;
    name_fa: string;
    text_fa: string;
    x: number;
    y: number;
    letter_size_x: number;
    letter_size_y: number;
    text_size_x: number;
    text_size_y: number;
    color: number;
    alignment: number;
    use_box: boolean;
    box_color: number;
    box_size_x: number;
    box_size_y: number;
    font: number;
    outline: number;
    shadow: number;
    player_specific: boolean;
    show_on_spawn: boolean;
    enabled: boolean;
  };

  const MAX_GLOBAL = 2048;
  const MAX_PLAYER = 256;

  function blank(): Td {
    return {
      id: newUuid(),
      name_fa: 'تکست‌دراو جدید',
      text_fa: 'SanForge',
      x: 40,
      y: 40,
      letter_size_x: 0.35,
      letter_size_y: 1.2,
      text_size_x: 240,
      text_size_y: 48,
      color: 0xffffffff,
      alignment: 1,
      use_box: true,
      box_color: 0x000000aa,
      box_size_x: 280,
      box_size_y: 56,
      font: 1,
      outline: 1,
      shadow: 0,
      player_specific: false,
      show_on_spawn: true,
      enabled: true,
    };
  }

  let td = $state<Td>(blank());
  let toast = $state('');
  let busy = $state(false);
  let selectedOnCanvas = $state(false);
  let svg: SVGSVGElement | undefined = $state();

  let systems = $derived.by(() => {
    const raw = (project.state?.ir as { systems?: Record<string, unknown> } | undefined)?.systems;
    return (raw ?? {}) as { textdraws?: Td[] };
  });
  let all = $derived(systems.textdraws ?? []);
  let globalCount = $derived(all.filter((t) => t.enabled && !t.player_specific).length);
  let playerCount = $derived(all.filter((t) => t.enabled && t.player_specific).length);

  function hex(n: number): string {
    return `#${(n >>> 0).toString(16).padStart(8, '0').slice(2)}`;
  }
  function alpha(n: number): string {
    return ((n & 0xff) / 255).toFixed(2);
  }
  function colorHexParts(n: number): { color: string; opacity: number } {
    return { color: hex(n), opacity: Number(alpha(n)) };
  }

  let textColor = $derived(colorHexParts(td.color));
  let boxColor = $derived(colorHexParts(td.box_color));

  function loadTd(t: Td) {
    td = { ...t };
    selectedOnCanvas = true;
    toast = '';
  }

  function onPointerMove(ev: PointerEvent) {
    if (!selectedOnCanvas || !svg || ev.buttons !== 1) return;
    const rect = svg.getBoundingClientRect();
    const x = ((ev.clientX - rect.left) / rect.width) * 640;
    const y = ((ev.clientY - rect.top) / rect.height) * 448;
    td.x = Math.round(x * 10) / 10;
    td.y = Math.round(y * 10) / 10;
  }

  async function save() {
    busy = true;
    toast = '';
    try {
      const res = await postTransaction({
        label_fa: `ذخیرهٔ تکست‌دراو «${td.name_fa}»`,
        actor: 'human',
        commands: [{ type: 'textdraw_set', textdraw: { ...td } }],
      });
      if (!res.ok) {
        toast = res.issues?.[0]?.message_fa ?? res.error ?? 'ذخیره نشد.';
        return;
      }
      project.applyResult(res);
      toast = 'تکست‌دراو ذخیره شد؛ روی بوم ۶۴۰×۴۴۸ و توی خروجی کد می‌شینه.';
    } catch (e) {
      console.error(e);
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    } finally {
      busy = false;
    }
  }

  async function remove(id: string) {
    busy = true;
    try {
      const res = await postTransaction({
        label_fa: 'حذف تکست‌دراو',
        actor: 'human',
        commands: [{ type: 'textdraw_delete', id }],
      });
      if (!res.ok) {
        toast = res.issues?.[0]?.message_fa ?? res.error ?? 'حذف نشد.';
        return;
      }
      project.applyResult(res);
      if (td.id === id) td = blank();
      toast = 'تکست‌دراو حذف شد.';
    } finally {
      busy = false;
    }
  }
</script>

<section class="td-editor" dir={lang === 'en' ? 'ltr' : 'rtl'}>
  <div class="budget-row">
    <div class="budget">
      <span>سراسری</span>
      <b dir="ltr">{formatCount(globalCount)} / {formatCount(MAX_GLOBAL)}</b>
      <div class="track"><div class="fill" style={`width:${Math.min(100, (globalCount / MAX_GLOBAL) * 100)}%`}></div></div>
    </div>
    <div class="budget">
      <span>هر بازیکن</span>
      <b dir="ltr">{formatCount(playerCount)} / {formatCount(MAX_PLAYER)}</b>
      <div class="track"><div class="fill teal" style={`width:${Math.min(100, (playerCount / MAX_PLAYER) * 100)}%`}></div></div>
    </div>
  </div>

  <div class="canvas-wrap">
    <div class="canvas-label">بوم واقعی ۶۴۰×۴۴۸ — بکش و جابه‌جا کن</div>
    <svg
      bind:this={svg}
      viewBox="0 0 640 448"
      class="canvas"
      onpointermove={onPointerMove}
      onpointerdown={() => (selectedOnCanvas = true)}
      role="img"
      aria-label={tr('پیش‌نمایش تکست‌دراو', 'Textdraw preview')}
    >
      <defs>
        <pattern id="tdgrid" width="32" height="32" patternUnits="userSpaceOnUse">
          <path d="M 32 0 L 0 0 0 32" fill="none" stroke="rgba(255,255,255,0.07)" stroke-width="1" />
        </pattern>
      </defs>
      <rect x="0" y="0" width="640" height="448" fill="#0b1626" />
      <rect x="0" y="0" width="640" height="448" fill="url(#tdgrid)" />
      {#if td.use_box}
        <rect
          x={td.alignment === 2 ? td.x - td.box_size_x / 2 : td.alignment === 3 ? td.x - td.box_size_x : td.x}
          y={td.y}
          width={td.box_size_x}
          height={td.box_size_y}
          fill={boxColor.color}
          fill-opacity={boxColor.opacity}
        />
      {/if}
      <text
        x={td.x}
        y={td.y + Math.max(12, td.letter_size_y * 10)}
        fill={textColor.color}
        fill-opacity={textColor.opacity}
        font-size={Math.max(10, td.letter_size_y * 10)}
        text-anchor={td.alignment === 2 ? 'middle' : td.alignment === 3 ? 'end' : 'start'}
        direction="rtl"
        style="font-family: Vazirmatn, sans-serif"
      >{td.text_fa}</text>
      <rect x={td.x - 6} y={td.y - 6} width="12" height="12" fill="#4fd1c5" opacity="0.85" />
    </svg>
  </div>

  <div class="form-grid">
    <label class="fld wide"><span>اسم</span><input bind:value={td.name_fa} /></label>
    <label class="fld wide"><span>متن</span><input bind:value={td.text_fa} /></label>
    <label class="fld"><span>X</span><input type="number" step="1" bind:value={td.x} /></label>
    <label class="fld"><span>Y</span><input type="number" step="1" bind:value={td.y} /></label>
    <label class="fld"><span>عرض کادر</span><input type="number" step="4" bind:value={td.box_size_x} /></label>
    <label class="fld"><span>ارتفاع کادر</span><input type="number" step="2" bind:value={td.box_size_y} /></label>
    <label class="fld">
      <span>چینش</span>
      <select bind:value={td.alignment}>
        <option value={1}>راست</option>
        <option value={2}>وسط</option>
        <option value={3}>چپ</option>
      </select>
    </label>
    <label class="fld">
      <span>فونت</span>
      <select bind:value={td.font}>
        <option value={0}>0</option>
        <option value={1}>1</option>
        <option value={2}>2</option>
        <option value={3}>3</option>
      </select>
    </label>
    <label class="fld"><span>اندازه حرف افقی</span><input type="number" step="0.05" bind:value={td.letter_size_x} /></label>
    <label class="fld"><span>اندازه حرف عمودی</span><input type="number" step="0.1" bind:value={td.letter_size_y} /></label>
    <label class="check"><input type="checkbox" bind:checked={td.use_box} /><span>کادر پس‌زمینه</span></label>
    <label class="check"><input type="checkbox" bind:checked={td.player_specific} /><span>مخصوص هر بازیکن</span></label>
    <label class="check"><input type="checkbox" bind:checked={td.show_on_spawn} /><span>نمایش بعد از اسپاون</span></label>
  </div>

  <div class="actions">
    <button class="save" disabled={busy} onclick={save}>{tr('ذخیرهٔ تکست‌دراو', 'Save textdraw')}</button>
    <button class="mini" onclick={() => (td = blank())}>{tr('جدید', 'New')}</button>
  </div>
  {#if toast}<p class="toast">{toast}</p>{/if}

  {#if all.length > 0}
    <div class="list">
      <strong>{tr('تکست‌دراوهای پروژه', 'Project textdraws')} ({formatCount(all.length)})</strong>
      {#each all as t (t.id)}
        <div class="row">
          <button class="row-main" onclick={() => loadTd(t)}>
            <span>{t.name_fa}</span>
            <small dir="ltr">{t.player_specific ? 'player' : 'global'} · {Math.round(t.x)},{Math.round(t.y)}</small>
          </button>
          <button class="mini danger" onclick={() => remove(t.id)}>✕</button>
        </div>
      {/each}
    </div>
  {/if}
</section>

<style>
  .td-editor { margin-top: 12px; display: grid; gap: 9px; }
  .budget-row { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .budget { padding: 7px 8px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.035); display: grid; gap: 4px; font-size: 10px; color: #9fb2c8; }
  .budget b { color: #e7f0fb; font-weight: 600; }
  .track { height: 4px; border-radius: 999px; background: rgba(255,255,255,0.08); overflow: hidden; }
  .fill { height: 100%; background: linear-gradient(90deg, #3c8ce7, #9b7be8); }
  .fill.teal { background: linear-gradient(90deg, #2fb8ad, #5fe3d8); }
  .canvas-wrap { display: grid; gap: 4px; }
  .canvas-label { font-size: 9.5px; color: #8699b0; }
  .canvas { width: 100%; aspect-ratio: 640 / 448; border-radius: 10px; border: 1px solid rgba(255,255,255,0.14); box-shadow: 0 8px 22px rgba(0,0,0,0.35); touch-action: none; cursor: grab; }
  .form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .fld { display: grid; gap: 2px; font-size: 9.5px; color: #8fa3ba; }
  .fld.wide { grid-column: span 2; }
  .fld input, .fld select { font-family: inherit; font-size: 10.5px; padding: 5px 7px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; width: 100%; }
  .check { display: flex; align-items: center; gap: 5px; font-size: 10px; color: #b8c8db; }
  .actions { display: flex; gap: 6px; }
  .save { flex: 1; font-family: inherit; font-size: 11px; font-weight: 600; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: rgba(84,220,208,0.16); color: #dcfffb; padding: 7px; cursor: pointer; }
  .mini { font-family: inherit; font-size: 10px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 7px; cursor: pointer; }
  .mini.danger { color: #ffc4bd; border-color: rgba(255,120,110,0.3); }
  .toast { margin: 0; font-size: 10.5px; color: #9be7c4; line-height: 1.7; }
  .list { display: grid; gap: 4px; font-size: 10px; color: #93a8bf; }
  .row { display: grid; grid-template-columns: 1fr auto; gap: 4px; }
  .row-main { font-family: inherit; display: flex; justify-content: space-between; gap: 6px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.035); color: #dbe7f4; padding: 5px 8px; cursor: pointer; font-size: 10.5px; text-align: right; }
  .row-main small { color: #7f93aa; }
</style>
