<script lang="ts">
  import { project } from '$lib/project.svelte';
  import { newUuid, postTransaction } from '$lib/api';
  import { formatCount } from '$lib/format';

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  type DialogItem = { text_fa: string; action: string };
  type DialogDraft = {
    id: string;
    name_fa: string;
    kind: 'list' | 'input' | 'message' | 'tablist';
    title_fa: string;
    body_fa: string;
    button_ok_fa: string;
    button_cancel_fa: string;
    items: DialogItem[];
    enabled: boolean;
  };
  type MenuDraft = { id: string; name_fa: string; title_fa: string; itemsText: string; enabled: boolean };

  const MAX_CHARS = 4096;

  let tab = $state<'dialog' | 'menu'>('dialog');
  let draft = $state<DialogDraft>(blankDialog());
  let menuDraft = $state<MenuDraft>(blankMenu());
  let toast = $state('');
  let busy = $state(false);
  let dispatch = $state('');

  function blankDialog(): DialogDraft {
    return {
      id: newUuid(),
      name_fa: 'دیالوگ جدید',
      kind: 'list',
      title_fa: 'منوی اصلی',
      body_fa: '',
      button_ok_fa: 'انتخاب',
      button_cancel_fa: 'بستن',
      items: [
        { text_fa: 'ورود به سرور', action: 'spawn' },
        { text_fa: 'راهنما', action: 'message:راهنمای سرور رو بخون' },
      ],
      enabled: true,
    };
  }

  function blankMenu(): MenuDraft {
    return {
      id: newUuid(),
      name_fa: 'منوی جدید',
      title_fa: 'منوی بازیکن',
      itemsText: 'مشخصات\nکوله‌پشتی\nخروج',
      enabled: true,
    };
  }

  let systems = $derived.by(() => {
    const raw = (project.state?.ir as { systems?: Record<string, unknown> } | undefined)?.systems;
    return (raw ?? {}) as {
      dialogs?: DialogDraft[];
      menus?: { id: string; name_fa: string; title_fa: string; items: string[]; enabled?: boolean }[];
    };
  });
  let dialogs = $derived(systems.dialogs ?? []);
  let menus = $derived(systems.menus ?? []);

  let charCount = $derived(
    draft.title_fa.length + draft.body_fa.length + draft.items.reduce((a, i) => a + i.text_fa.length + 1, 0),
  );
  let overLimit = $derived(charCount > MAX_CHARS);

  function editDialog(d: DialogDraft) {
    draft = { ...d, items: d.items.map((i) => ({ ...i })) };
    tab = 'dialog';
    toast = '';
  }

  function editMenu(m: { id: string; name_fa: string; title_fa: string; items: string[]; enabled?: boolean }) {
    menuDraft = {
      id: m.id,
      name_fa: m.name_fa,
      title_fa: m.title_fa,
      itemsText: m.items.join('\n'),
      enabled: m.enabled ?? true,
    };
    tab = 'menu';
    toast = '';
  }

  function addItem() {
    draft.items.push({ text_fa: 'گزینهٔ جدید', action: 'close' });
  }

  function removeItem(i: number) {
    draft.items.splice(i, 1);
  }

  async function loadDispatch() {
    try {
      const res = await fetch('/api/codegen/preview?target=openmp');
      const data = (await res.json()) as { ok: boolean; content?: string };
      if (!data.ok || !data.content) {
        dispatch = 'برای دیدن کد dispatch اول خطاهای پروژه رو درست کن.';
        return;
      }
      const idx = data.content.indexOf('public OnDialogResponse');
      dispatch = idx >= 0 ? data.content.slice(idx, idx + 1400) : 'هنوز دیالوگی ذخیره نشده.';
    } catch {
      dispatch = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
  }

  async function saveDialog() {
    if (overLimit) {
      toast = 'متن دیالوگ از ۴۰۹۶ کاراکتر بیشتره؛ کوتاه‌ترش کن.';
      return;
    }
    busy = true;
    toast = '';
    try {
      const res = await postTransaction({
        label_fa: `ذخیرهٔ دیالوگ «${draft.name_fa}»`,
        actor: 'human',
        commands: [{ type: 'dialog_set', dialog: { ...draft } }],
      });
      if (!res.ok) {
        toast = res.issues?.[0]?.message_fa ?? res.error ?? 'ذخیره نشد.';
        return;
      }
      project.applyResult(res);
      toast = 'دیالوگ ذخیره شد و روی Command Bus رفت؛ با Ctrl+Z قابل برگشته.';
      await loadDispatch();
    } catch (e) {
      console.error(e);
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    } finally {
      busy = false;
    }
  }

  async function saveMenu() {
    busy = true;
    toast = '';
    try {
      const items = menuDraft.itemsText
        .split('\n')
        .map((s) => s.trim())
        .filter(Boolean);
      const res = await postTransaction({
        label_fa: `ذخیرهٔ منوی «${menuDraft.name_fa}»`,
        actor: 'human',
        commands: [
          {
            type: 'menu_set',
            menu: {
              id: menuDraft.id,
              name_fa: menuDraft.name_fa,
              title_fa: menuDraft.title_fa,
              items,
              enabled: menuDraft.enabled,
            },
          },
        ],
      });
      if (!res.ok) {
        toast = res.issues?.[0]?.message_fa ?? res.error ?? 'ذخیره نشد.';
        return;
      }
      project.applyResult(res);
      toast = 'منو ذخیره شد؛ همین آیتم‌ها توی دیالوگ لیستی هم نشون داده می‌شن.';
      await loadDispatch();
    } catch (e) {
      console.error(e);
      toast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    } finally {
      busy = false;
    }
  }
</script>

<section class="builder" dir={lang === 'en' ? 'ltr' : 'rtl'}>
  <div class="builder-tabs">
    <button class={tab === 'dialog' ? 'bt active' : 'bt'} onclick={() => (tab = 'dialog')}>{tr('دیالوگ‌ساز', 'Dialog builder')}</button>
    <button class={tab === 'menu' ? 'bt active' : 'bt'} onclick={() => (tab = 'menu')}>{tr('منوساز', 'Menu builder')}</button>
  </div>

  {#if tab === 'dialog'}
    <div class="builder-grid">
      <div class="editor">
        <div class="field-row">
          <label class="fld">
            <span>اسم داخلی</span>
            <input bind:value={draft.name_fa} />
          </label>
          <label class="fld">
            <span>نوع</span>
            <select bind:value={draft.kind}>
              <option value="list">لیست (List)</option>
              <option value="tablist">تب‌لیست (Tablist)</option>
              <option value="input">ورودی (Input)</option>
              <option value="message">پیام (Message)</option>
            </select>
          </label>
        </div>
        <label class="fld">
          <span>عنوان</span>
          <input bind:value={draft.title_fa} />
        </label>
        <label class="fld">
          <span>متن</span>
          <textarea rows="3" bind:value={draft.body_fa}></textarea>
        </label>
        {#if draft.kind === 'list' || draft.kind === 'tablist'}
          <div class="items-head">
            <strong>{tr('آیتم‌های لیست', 'List items')}</strong>
            <button class="mini" onclick={addItem}>+ {tr('آیتم', 'Item')}</button>
          </div>
          {#each draft.items as item, i (i)}
            <div class="item-row">
              <input bind:value={item.text_fa} placeholder={tr('متن آیتم', 'Item text')} />
              <input bind:value={item.action} placeholder={tr('action مثل spawn یا open:uuid', 'action e.g. spawn or open:uuid')} dir="ltr" />
              <button class="mini danger" onclick={() => removeItem(i)}>✕</button>
            </div>
          {/each}
        {/if}
        <div class="field-row">
          <label class="fld">
            <span>دکمهٔ تأیید</span>
            <input bind:value={draft.button_ok_fa} />
          </label>
          <label class="fld">
            <span>دکمهٔ انصراف</span>
            <input bind:value={draft.button_cancel_fa} />
          </label>
        </div>
        <div class={overLimit ? 'char-meter over' : 'char-meter'}>
          <span>طول متن: {formatCount(charCount)} از {formatCount(MAX_CHARS)} کاراکتر</span>
          <div class="meter-track"><div class="meter-fill" style={`width:${Math.min(100, (charCount / MAX_CHARS) * 100)}%`}></div></div>
        </div>
        <div class="actions">
          <button class="save" disabled={busy || overLimit} onclick={saveDialog}>{tr('ذخیره روی IR', 'Save to IR')}</button>
          <button class="mini" onclick={() => (draft = blankDialog())}>{tr('جدید', 'New')}</button>
        </div>
      </div>

      <div class="preview">
        <span class="preview-label">پیش‌نمایش زنده</span>
        <div class="samp-dialog">
          <div class="samp-title">{draft.title_fa || 'بدون عنوان'}</div>
          <div class="samp-body">
            {#if draft.body_fa}<p>{draft.body_fa}</p>{/if}
            {#if draft.kind === 'input'}
              <div class="samp-input">رمز یا متن رو اینجا بنویس…</div>
            {:else if draft.kind === 'list' || draft.kind === 'tablist'}
              <ul>
                {#each draft.items as item (item.text_fa)}
                  <li>{item.text_fa}</li>
                {/each}
              </ul>
            {/if}
          </div>
          <div class="samp-buttons">
            <span>{draft.button_ok_fa}</span>
            <span>{draft.button_cancel_fa}</span>
          </div>
        </div>
      </div>
    </div>

    {#if dialogs.length > 0}
      <div class="saved-list">
        <strong>{tr('دیالوگ‌های ذخیره‌شده', 'Saved dialogs')}</strong>
        {#each dialogs as d (d.id)}
          <button class="saved-row" onclick={() => editDialog(d)}>
            <span>{d.name_fa}</span>
            <small dir="ltr">{d.kind === 'tablist' ? 'tablist' : d.kind}</small>
          </button>
        {/each}
      </div>
    {/if}
  {:else}
    <div class="builder-grid">
      <div class="editor">
        <div class="field-row">
          <label class="fld"><span>اسم داخلی</span><input bind:value={menuDraft.name_fa} /></label>
          <label class="fld"><span>عنوان</span><input bind:value={menuDraft.title_fa} /></label>
        </div>
        <label class="fld">
          <span>آیتم‌ها (هر خط یک گزینه)</span>
          <textarea rows="5" bind:value={menuDraft.itemsText}></textarea>
        </label>
        <div class="actions">
          <button class="save" disabled={busy} onclick={saveMenu}>{tr('ذخیرهٔ منو', 'Save menu')}</button>
          <button class="mini" onclick={() => (menuDraft = blankMenu())}>{tr('جدید', 'New')}</button>
        </div>
      </div>
      <div class="preview">
        <span class="preview-label">پیش‌نمایش منو</span>
        <div class="samp-dialog">
          <div class="samp-title">{menuDraft.title_fa}</div>
          <ul class="samp-list">
            {#each menuDraft.itemsText.split('\n').filter(Boolean) as line (line)}
              <li>{line}</li>
            {/each}
          </ul>
        </div>
      </div>
    </div>
    {#if menus.length > 0}
      <div class="saved-list">
        <strong>{tr('منوهای ذخیره‌شده', 'Saved menus')}</strong>
        {#each menus as m (m.id)}
          <button class="saved-row" onclick={() => editMenu(m)}>
            <span>{m.name_fa}</span>
            <small dir="ltr">{m.items.length} items</small>
          </button>
        {/each}
      </div>
    {/if}
  {/if}

  {#if toast}<p class="toast">{toast}</p>{/if}
  {#if dispatch}
    <details class="dispatch-box">
      <summary>{tr('کد dispatch تولیدی (open.mp)', 'Generated dispatch code (open.mp)')}</summary>
      <pre dir="ltr">{dispatch}</pre>
    </details>
  {/if}
</section>

<style>
  .builder { margin-top: 12px; display: grid; gap: 10px; }
  .builder-tabs { display: grid; grid-template-columns: 1fr 1fr; gap: 5px; }
  .bt { font-family: inherit; font-size: 11px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.09); background: rgba(255,255,255,0.04); color: #b8c8db; padding: 6px; cursor: pointer; }
  .bt.active { background: rgba(84,220,208,0.14); border-color: rgba(84,220,208,0.4); color: #e7fffc; }
  .builder-grid { display: grid; gap: 10px; }
  .editor { display: grid; gap: 7px; }
  .field-row { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .fld { display: grid; gap: 3px; font-size: 10px; color: #8fa3ba; }
  .fld input, .fld select, .fld textarea, .item-row input { font-family: inherit; font-size: 11px; padding: 6px 8px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #eef4fb; width: 100%; }
  .fld textarea { resize: vertical; }
  .items-head { display: flex; justify-content: space-between; align-items: center; font-size: 10.5px; color: #cfdcea; }
  .item-row { display: grid; grid-template-columns: 1fr 1fr auto; gap: 5px; }
  .mini { font-family: inherit; font-size: 10px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.12); background: rgba(255,255,255,0.05); color: #d8e4f2; padding: 4px 7px; cursor: pointer; }
  .mini.danger { color: #ffc4bd; border-color: rgba(255,120,110,0.3); }
  .char-meter { font-size: 10px; color: #9db0c6; display: grid; gap: 3px; }
  .char-meter.over { color: #ffc4bd; }
  .meter-track { height: 4px; background: rgba(255,255,255,0.07); border-radius: 999px; overflow: hidden; }
  .meter-fill { height: 100%; background: linear-gradient(90deg, #2fb8ad, #3c8ce7); }
  .actions { display: flex; gap: 6px; }
  .save { flex: 1; font-family: inherit; font-size: 11px; font-weight: 600; border-radius: 9px; border: 1px solid rgba(84,220,208,0.4); background: rgba(84,220,208,0.16); color: #dcfffb; padding: 7px; cursor: pointer; }
  .save:disabled { opacity: 0.45; cursor: not-allowed; }
  .preview { display: grid; gap: 5px; }
  .preview-label { font-size: 10px; color: #8fa3ba; }
  .samp-dialog { border-radius: 12px; border: 1px solid rgba(255,255,255,0.16); background: linear-gradient(180deg, rgba(19,31,49,0.96), rgba(8,13,21,0.96)); overflow: hidden; font-size: 11px; color: #e8f1fb; box-shadow: 0 10px 26px rgba(0,0,0,0.35); }
  .samp-title { background: rgba(60,140,231,0.22); padding: 7px 10px; font-weight: 700; font-size: 11.5px; border-bottom: 1px solid rgba(255,255,255,0.09); }
  .samp-body { padding: 9px 10px; line-height: 1.8; min-height: 62px; }
  .samp-body p { margin: 0 0 6px; color: #c5d5e7; }
  .samp-body ul, .samp-list { margin: 0; padding: 0; list-style: none; display: grid; gap: 3px; }
  .samp-body li, .samp-list li { padding: 4px 7px; border-radius: 6px; background: rgba(255,255,255,0.05); }
  .samp-list { padding: 9px 10px; }
  .samp-input { padding: 6px 8px; border-radius: 7px; border: 1px dashed rgba(255,255,255,0.22); color: #8398af; }
  .samp-buttons { display: flex; gap: 6px; padding: 7px 10px; background: rgba(0,0,0,0.25); }
  .samp-buttons span { flex: 1; text-align: center; padding: 4px; border-radius: 6px; background: rgba(84,220,208,0.16); color: #d8fffb; }
  .saved-list { display: grid; gap: 4px; font-size: 10px; color: #93a8bf; }
  .saved-row { font-family: inherit; display: flex; justify-content: space-between; gap: 6px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.08); background: rgba(255,255,255,0.035); color: #dbe7f4; padding: 5px 8px; cursor: pointer; font-size: 10.5px; }
  .saved-row small { color: #7f93aa; }
  .toast { margin: 0; font-size: 10.5px; color: #9be7c4; line-height: 1.7; }
  .dispatch-box { font-size: 10px; color: #a9bbcf; }
  .dispatch-box summary { cursor: pointer; }
  .dispatch-box pre { margin: 6px 0 0; max-height: 180px; overflow: auto; padding: 8px; border-radius: 9px; background: rgba(3,7,12,0.75); border: 1px solid rgba(255,255,255,0.08); font-size: 9.5px; line-height: 1.6; }
</style>
