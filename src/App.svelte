<script lang="ts">
  import { onMount } from 'svelte';
  import MapView from './components/MapView.svelte';
  import DialogBuilder from './components/DialogBuilder.svelte';
  import TextdrawEditor from './components/TextdrawEditor.svelte';
  import CodeEditor from './components/CodeEditor.svelte';
  import SystemsPanel from './components/SystemsPanel.svelte';
  import ExportTools from './components/ExportTools.svelte';
  import LogicBuilder from './components/LogicBuilder.svelte';
  import AiPanel from './components/AiPanel.svelte';
  import { project } from './lib/project.svelte';
  import { formatCount } from './lib/format';
  import { applyTemplate, newUuid, postTransaction, runBootTest, runExport, type BootReport, type ExportResult } from './lib/api';
  import { messages, type Lang } from './lib/i18n';

  type AreaId = 'scene' | 'systems' | 'build' | 'export' | 'ai' | 'help';
  let lang = $state<Lang>('fa');
  let theme = $state<'dark' | 'light'>('dark');
  let t = $derived(messages[lang]);
  let dir: 'rtl' | 'ltr' = $derived(lang === 'fa' ? 'rtl' : 'ltr');
  let themeLabel = $derived(theme === 'dark' ? t.themeToLight : t.themeToDark);

  function toggleTheme() {
    theme = theme === 'dark' ? 'light' : 'dark';
    try {
      localStorage.setItem('sanforge-theme', theme);
    } catch {
      /* storage unavailable */
    }
    document.documentElement.dataset.theme = theme;
  }
  function skipToMap(ev: Event) {
    ev.preventDefault();
    const canvas = document.getElementById('viewport');
    if (canvas) {
      canvas.setAttribute('tabindex', '-1');
      (canvas as HTMLElement).focus();
    }
  }

  const areas: { id: AreaId; label: string; icon: string; key: string }[] = [
    { id: 'scene', label: 'صحنه', icon: '◈', key: '۱' },
    { id: 'systems', label: 'سیستم‌ها', icon: '▦', key: '۲' },
    { id: 'build', label: 'ساخت', icon: '⚙', key: '۳' },
    { id: 'export', label: 'خروجی و تست', icon: '⇪', key: '۴' },
    { id: 'ai', label: 'چت و ساخت', icon: '◈', key: '۵' },
    { id: 'help', label: 'راهنما', icon: '؟', key: '۶' },
  ];

  const systemCards = [
    { icon: '💼', title: 'شغل‌ها', note: 'شیفت، حقوق و رنک' },
    { icon: '🛡️', title: 'دسته‌ها', note: 'پلیس، اورژانس، ارتش' },
    { icon: '🏪', title: 'فروشگاه و اقتصاد', note: 'قیمت، موجودی، بانک' },
    { icon: '🏠', title: 'خانه و ملک', note: 'اجاره، خرید، اینتریور' },
    { icon: '💬', title: 'دیالوگ و منو', note: 'فرم زنده با پیش‌نمایش' },
    { icon: '🗺️', title: 'مأموریت و رویداد', note: 'تایم‌لاین روی نقشه' },
  ];

  const buildCards = [
    { icon: '✍️', title: 'جمله‌ساز', note: 'قانون‌ها رو فارسی بنویس' },
    { icon: '🧩', title: 'بلوک‌ها', note: 'منطق رو وصل کن' },
    { icon: '⌨️', title: 'کد مستقیم', note: 'CodeMirror فقط وقت نیاز' },
    { icon: '📦', title: 'قالب‌ها', note: 'سیستم آمادهٔ قابل‌تغییر' },
  ];

  let activeArea = $state<AreaId>('scene');
  let drawerOpen = $state(false);
  let creatorOpen = $state(false);
  let exportBusy = $state(false);
  let exportResult = $state<ExportResult | null>(null);
  let exportError = $state('');
  let exportFile = $state('');
  let exportTarget = $state<'openmp' | 'classic'>('openmp');
  let bootBusy = $state(false);
  let bootResult = $state<BootReport | null>(null);
  let bootError = $state('');
  let sceneToast = $state('');
  let sceneBusy = $state(false);
  let buildTab = $state<'dialog' | 'textdraw' | 'logic' | 'code'>('dialog');
  let templateToast = $state('');
  let templateBusy = $state(false);

  async function applyStarter(id: string, label: string) {
    templateBusy = true;
    templateToast = '';
    try {
      const res = await applyTemplate(id);
      if (!res.ok) {
        templateToast = res.issues?.[0]?.message_fa ?? res.error ?? 'اعمال قالب انجام نشد.';
        return;
      }
      project.applyResult(res);
      templateToast = `قالب «${label}» اعمال شد؛ با Ctrl+Z هم قابل برگشته.`;
    } catch (e) {
      console.error(e);
      templateToast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    } finally {
      templateBusy = false;
    }
  }

  type LayerView = {
    id: string;
    name_fa: string;
    color: number;
    visible: boolean;
    locked: boolean;
    stream_distance: number;
    stream_rate: number;
  };

  let systems = $derived.by(() => {
    const raw = (project.state?.ir as { systems?: Record<string, unknown> } | undefined)?.systems;
    return (raw ?? {}) as {
      layers?: LayerView[];
      textdraws?: { player_specific?: boolean; enabled?: boolean }[];
      shops?: unknown[];
      jobs?: unknown[];
      factions?: unknown[];
      dialogs?: unknown[];
      accounts?: { enabled?: boolean; max_characters?: number; password_min_len?: number; spawn_selection?: boolean };
      admin?: { enabled?: boolean; owner_level?: number };
    };
  });
  let layers = $derived.by(() => systems.layers ?? []);
  let nodesList = $derived.by(() => Object.values(project.state?.ir.nodes ?? {}));
  let budget = $derived.by(() => {
    const nodes = nodesList;
    const countType = (t: string) => nodes.filter((n) => (n.node as { type?: string }).type === t).length;
    const tds = systems.textdraws ?? [];
    return {
      objects: countType('object'),
      vehicles: countType('vehicle'),
      classes: countType('spawn'),
      zones: countType('zone'),
      checkpoints: countType('checkpoint') + countType('race_checkpoint'),
      pickups: countType('pickup'),
      interiors: countType('interior'),
      globalTd: tds.filter((t) => t.enabled !== false && !t.player_specific).length,
      playerTd: tds.filter((t) => t.enabled !== false && t.player_specific).length,
      jobs: (systems.jobs ?? []).length,
      factions: (systems.factions ?? []).length,
      shops: (systems.shops ?? []).length,
      dialogs: (systems.dialogs ?? []).length,
    };
  });
  let budgetBars = $derived.by(() => {
    const raw = [
      { label: t.sceneSites, value: budget.objects, limit: 1000 },
      { label: lang === 'en' ? 'Vehicles' : 'ماشین', value: budget.vehicles, limit: 2000 },
      { label: lang === 'en' ? 'Spawn classes' : 'کلاس اسپاون', value: budget.classes, limit: 320 },
      { label: lang === 'en' ? 'Global textdraws' : 'تکست‌دراو سراسری', value: budget.globalTd, limit: 2048 },
      { label: lang === 'en' ? 'Per-player textdraws' : 'تکست‌دراو هر بازیکن', value: budget.playerTd, limit: 256 },
    ];
    return raw.map((bar) => ({ ...bar, pct: Math.min(100, Math.round((bar.value / bar.limit) * 100)) }));
  });
  let streamerSuggested = $derived(budget.objects > 800);

  async function sceneTx(label_fa: string, commands: unknown[]) {
    sceneBusy = true;
    try {
      const res = await postTransaction({ label_fa, actor: 'human', commands });
      if (!res.ok) {
        sceneToast = res.issues?.[0]?.message_fa ?? res.error ?? 'انجام نشد.';
        return;
      }
      project.applyResult(res);
      sceneToast = label_fa + ' انجام شد.';
    } catch (e) {
      console.error(e);
      sceneToast = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    } finally {
      sceneBusy = false;
    }
  }

  async function addLayer() {
    const palette = [0x4fd1c5, 0xf6c453, 0x3c8ce7, 0xe58b5b, 0x9b7be8];
    const id = newUuid();
    await sceneTx('ساختن لایهٔ جدید', [
      {
        type: 'layer_set',
        layer: {
          id,
          name_fa: `لایهٔ ${layers.length + 1}`,
          color: palette[layers.length % palette.length],
          visible: true,
          locked: false,
          stream_distance: 250,
          stream_rate: 1000,
        },
      },
    ]);
  }

  async function toggleLayer(layer: LayerView) {
    await sceneTx(layer.visible ? `مخفی‌کردن «${layer.name_fa}»` : `نمایش «${layer.name_fa}»`, [
      { type: 'layer_set', layer: { ...layer, visible: !layer.visible } },
    ]);
  }

  async function deleteLayer(layer: LayerView) {
    await sceneTx(`حذف «${layer.name_fa}»`, [{ type: 'layer_delete', id: layer.id }]);
  }

  async function addWorldNode(kind: string) {
    const id = newUuid();
    const n = nodesList.length;
    const x = 1480 + ((n % 5) - 2) * 38;
    const y = -1680 + ((Math.floor(n / 5) % 4) - 1) * 38;
    let entry: Record<string, unknown>;
    let label = '';
    if (kind === 'gang_zone' || kind === 'safe_zone') {
      entry = {
        id,
        name: kind === 'gang_zone' ? 'قلمرو گنگ' : 'ناحیهٔ امن',
        node: {
          type: 'zone',
          zone_kind: kind === 'gang_zone' ? 'gang' : 'safe',
          min_x: x - 60,
          min_y: y - 45,
          max_x: x + 60,
          max_y: y + 45,
          label: kind === 'gang_zone' ? 'قلمرو گنگ' : 'ناحیهٔ امن',
          owner_faction: null,
        },
      };
      label = kind === 'gang_zone' ? 'ساختن قلمرو گنگ' : 'ساختن ناحیهٔ امن';
    } else if (kind === 'checkpoint') {
      entry = { id, name: 'چک‌پوینت', node: { type: 'checkpoint', pos: { x, y, z: 20 }, radius: 4 } };
      label = 'گذاشتن چک‌پوینت';
    } else if (kind === 'pickup') {
      entry = { id, name: 'پیکاپ', node: { type: 'pickup', kind: 1240, pos: { x, y, z: 20 }, respawn_ms: 30000 } };
      label = 'گذاشتن پیکاپ';
    } else if (kind === 'label') {
      entry = {
        id,
        name: 'لیبل سه‌بعدی',
        node: { type: 'text_label_3d', text: 'ورود آزاد', pos: { x, y, z: 24 }, color: 0xffffffff, distance: 40 },
      };
      label = 'گذاشتن لیبل سه‌بعدی';
    } else if (kind === 'enter_exit') {
      entry = {
        id,
        name: 'ورودی ساختمان',
        node: {
          type: 'enter_exit',
          pos: { x, y, z: 20 },
          exit: { x: x + 6, y: y + 4, z: 20 },
          interior: 1,
          label: 'ورودی ساختمان',
        },
      };
      label = 'ساختن ورودی/خروجی';
    } else if (kind === 'interior') {
      entry = {
        id,
        name: 'اینتریور سفارشی',
        node: { type: 'interior', interior_id: 1, pos: { x, y, z: 20 }, width: 14, depth: 12, height: 4 },
      };
      label = 'ساختن اینتریور';
    } else {
      return;
    }
    await sceneTx(label, [{ type: 'create_node', entry }]);
  }

  let exportSelected = $derived.by(() => {
    const files = exportResult?.files ?? [];
    if (files.length === 0) return null;
    return files.find((f) => f.path === exportFile) ?? files.find((f) => f.path.endsWith('.pwn')) ?? files[0];
  });

  async function doExport(target: 'openmp' | 'classic') {
    exportTarget = target;
    exportBusy = true;
    exportError = '';
    bootResult = null;
    bootError = '';
    try {
      const res = await runExport(target);
      if (!res.ok) {
        exportResult = res;
        exportError = res.issues?.[0]?.message_fa ?? res.error ?? 'خروجی ساخته نشد.';
      } else {
        exportResult = res;
        exportFile = res.files?.find((f) => f.path.endsWith('.pwn'))?.path ?? res.files?.[0]?.path ?? '';
      }
    } catch (e) {
      console.error(e);
      exportError = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
    exportBusy = false;
  }

  async function doBootTest() {
    bootBusy = true;
    bootError = '';
    bootResult = null;
    try {
      const res = await runBootTest(exportTarget);
      bootResult = res;
    } catch (e) {
      console.error(e);
      bootError = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    }
    bootBusy = false;
  }

  let drawer = $derived(
    activeArea === 'scene'
      ? { title: t.titles.scene, sub: t.titles.sceneSub }
      : activeArea === 'systems'
        ? { title: t.titles.systems, sub: t.titles.systemsSub }
        : activeArea === 'build'
          ? { title: t.titles.build, sub: t.titles.buildSub }
          : activeArea === 'ai'
            ? { title: t.titles.ai, sub: t.titles.aiSub }
            : activeArea === 'help'
              ? { title: t.titles.help, sub: t.titles.helpSub }
              : { title: t.titles.export, sub: t.titles.exportSub },
  );

  function selectArea(id: AreaId) {
    if (activeArea === id && drawerOpen) {
      drawerOpen = false;
      if (id !== 'scene') activeArea = 'scene';
      return;
    }
    activeArea = id;
    drawerOpen = true;
  }

  function closeDrawer() {
    drawerOpen = false;
    activeArea = 'scene';
  }

  function onKeydown(ev: KeyboardEvent) {
    const target = ev.target as HTMLElement | null;
    if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable)) return;
    if (ev.key === 'Escape') {
      if (creatorOpen) creatorOpen = false;
      else if (drawerOpen) closeDrawer();
      return;
    }
    if (ev.altKey || ev.ctrlKey || ev.metaKey) return;
    if (ev.key === '1') selectArea('scene');
    else if (ev.key === '2') selectArea('systems');
    else if (ev.key === '3') selectArea('build');
    else if (ev.key === '4') selectArea('export');
    else if (ev.key === '5') selectArea('ai');
    else if (ev.key === '6') selectArea('help');
  }

  onMount(() => {
    try {
      const saved = localStorage.getItem('sanforge-theme');
      if (saved === 'light' || saved === 'dark') theme = saved;
    } catch {
      /* ignore */
    }
    document.documentElement.dataset.theme = theme;
    project.refresh();
    window.addEventListener('keydown', onKeydown);
    return () => window.removeEventListener('keydown', onKeydown);
  });
