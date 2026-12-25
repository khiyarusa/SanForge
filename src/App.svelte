<script lang="ts">
  import { onMount } from 'svelte';
  import MapView from './components/MapView.svelte';
  import { project } from './lib/project.svelte';
  import { formatCount } from './lib/format';

  type AreaId = 'scene' | 'systems' | 'build' | 'export';

  const areas: { id: AreaId; label: string; icon: string }[] = [
    { id: 'scene', label: 'صحنه', icon: '◈' },
    { id: 'systems', label: 'سیستم‌ها', icon: '▦' },
    { id: 'build', label: 'ساخت', icon: '⚙' },
    { id: 'export', label: 'خروجی و تست', icon: '⇪' },
  ];

  let activeArea = $state<AreaId>('scene');
  let drawerOpen = $state(false);
  let creatorOpen = $state(false);

  const drawerCopy: Record<Exclude<AreaId, 'scene'>, { title: string; body: string; note: string }> = {
    systems: {
      title: 'سیستم‌های بازی',
      body: 'کارت‌های شغل، دسته، فروشگاه و خانه از مرحله‌های بعد میان این بخش.',
      note: 'الان توی برش اول (نقشه، چیدن آبجکت و ماشین، خروجی و تست بوت) هستیم.',
    },
    build: {
      title: 'ساخت منطق',
      body: 'جمله‌ساز، بلوک‌ها و ادیتور کد بعداً اینجا جا می‌گیرن؛ همه روی همون Command Bus.',
      note: 'همین حالا می‌تونی از صحنه آبجکت و ماشین بذاری.',
    },
    export: {
      title: 'خروجی و تست',
      body: 'از اینجا گیم‌مود open.mp (هدف اصلی) و بستهٔ سازگاری SA-MP کلاسیک رو می‌گیری و سرور تست رو بالا میاری.',
      note: 'در مرحله‌های ۰۶ تا ۰۸ فعال می‌شه؛ خروجی همیشه قبلش اعتبارسنجی می‌شه.',
    },
  };

  let drawer = $derived(activeArea === 'scene' ? null : drawerCopy[activeArea]);

  function selectArea(id: AreaId) {
    activeArea = id;
    drawerOpen = id !== 'scene';
  }

  function closeDrawer() {
    drawerOpen = false;
    activeArea = 'scene';
  }

  onMount(() => {
    project.refresh();
  });
</script>