</script>

<div class="shell" dir={dir} lang={lang} data-theme={theme}>
  <a class="skip-link" href="#viewport" onclick={skipToMap}>{t.skipMap}</a>
  <header class="topbar">
    <div class="brand">
      <span class="logo" aria-hidden="true">◆</span>
      <span class="name">SanForge</span>
      {#if project.state}
        <span class="project">{project.state.ir.project.name || t.projectUntitled}</span>
      {:else}
        <span class="skeleton sk-project project-loading" role="status" aria-label={t.loadingProject}></span>
      {/if}
    </div>
    <div class="toolbar">
      <button
        class="tool"
        title={project.state?.undo_label_fa ? `${t.undo}: ${project.state.undo_label_fa} (Ctrl+Z)` : `${t.undo} (Ctrl+Z)`}
        aria-label={t.undo}
        disabled={!project.canUndo}
        onclick={() => project.undo()}
      >↩ {t.undo}</button>
      <button
        class="tool"
        title={project.state?.redo_label_fa ? `${t.redo}: ${project.state.redo_label_fa} (Ctrl+Shift+Z)` : `${t.redo} (Ctrl+Shift+Z)`}
        aria-label={t.redo}
        disabled={!project.canRedo}
        onclick={() => project.redo()}
      >↪ {t.redo}</button>
      <span class="status ok" role="status" aria-live="polite" title={t.statusTitle}>
        <i></i>
        {project.connectionError || t.ready}
      </span>
      <button class="primary" onclick={() => selectArea('export')}>{t.export}</button>
      <button class="tool theme-toggle" onclick={toggleTheme} aria-label={`${t.themeToggle}: ${themeLabel}`} aria-pressed={theme === 'light'} title={themeLabel}>
        {theme === 'dark' ? '☀' : '☾'}
      </button>
      <button class="tool lang-toggle" onclick={() => (lang = lang === 'fa' ? 'en' : 'fa')} aria-label={t.languageToggle} aria-pressed={lang === 'en'}>{lang === 'fa' ? 'EN' : 'فا'}</button>
    </div>
    <div class="creator-wrap">
      <button
        class="creator"
        onclick={() => (creatorOpen = !creatorOpen)}
        title={t.creatorAbout}
        aria-label={t.creatorAbout}
        aria-expanded={creatorOpen}
      >
        <span class="creator-dot"></span>
        <span>{t.creator}</span>
      </button>
      {#if creatorOpen}
        <div class="creator-card" dir={dir}>
          <strong>SanForge</strong>
          <p>{t.creatorDesc}</p>
          <span>{t.creatorBy}</span>
          <span dir="ltr">{t.creatorMapData}</span>
          <span class="unsigned-mini" dir="ltr">{t.creatorUnsigned}</span>
        </div>
      {/if}
    </div>
  </header>

  <main class="stage">
    <MapView {lang} />

    {#if drawerOpen && drawer}
      <aside class="drawer" dir={dir} aria-label={drawer.title}>
        <div class="drawer-head">
          <div>
            <h2>{drawer.title}</h2>
            <p class="drawer-sub">{drawer.sub}</p>
          </div>
          <button class="close" onclick={closeDrawer} aria-label={t.close}>✕</button>
        </div>

        {#key activeArea}
        <div class="pane-enter drawer-pane">
        {#if activeArea === 'scene'}
          <div class="scene-section">
            <div class="section-title">
              <strong>{t.sceneTitle}</strong>
              {#if streamerSuggested}
                <span class="warn-tag">{t.sceneStreamer}</span>
              {:else}
                <span class="ok-tag">{t.sceneNormal}</span>
              {/if}
            </div>
            <div class="budget-grid">
              {#each budgetBars as bar (bar.label)}
                <div class="budget-row">
                  <div class="budget-head">
                    <span>{bar.label}</span>
                    <b dir="ltr">{formatCount(bar.value)} / {formatCount(bar.limit)}</b>
                  </div>
                  <div class="budget-track"><div class={bar.pct > 85 ? 'budget-fill danger' : 'budget-fill'} style={`width:${bar.pct}%`}></div></div>
                </div>
              {/each}
            </div>
            <p class="drawer-note">
              {t.sceneSites}: {formatCount(budget.objects)} • {t.sceneZones}: {formatCount(budget.zones)} • {t.sceneCheckpoints}: {formatCount(budget.checkpoints)} •
              {t.scenePickups}: {formatCount(budget.pickups)} • {t.sceneInteriors}: {formatCount(budget.interiors)}
            </p>
            <div class="quick-grid">
              <button class="action-btn" disabled={sceneBusy} onclick={() => addWorldNode('gang_zone')}>قلمرو گنگ</button>
              <button class="action-btn" disabled={sceneBusy} onclick={() => addWorldNode('safe_zone')}>ناحیهٔ امن</button>
              <button class="action-btn" disabled={sceneBusy} onclick={() => addWorldNode('checkpoint')}>چک‌پوینت</button>
              <button class="action-btn" disabled={sceneBusy} onclick={() => addWorldNode('pickup')}>پیکاپ</button>
              <button class="action-btn" disabled={sceneBusy} onclick={() => addWorldNode('label')}>لیبل ۳بعدی</button>
              <button class="action-btn" disabled={sceneBusy} onclick={() => addWorldNode('enter_exit')}>ورودی/خروجی</button>
              <button class="action-btn" disabled={sceneBusy} onclick={() => addWorldNode('interior')}>اینتریور</button>
            </div>
          </div>
          <div class="scene-section">
            <div class="section-title">
              <strong>لایه‌ها</strong>
              <button class="mini-add" disabled={sceneBusy} onclick={addLayer}>+ لایه</button>
            </div>
            {#if layers.length === 0}
              <p class="drawer-note">هنوز لایه‌ای نساختی؛ با دکمهٔ «+ لایه» یک لایه بساز تا آبجکت‌ها رو دسته‌بندی کنی.</p>
            {:else}
              <ul class="layer-list">
                {#each layers as layer (layer.id)}
                  <li class={layer.visible ? 'layer-row' : 'layer-row off'}>
                    <span class="layer-swatch" style={`background:#${layer.color.toString(16).padStart(6, '0')}`}></span>
                    <span class="layer-name">{layer.name_fa}</span>
                    <span class="layer-meta" dir="ltr">{Math.round(layer.stream_distance)}m</span>
                    <button class="mini-btn" onclick={() => toggleLayer(layer)} title={lang === 'en' ? 'Show/hide' : 'نمایش/مخفی'}>
                      {layer.visible ? 'نمایش' : 'مخفی'}
                    </button>
                    <button class="mini-btn danger" onclick={() => deleteLayer(layer)} title={lang === 'en' ? 'Delete' : 'حذف'}>✕</button>
                  </li>
                {/each}
              </ul>
            {/if}
            {#if sceneToast}<p class="scene-toast">{sceneToast}</p>{/if}
          </div>
        {:else if activeArea === 'systems'}
          <SystemsPanel {lang} />
        {:else if activeArea === 'build'}
          <div class="build-tabs four">
            <button class={buildTab === 'dialog' ? 'btab active' : 'btab'} onclick={() => (buildTab = 'dialog')}>{lang === 'en' ? 'Dialogs' : 'دیالوگ'}</button>
            <button class={buildTab === 'textdraw' ? 'btab active' : 'btab'} onclick={() => (buildTab = 'textdraw')}>{lang === 'en' ? 'Textdraw' : 'تکست‌دراو'}</button>
            <button class={buildTab === 'logic' ? 'btab active' : 'btab'} onclick={() => (buildTab = 'logic')}>{lang === 'en' ? 'Logic' : 'منطق'}</button>
            <button class={buildTab === 'code' ? 'btab active' : 'btab'} onclick={() => (buildTab = 'code')}>{lang === 'en' ? 'Code' : 'کد'}</button>
          </div>
          {#if buildTab === 'dialog'}
            <DialogBuilder {lang} />
          {:else if buildTab === 'textdraw'}
            <TextdrawEditor {lang} />
          {:else if buildTab === 'logic'}
            <LogicBuilder {lang} />
          {:else}
            <CodeEditor {lang} />
          {/if}
          <div class="card-grid">
            {#each buildCards as card (card.title)}
              <div class="panel-card soon">
                <span class="card-icon" aria-hidden="true">{card.icon}</span>
                <strong>{card.title}</strong>
                <small>{card.note}</small>
                <span class="soon-badge">مرحله‌های بعد</span>
              </div>
            {/each}
          </div>
          <p class="drawer-note">دیالوگ و منو همین الان زنده ساخته می‌شن؛ بقیهٔ روش‌های ساخت مرحله‌به‌مرحله اضافه می‌شن.</p>
        {:else if activeArea === 'ai'}
          <AiPanel {lang} />
        {:else if activeArea === 'help'}
          {#await import('./components/HelpPanel.svelte') then { default: Help }}
            <Help {lang} />
          {/await}
        {:else if activeArea === 'export'}
          <ExportTools {lang} />
          {#await import('./components/OpenMpParity.svelte') then { default: Parity }}
            <Parity {lang} />
          {/await}
          {#await import('./components/CompatMatrix.svelte') then { default: Compat }}
            <Compat {lang} />
          {/await}
          {#await import('./components/CodegenQuality.svelte') then { default: Quality }}
            <Quality {lang} />
          {/await}
          <div class="target-cards">
            <div class="target-card primary-target">
              <div class="target-head">
                <strong>open.mp</strong>
                <span class="tag">{lang === 'en' ? 'Primary target' : 'هدف اصلی'}</span>
              </div>
              <p>{lang === 'en' ? 'v1.6.7.3218 • modern full gamemode' : 'نسخهٔ ۱.۶.۷.۳۲۱۸ • گیم‌مود مدرن و کامل'}</p>
            </div>
            <div class="target-card">
              <div class="target-head">
                <strong>{lang === 'en' ? 'SA-MP classic' : 'SA-MP کلاسیک'}</strong>
                <span class="tag soft">{lang === 'en' ? 'Compatibility' : 'سازگاری'}</span>
              </div>
              <p>{lang === 'en' ? 'Compatibility layer; warnings are shown before export.' : 'لایهٔ سازگاری؛ هشدارها قبل از خروجی نشون داده می‌شن.'}</p>
            </div>
          </div>
          <div class="drawer-preview">
            <div class="preview-row"><span>{lang === 'en' ? 'Default database' : 'دیتابیس پیش‌فرض'}</span><b>SQLite</b></div>
            <div class="preview-row"><span>{lang === 'en' ? 'Scene items' : 'آیتم‌های صحنه'}</span><b>{formatCount(Object.keys(project.state?.ir.nodes ?? {}).length)}</b></div>
            <div class="preview-row"><span>{lang === 'en' ? 'Validation' : 'اعتبارسنجی'}</span><b class="good">{lang === 'en' ? 'Runs before export' : 'قبل از خروجی اجرا می‌شه'}</b></div>
          </div>
          <div class="export-actions">
            <button class="action-btn primary" disabled={exportBusy} onclick={() => doExport('openmp')}>
              {exportBusy ? (lang === 'en' ? 'Building…' : 'داره می‌سازه…') : (lang === 'en' ? 'Export open.mp' : 'خروجی open.mp')}
            </button>
            <button class="action-btn" disabled={exportBusy} onclick={() => doExport('classic')}>{lang === 'en' ? 'Export classic' : 'خروجی کلاسیک'}</button>
          </div>
          <button class="action-btn wide" disabled={bootBusy} onclick={doBootTest}>
            {bootBusy
              ? (lang === 'en' ? 'Starting test server…' : 'داره سرور تست رو بالا میاره…')
              : (lang === 'en'
                  ? `Boot test ${exportTarget === 'classic' ? 'SA-MP classic' : 'open.mp'} server`
                  : `تست بوت سرور ${exportTarget === 'classic' ? 'SA-MP کلاسیک' : 'open.mp'}`)}
          </button>
          {#if bootError}
            <p class="export-error" role="alert">{bootError}</p>
          {/if}
          {#if bootResult}
            <div class={bootResult.ok ? 'boot-result ok' : 'boot-result fail'}>
              <div class="boot-head">
                <strong>{bootResult.ok ? (lang === 'en' ? 'Boot test passed ✓' : 'تست بوت رد شد ✓') : (lang === 'en' ? 'Boot test failed' : 'تست بوت رد نشد')}</strong>
                <span dir="ltr">{formatCount(bootResult.duration_ms)} ms</span>
              </div>
              <p class="boot-msg">{bootResult.message_fa}</p>
              <div class="boot-checks">
                <span class={bootResult.compile_ok ? 'check ok' : 'check fail'}>
                  {lang === 'en' ? 'Compile' : 'کامپایل'} {bootResult.compile_ok ? (lang === 'en' ? 'clean' : 'تمیز') : (lang === 'en' ? 'failed' : 'ناموفق')}
                </span>
                <span class={bootResult.boot_ok ? 'check ok' : 'check fail'}>
                  {lang === 'en' ? 'Server boot' : 'بوت سرور'} {bootResult.boot_ok ? (lang === 'en' ? 'ok' : 'موفق') : (lang === 'en' ? 'failed' : 'ناموفق')}
                </span>
                <span class="check" dir="ltr">
                  {bootResult.versions.openMp ? `open.mp ${bootResult.versions.openMp}` : ''}
                  {bootResult.versions.classicServer && bootResult.target === 'classic' ? `SA-MP ${bootResult.versions.classicServer}` : ''}
                  {bootResult.versions.pawncc ? ` • pawncc ${bootResult.versions.pawncc}` : ''}
                </span>
              </div>
              {#if bootResult.compile_warnings.length > 0}
                <pre class="code-preview log" dir="ltr">{bootResult.compile_warnings.join('\n')}</pre>
              {/if}
              {#if bootResult.log_excerpt.length > 0}
                <pre class="code-preview log" dir="ltr">{bootResult.log_excerpt.join('\n')}</pre>
              {/if}
            </div>
          {/if}
          {#if exportError}
            <p class="export-error" role="alert">{exportError}</p>
          {/if}
          {#if exportResult?.ok && exportResult.files}
            <div class="export-result">
              <div class="export-result-head">
                <span>{formatCount(exportResult.files.length)} {lang === 'en' ? 'files' : 'فایل'}</span>
                <span class="tag">{exportResult.target === 'classic' ? (lang === 'en' ? 'SA-MP classic' : 'SA-MP کلاسیک') : 'open.mp'}</span>
                <span dir="ltr">{exportResult.gamemode}.pwn</span>
              </div>
              {#if (exportResult.manifest?.warnings as string[] | undefined)?.length}
                <ul class="export-warnings">
                  {#each exportResult.manifest?.warnings as string[] as w}
                    <li>{w}</li>
                  {/each}
                </ul>
              {/if}
              <div class="file-tabs">
                {#each exportResult.files as file (file.path)}
                  <button
                    class={exportSelected?.path === file.path ? 'file-tab active' : 'file-tab'}
                    onclick={() => (exportFile = file.path)}
                    title={file.path}
                    dir="ltr"
                  >{file.path}</button>
                {/each}
              </div>
              {#if exportSelected}
                <pre class="code-preview" dir="ltr">{exportSelected.content.slice(0, 4000)}</pre>
              {/if}
            </div>
          {/if}
          <p class="drawer-note">{lang === 'en' ? 'Export is always validated first; real boot test is available in the Export panel.' : 'خروجی همیشه قبلش اعتبارسنجی می‌شه؛ تست بوت واقعی از مرحلهٔ ۰۸ فعال می‌شه.'}</p>
        {/if}
        </div>
        {/key}
      </aside>
    {/if}
  </main>

  <nav class="sidebar" aria-label={t.navLabel}>
    {#each areas as area (area.id)}
      <button
        class={activeArea === area.id ? 'area active' : 'area'}
        onclick={() => selectArea(area.id)}
        title={`${t.areas[area.id]} (${t.areaKeys[area.id]})`}
        aria-label={t.areas[area.id]}
        aria-keyshortcuts={t.areaKeys[area.id]}
        aria-current={activeArea === area.id ? 'page' : undefined}
      >
        <span class="area-icon" aria-hidden="true">{area.icon}</span>
        <span class="area-label">{t.areas[area.id]}</span>
      </button>
    {/each}
  </nav>
</div>

<style>
  .skip-link {
    position: absolute;
    top: -46px;
    inset-inline-start: 12px;
    z-index: 40;
    padding: 7px 12px;
    border-radius: 9px;
    background: #4fd1c5;
    color: #04201e;
    font-size: 11px;
    font-weight: 700;
    text-decoration: none;
    transition: top 160ms ease;
  }
  .skip-link:focus { top: 6px; outline: 2px solid #04201e; outline-offset: 2px; }
  .theme-toggle { min-width: 30px; font-size: 12px; }
  .shell {
    position: fixed;
    inset: 0;
    display: grid;
    grid-template-rows: 40px 1fr;
    grid-template-columns: 1fr 56px;
    grid-template-areas:
      'top top'
      'stage side';
  }
  .topbar {
    grid-area: top;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 11px;
    background: rgba(9, 14, 23, 0.9);
    border-bottom: 1px solid rgba(255, 255, 255, 0.07);
    backdrop-filter: blur(16px);
    z-index: 10;
    min-width: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 7px;
    flex-shrink: 0;
  }
  .logo {
    color: #4fd1c5;
    font-size: 17px;
  }
  .name {
    font-weight: 700;
    letter-spacing: 0.02em;
    font-family: 'Inter', 'Vazirmatn', system-ui, sans-serif;
    direction: ltr;
    font-size: 14px;
  }
  .project {
    color: #8b95a7;
    font-size: 11.5px;
    padding-inline-start: 9px;
    border-inline-start: 1px solid rgba(255, 255, 255, 0.1);
    white-space: nowrap;
    max-width: 190px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .project-loading {
    margin-inline-start: 9px;
  }
  .toolbar {
    margin-inline-start: auto;
    display: flex;
    align-items: center;
    gap: 7px;
    min-width: 0;
  }
  .tool,
  .primary {
    font-family: inherit;
    font-size: 11.5px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.04);
    color: #dfe6f2;
    padding: 5px 9px;
    cursor: pointer;
    white-space: nowrap;
    transition: transform 160ms ease, background 160ms ease, border-color 160ms ease;
  }
  .tool:hover:not(:disabled) {
    background: rgba(79, 209, 197, 0.12);
    border-color: rgba(79, 209, 197, 0.35);
    transform: translateY(-1px);
  }
  .tool:disabled {
    opacity: 0.42;
    cursor: default;
  }
  .primary {
    background: linear-gradient(135deg, #2fb8ad, #3c8ce7);
    border-color: transparent;
    color: #06121a;
    font-weight: 700;
  }
  .primary:hover {
    transform: translateY(-1px);
    filter: brightness(1.06);
  }
  .status {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11.5px;
    color: #9be7c4;
    padding: 0 3px;
    white-space: nowrap;
  }
  .status i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #34d399;
    box-shadow: 0 0 10px #34d399;
    animation: pulse 2.4s ease-in-out infinite;
  }
  .creator-wrap {
    position: relative;
    flex-shrink: 0;
  }
  .creator {
    font-family: inherit;
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: #7f8aa0;
    background: transparent;
    border: none;
    border-inline-start: 1px solid rgba(255, 255, 255, 0.08);
    padding-inline-start: 11px;
    padding-block: 5px;
    cursor: pointer;
    white-space: nowrap;
  }
  .creator:hover {
    color: #b9c6d9;
  }
  .creator-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: linear-gradient(135deg, #f6c453, #e58b5b);
  }
  .creator-card {
    position: absolute;
    top: 36px;
    left: 0;
    width: 260px;
    padding: 14px;
    border-radius: 14px;
    background: rgba(13, 20, 31, 0.97);
    border: 1px solid rgba(255, 255, 255, 0.1);
    box-shadow: 0 16px 44px rgba(0, 0, 0, 0.5);
    z-index: 20;
    animation: popIn 160ms ease;
  }
  .creator-card strong {
    font-size: 14px;
    font-family: 'Inter', 'Vazirmatn', sans-serif;
  }
  .creator-card p {
    color: #9fb0c6;
    font-size: 12px;
    line-height: 1.9;
    margin: 8px 0;
  }
  .creator-card span {
    color: #e8c789;
    font-size: 11px;
  }
  .stage {
    grid-area: stage;
    position: relative;
    overflow: hidden;
    background: radial-gradient(circle at 50% 40%, #142033 0%, #0b1018 60%, #070a10 100%);
  }
  .drawer {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    width: min(360px, 82vw);
    background: rgba(11, 17, 27, 0.93);
    border-inline-start: 1px solid rgba(255, 255, 255, 0.09);
    backdrop-filter: blur(18px);
    padding: 16px 16px 28px;
    z-index: 7;
    box-shadow: -18px 0 50px rgba(0, 0, 0, 0.42);
    animation: slideIn 240ms cubic-bezier(0.22, 0.9, 0.3, 1);
    overflow-y: auto;
    scrollbar-gutter: stable;
  }
  .drawer-pane {
    display: grid;
    gap: 2px;
    padding-bottom: 4px;
  }
  .drawer-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 10px;
  }
  .drawer-head h2 {
    margin: 0;
    font-size: 16px;
  }
  .drawer-sub {
    margin: 6px 0 0;
    color: #8ea1b8;
    font-size: 11.5px;
    line-height: 1.85;
  }
  .close {
    font-family: inherit;
    background: rgba(255, 255, 255, 0.06);
    color: #cfdae9;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 9px;
    width: 29px;
    height: 29px;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 150ms ease, transform 150ms ease;
  }
  .close:hover {
    background: rgba(255, 120, 110, 0.16);
    transform: translateY(-1px);
  }
.scene-section {
    margin-top: 14px;
    padding: 13px;
    border-radius: 14px;
    border: 1px solid rgba(255, 255, 255, 0.075);
    background: rgba(255, 255, 255, 0.03);
  }
  .section-title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 12px;
    color: #eef4fb;
    margin-bottom: 9px;
  }
  .warn-tag,
  .ok-tag {
    font-size: 9.5px;
    padding: 2px 7px;
    border-radius: 999px;
  }
  .warn-tag {
    background: rgba(246, 196, 83, 0.14);
    color: #f6d58f;
    border: 1px solid rgba(246, 196, 83, 0.3);
  }
  .ok-tag {
    background: rgba(52, 211, 153, 0.12);
    color: #9be7c4;
    border: 1px solid rgba(52, 211, 153, 0.25);
  }
  .budget-grid {
    display: grid;
    gap: 7px;
  }
  .budget-head {
    display: flex;
    justify-content: space-between;
    font-size: 10.5px;
    color: #a9bbcf;
    margin-bottom: 3px;
  }
  .budget-head b {
    color: #dfeaf7;
    font-weight: 500;
  }
  .budget-track {
    height: 5px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.07);
    overflow: hidden;
  }
  .budget-fill {
    height: 100%;
    border-radius: 999px;
    background: linear-gradient(90deg, #2fb8ad, #3c8ce7);
    transition: width 220ms ease;
  }
  .budget-fill.danger {
    background: linear-gradient(90deg, #e58b5b, #e05d5d);
  }
  .quick-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
    margin-top: 10px;
  }
  .quick-grid .action-btn {
    font-size: 10.5px;
    padding: 6px 6px;
  }
  .mini-add {
    font-family: inherit;
    font-size: 10px;
    border-radius: 8px;
    border: 1px solid rgba(84, 220, 208, 0.32);
    background: rgba(84, 220, 208, 0.12);
    color: #d8fffb;
    padding: 3px 8px;
    cursor: pointer;
  }
  .layer-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 5px;
  }
  .layer-row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 5px 6px;
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.035);
    border: 1px solid rgba(255, 255, 255, 0.06);
    font-size: 10.5px;
    color: #dbe6f2;
  }
  .layer-row.off {
    opacity: 0.55;
  }
  .layer-swatch {
    width: 10px;
    height: 10px;
    border-radius: 3px;
    flex-shrink: 0;
  }
  .layer-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .layer-meta {
    font-size: 9.5px;
    color: #8fa3ba;
  }
  .mini-btn.danger {
    border-color: rgba(255, 120, 110, 0.3);
    color: #ffc4bd;
  }
  .scene-toast {
    margin: 8px 0 0;
    font-size: 10.5px;
    color: #9be7c4;
    line-height: 1.7;
  }

  .build-tabs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 5px;
    margin-top: 12px;
  }
  .build-tabs.four {
    grid-template-columns: repeat(4, 1fr);
  }
  .btab {
    font-family: inherit;
    font-size: 10.5px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.09);
    background: rgba(255, 255, 255, 0.04);
    color: #b8c8db;
    padding: 6px 4px;
    cursor: pointer;
  }
  .btab.active {
    background: rgba(84, 220, 208, 0.14);
    border-color: rgba(84, 220, 208, 0.4);
    color: #e7fffc;
  }
  .card-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    margin-top: 14px;
  }
  .panel-card {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 11px 10px;
    border-radius: 13px;
    border: 1px solid rgba(255, 255, 255, 0.075);
    background: rgba(255, 255, 255, 0.035);
    transition: transform 160ms ease, border-color 160ms ease, background 160ms ease;
  }
  .panel-card:hover {
    transform: translateY(-2px);
    border-color: rgba(84, 220, 208, 0.3);
    background: rgba(84, 220, 208, 0.06);
  }
  .card-icon {
    font-size: 18px;
    line-height: 1.4;
  }
  .panel-card strong {
    font-size: 12.5px;
    color: #eef4fb;
  }
  .panel-card small {
    font-size: 10.5px;
    color: #8da0b7;
    line-height: 1.65;
  }
  .soon-badge {
    margin-top: 5px;
    align-self: flex-start;
    font-size: 9.5px;
    color: #b6a57b;
    border: 1px solid rgba(246, 196, 83, 0.22);
    background: rgba(246, 196, 83, 0.08);
    border-radius: 999px;
    padding: 2px 7px;
  }
  .drawer-note {
    color: #8698af;
    font-size: 11px;
    line-height: 1.9;
    margin: 14px 2px 0;
  }
  .target-cards {
    display: grid;
    gap: 8px;
    margin-top: 14px;
  }
  .target-card {
    border-radius: 13px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.035);
    padding: 12px 13px;
  }
  .target-card.primary-target {
    border-color: rgba(84, 220, 208, 0.3);
    background: linear-gradient(135deg, rgba(47, 184, 173, 0.1), rgba(60, 140, 231, 0.07));
  }
  .target-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .target-head strong {
    font-size: 13px;
    font-family: 'Inter', 'Vazirmatn', sans-serif;
  }
  .target-card p {
    margin: 6px 0 0;
    font-size: 10.5px;
    color: #93a5bb;
    line-height: 1.8;
  }
  .tag {
    font-size: 9.5px;
    padding: 2px 7px;
    border-radius: 999px;
    background: rgba(84, 220, 208, 0.18);
    color: #a9f4ee;
  }
  .tag.soft {
    background: rgba(255, 255, 255, 0.07);
    color: #b8c7da;
  }
  .drawer-preview {
    border-radius: 13px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.03);
    padding: 10px 12px;
    display: grid;
    gap: 8px;
    margin-top: 10px;
  }
  .preview-row {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    font-size: 11.5px;
    color: #93a5bb;
  }
  .preview-row b {
    color: #e6eef9;
    font-weight: 600;
  }
  .preview-row b.good {
    color: #9be7c4;
  }
  .export-actions {
    display: flex;
    gap: 7px;
    margin-top: 11px;
  }
  .action-btn {
    flex: 1;
    font-family: inherit;
    font-size: 11.5px;
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.09);
    background: rgba(255, 255, 255, 0.045);
    color: #dfe9f5;
    padding: 8px 8px;
    cursor: pointer;
  }
  .action-btn.primary {
    background: rgba(84, 220, 208, 0.14);
    border-color: rgba(84, 220, 208, 0.3);
    color: #d8fffb;
  }
  .action-btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
  .action-btn.wide {
    width: 100%;
    margin-top: 7px;
  }
  .export-error {
    margin: 10px 2px 0;
    font-size: 11.5px;
    line-height: 1.8;
    color: #ffc4bd;
    background: rgba(255, 110, 100, 0.09);
    border: 1px solid rgba(255, 120, 110, 0.25);
    border-radius: 10px;
    padding: 7px 9px;
  }
  .export-result {
    margin-top: 11px;
    display: grid;
    gap: 8px;
  }
  .export-result-head {
    display: flex;
    align-items: center;
    gap: 7px;
    flex-wrap: wrap;
    font-size: 11px;
    color: #9db0c6;
  }
  .export-warnings {
    margin: 0;
    padding: 8px 18px 8px 8px;
    border-radius: 10px;
    border: 1px solid rgba(246, 196, 83, 0.25);
    background: rgba(246, 196, 83, 0.07);
    color: #f1d798;
    font-size: 10.5px;
    line-height: 1.8;
  }
  .file-tabs {
    display: flex;
    gap: 5px;
    overflow-x: auto;
    padding-bottom: 2px;
  }
  .file-tab {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 9.5px;
    white-space: nowrap;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.035);
    color: #aebdd0;
    padding: 4px 7px;
    cursor: pointer;
  }
  .file-tab.active {
    background: rgba(84, 220, 208, 0.13);
    border-color: rgba(84, 220, 208, 0.42);
    color: #e7fffc;
  }
  .code-preview {
    margin: 0;
    max-height: 240px;
    overflow: auto;
    padding: 9px 10px;
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(3, 7, 12, 0.65);
    color: #cfe0f2;
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 10px;
    line-height: 1.65;
    text-align: left;
    white-space: pre;
  }
  .code-preview.log {
    max-height: 170px;
    font-size: 9.5px;
    background: rgba(3, 7, 12, 0.82);
  }
  .boot-result {
    margin-top: 10px;
    padding: 10px;
    border-radius: 12px;
    border: 1px solid rgba(255, 255, 255, 0.09);
    background: rgba(255, 255, 255, 0.035);
    display: grid;
    gap: 7px;
  }
  .boot-result.ok {
    border-color: rgba(84, 220, 208, 0.35);
    background: rgba(47, 184, 173, 0.08);
  }
  .boot-result.fail {
    border-color: rgba(255, 120, 110, 0.35);
    background: rgba(255, 110, 100, 0.07);
  }
  .boot-head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 11.5px;
    color: #b9c9cb;
  }
  .boot-result.ok .boot-head strong {
    color: #a9f4ee;
  }
  .boot-result.fail .boot-head strong {
    color: #ffc4bd;
  }
  .boot-msg {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.85;
    color: #d7e4f2;
  }
  .boot-checks {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }
  .check {
    font-size: 9.5px;
    padding: 2px 6px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.06);
    color: #a9bbcf;
  }
  .check.ok {
    background: rgba(52, 211, 153, 0.14);
    color: #9be7c4;
  }
  .check.fail {
    background: rgba(255, 110, 100, 0.14);
    color: #ffc4bd;
  }
  .sidebar {
    grid-area: side;
    width: 56px;
    background: rgba(9, 13, 21, 0.95);
    border-inline-start: 1px solid rgba(255, 255, 255, 0.07);
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 8px 5px;
    overflow: hidden;
    z-index: 10;
  }
  .area {
    position: relative;
    font-family: inherit;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    border: 1px solid rgba(255, 255, 255, 0.07);
    background: rgba(255, 255, 255, 0.03);
    color: #c8d5e5;
    border-radius: 11px;
    padding: 7px 3px;
    min-height: 44px;
    cursor: pointer;
    transition: transform 150ms ease, background 150ms ease, border-color 150ms ease;
  }
  .area:hover {
    background: rgba(79, 209, 197, 0.1);
    border-color: rgba(79, 209, 197, 0.32);
    transform: translateY(-1px);
  }
  .area.active {
    background: linear-gradient(160deg, rgba(47, 184, 173, 0.22), rgba(60, 140, 231, 0.14));
    border-color: rgba(84, 220, 208, 0.48);
    color: #eafffd;
  }
  .area.active::before {
    content: '';
    position: absolute;
    inset-inline-end: -5px;
    top: 50%;
    width: 3px;
    height: 22px;
    border-radius: 3px;
    background: #5fe3d8;
    transform: translateY(-50%);
    box-shadow: 0 0 10px rgba(95, 227, 216, 0.8);
    animation: indicatorIn 220ms cubic-bezier(0.22, 1, 0.36, 1) both;
  }
  @keyframes indicatorIn {
    from { opacity: 0; transform: translateY(-50%) scaleY(0.3); }
    to { opacity: 1; transform: translateY(-50%) scaleY(1); }
  }
  .area-icon {
    font-size: 13px;
    color: #68d8cf;
    line-height: 1;
  }
  .area-label {
    font-size: 10px;
    line-height: 1.3;
    text-align: center;
    white-space: normal;
    direction: inherit;
  }
  @keyframes pulse {
    0%, 100% { opacity: 1; transform: scale(1); }
    50% { opacity: 0.55; transform: scale(0.85); }
  }
  @keyframes slideIn {
    from { transform: translateX(26px); opacity: 0; }
    to { transform: translateX(0); opacity: 1; }
  }
  @keyframes popIn {
    from { transform: translateY(-5px) scale(0.97); opacity: 0; }
    to { transform: translateY(0) scale(1); opacity: 1; }
  }
  @media (max-width: 1100px) {
    .shell {
      grid-template-rows: 34px 1fr;
      grid-template-columns: 1fr 44px;
    }
    .sidebar {
      width: 44px;
      padding: 6px 3px;
    }
    .area {
      min-height: 42px;
      border-radius: 9px;
      padding: 5px 2px;
    }
    .area-label {
      font-size: 9px;
    }
    .project,
    .tool {
      font-size: 10.5px;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    * {
      animation: none !important;
      transition: none !important;
    }
  }
</style>