<div class="shell" dir="rtl">
  <header class="topbar">
    <div class="brand">
      <span class="logo" aria-hidden="true">◆</span>
      <span class="name">SanForge</span>
      <span class="project">{project.state?.ir.project.name ?? 'پروژهٔ بدون نام'}</span>
    </div>
    <div class="toolbar">
      <button
        class="tool"
        title={project.state?.undo_label_fa ? `واگرد: ${project.state.undo_label_fa}` : 'واگرد (Ctrl+Z)'}
        aria-label="واگرد"
        disabled={!project.canUndo}
        onclick={() => project.undo()}
      >↩ واگرد</button>
      <button
        class="tool"
        title={project.state?.redo_label_fa ? `از نو: ${project.state.redo_label_fa}` : 'از نو (Ctrl+Shift+Z)'}
        aria-label="از نو"
        disabled={!project.canRedo}
        onclick={() => project.redo()}
      >↪ از نو</button>
      <span class="status ok" title="بررسی پروژه">
        <i></i>
        {project.connectionError || 'آماده'}
      </span>
      <button class="primary" onclick={() => selectArea('export')}>خروجی بگیر</button>
    </div>
    <div class="creator-wrap">
      <button class="creator" onclick={() => (creatorOpen = !creatorOpen)} title="دربارهٔ SanForge و سازنده">
        <span class="creator-dot"></span>
        <span>ساختهٔ امین</span>
      </button>
      {#if creatorOpen}
        <div class="creator-card" dir="rtl">
          <strong>SanForge</strong>
          <p>کارگاه ساخت سرور سن آندریاس؛ نقشه، سیستم‌ها و خروجی open.mp و SA-MP کلاسیک.</p>
          <span>سازنده: امین</span>
        </div>
      {/if}
    </div>
  </header>

  <main class="stage">
    <MapView />

    {#if drawerOpen && drawer}
      <aside class="drawer" dir="rtl">
        <div class="drawer-head">
          <h2>{drawer.title}</h2>
          <button class="close" onclick={closeDrawer} aria-label="بستن">✕</button>
        </div>
        <p class="drawer-body">{drawer.body}</p>
        <p class="drawer-note">{drawer.note}</p>
        {#if activeArea === 'export'}
          <div class="drawer-preview">
            <div class="preview-row"><span>هدف اصلی</span><b>open.mp</b></div>
            <div class="preview-row"><span>سازگاری</span><b>SA-MP کلاسیک</b></div>
            <div class="preview-row"><span>دیتابیس پیش‌فرض</span><b>SQLite</b></div>
            <div class="preview-row"><span>آیتم‌های صحنه</span><b>{formatCount(Object.keys(project.state?.ir.nodes ?? {}).length)}</b></div>
          </div>
        {/if}
      </aside>
    {/if}
  </main>

  <nav class="sidebar" aria-label="بخش‌های برنامه">
    {#each areas as area (area.id)}
      <button
        class={activeArea === area.id ? 'area active' : 'area'}
        onclick={() => selectArea(area.id)}
        title={area.label}
      >
        <span class="area-icon" aria-hidden="true">{area.icon}</span>
        <span class="area-label">{area.label}</span>
      </button>
    {/each}
  </nav>
</div>

<style>
  .shell {
    position: fixed;
    inset: 0;
    display: grid;
    grid-template-rows: 44px 1fr;
    grid-template-columns: 1fr 64px;
    grid-template-areas:
      'top top'
      'stage side';
    direction: rtl;
  }
  .topbar {
    grid-area: top;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 0 12px;
    background: rgba(10, 15, 24, 0.86);
    border-bottom: 1px solid rgba(255, 255, 255, 0.07);
    backdrop-filter: blur(14px);
    z-index: 10;
    min-width: 0;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }
  .logo {
    color: #4fd1c5;
    font-size: 18px;
  }
  .name {
    font-weight: 700;
    letter-spacing: 0.02em;
    font-family: 'Inter', 'Vazirmatn', system-ui, sans-serif;
    direction: ltr;
  }
  .project {
    color: #8b95a7;
    font-size: 12px;
    padding-inline-start: 10px;
    border-inline-start: 1px solid rgba(255, 255, 255, 0.1);
    white-space: nowrap;
    max-width: 200px;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .toolbar {
    margin-inline-start: auto;
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .tool,
  .primary {
    font-family: inherit;
    font-size: 12px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.04);
    color: #dfe6f2;
    padding: 6px 10px;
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
    gap: 6px;
    font-size: 12px;
    color: #9be7c4;
    padding: 0 4px;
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
    padding-inline-start: 12px;
    padding-block: 6px;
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
    top: 38px;
    left: 0;
    width: 260px;
    padding: 14px;
    border-radius: 14px;
    background: rgba(13, 20, 31, 0.96);
    border: 1px solid rgba(255, 255, 255, 0.1);
    box-shadow: 0 16px 44px rgba(0, 0, 0, 0.5);
    z-index: 20;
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
    width: min(330px, 78vw);
    background: rgba(11, 17, 27, 0.94);
    border-inline-start: 1px solid rgba(255, 255, 255, 0.09);
    backdrop-filter: blur(16px);
    padding: 16px;
    z-index: 6;
    box-shadow: -18px 0 50px rgba(0, 0, 0, 0.4);
    animation: slideIn 220ms ease;
    overflow-y: auto;
  }
  .drawer-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .drawer-head h2 {
    margin: 0;
    font-size: 16px;
  }
  .close {
    font-family: inherit;
    background: rgba(255, 255, 255, 0.06);
    color: #cfdae9;
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 9px;
    width: 30px;
    height: 30px;
    cursor: pointer;
  }
  .drawer-body {
    color: #c6d3e3;
    font-size: 13px;
    line-height: 1.95;
    margin: 14px 0 8px;
  }
  .drawer-note {
    color: #8698af;
    font-size: 11px;
    line-height: 1.9;
    margin: 0 0 14px;
  }
  .drawer-preview {
    border-radius: 13px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.035);
    padding: 10px 12px;
    display: grid;
    gap: 9px;
  }
  .preview-row {
    display: flex;
    justify-content: space-between;
    font-size: 12px;
    color: #93a5bb;
  }
  .preview-row b {
    color: #e6eef9;
    font-weight: 600;
  }
  .sidebar {
    grid-area: side;
    width: 64px;
    background: rgba(10, 14, 22, 0.94);
    border-inline-start: 1px solid rgba(255, 255, 255, 0.07);
    display: flex;
    flex-direction: column;
    gap: 7px;
    padding: 9px 6px;
    overflow: hidden;
    z-index: 10;
  }
  .area {
    font-family: inherit;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 3px;
    border: 1px solid rgba(255, 255, 255, 0.07);
    background: rgba(255, 255, 255, 0.03);
    color: #c8d5e5;
    border-radius: 11px;
    padding: 7px 3px;
    min-height: 50px;
    cursor: pointer;
    transition: transform 150ms ease, background 150ms ease, border-color 150ms ease;
  }
  .area:hover {
    background: rgba(79, 209, 197, 0.1);
    border-color: rgba(79, 209, 197, 0.32);
    transform: translateY(-1px);
  }
  .area.active {
    background: linear-gradient(160deg, rgba(47, 184, 173, 0.2), rgba(60, 140, 231, 0.14));
    border-color: rgba(84, 220, 208, 0.48);
    color: #eafffd;
  }
  .area-icon {
    font-size: 13px;
    color: #68d8cf;
    line-height: 1;
  }
  .area-label {
    font-size: 10.5px;
    line-height: 1.3;
    text-align: center;
    white-space: normal;
    direction: rtl;
  }
  @keyframes pulse {
    0%, 100% { opacity: 1; transform: scale(1); }
    50% { opacity: 0.55; transform: scale(0.85); }
  }
  @keyframes slideIn {
    from { transform: translateX(26px); opacity: 0; }
    to { transform: translateX(0); opacity: 1; }
  }
  @media (prefers-reduced-motion: reduce) {
    * {
      animation: none !important;
      transition: none !important;
    }
  }
</style>
