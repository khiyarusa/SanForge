<script lang="ts">
  import { onMount } from 'svelte';

  let tick = $state(0);
  let clock = $state('');

  onMount(() => {
    const id = setInterval(() => {
      clock = new Intl.DateTimeFormat('fa-IR', { hour: '2-digit', minute: '2-digit' }).format(new Date());
      tick++;
    }, 1000);
    return () => clearInterval(id);
  });

  const areas = ['صحنه', 'سیستم‌ها', 'ساخت', 'خروجی و تست'];
  let activeArea = $state(0);
</script>

<div class="shell" dir="rtl">
  <header class="topbar">
    <div class="brand">
      <span class="logo" aria-hidden="true">◆</span>
      <span class="name">SanForge</span>
      <span class="project">پروژهٔ بدون نام</span>
    </div>
    <div class="toolbar">
      <button class="tool" title="واگرد (Ctrl+Z)" aria-label="واگرد" disabled>↩ واگرد</button>
      <button class="tool" title="از نو (Ctrl+Shift+Z)" aria-label="از نو" disabled>↪ از نو</button>
      <span class="status ok" title="بررسی پروژه">
        <i></i> آماده
      </span>
      <button class="primary">خروجی بگیر</button>
    </div>
    <div class="creator" title="سازندهٔ SanForge">
      <span class="creator-dot"></span>
      <span>ساختهٔ امین</span>
    </div>
  </header>

  <main class="stage">
    <canvas id="viewport" aria-label="صحنهٔ سه‌بعدی"></canvas>
    <div class="canvas-hint">
      <strong>صحنه خالیه</strong>
      <span>از نوار کنار، یک شیء یا ماشین بذار تا دنیا جون بگیره.</span>
    </div>
    <div class="clock" aria-hidden="true">{clock}</div>
  </main>

  <aside class="sidebar" aria-label="نوار ابزار">
    <nav class="areas">
      {#each areas as area, i}
        <button
          class={activeArea === i ? 'active' : ''}
          onclick={() => (activeArea = i)}
          title={area}
        >{area}</button>
      {/each}
    </nav>
    <section class="panel">
      <h2>انتخاب</h2>
      <p class="muted">چیزی انتخاب نشده.</p>
    </section>
    <section class="panel agent">
      <h2>دستیاور هوشمند</h2>
      <p class="muted">به‌زودی با کلید API خودت وصل می‌شه.</p>
    </section>
  </aside>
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
    gap: 16px;
    padding: 0 12px;
    background: rgba(13, 17, 26, 0.86);
    border-bottom: 1px solid rgba(255, 255, 255, 0.07);
    backdrop-filter: blur(14px);
    z-index: 5;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 8px;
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
  }
  .toolbar {
    margin-inline-start: auto;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .tool,
  .primary,
  .areas button {
    font-family: inherit;
    font-size: 12px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.04);
    color: #dfe6f2;
    padding: 6px 10px;
    cursor: pointer;
    transition: transform 160ms ease, background 160ms ease, border-color 160ms ease;
  }
  .tool:hover:not(:disabled),
  .areas button:hover {
    background: rgba(79, 209, 197, 0.12);
    border-color: rgba(79, 209, 197, 0.35);
    transform: translateY(-1px);
  }
  .tool:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .primary {
    background: linear-gradient(135deg, #2fb8ad, #3c8ce7);
    border-color: transparent;
    color: #06121a;
    font-weight: 700;
  }
  .status {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    color: #9be7c4;
    padding: 0 6px;
  }
  .status i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: #34d399;
    box-shadow: 0 0 10px #34d399;
    animation: pulse 2.4s ease-in-out infinite;
  }
  .creator {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 11px;
    color: #7f8aa0;
    border-inline-start: 1px solid rgba(255, 255, 255, 0.08);
    padding-inline-start: 12px;
  }
  .creator-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: linear-gradient(135deg, #f6c453, #e58b5b);
  }
  .stage {
    grid-area: stage;
    position: relative;
    overflow: hidden;
    background: radial-gradient(circle at 50% 40%, #142033 0%, #0b1018 60%, #070a10 100%);
  }
  #viewport {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
  }
  .canvas-hint {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    color: #93a1b8;
    pointer-events: none;
    text-align: center;
  }
  .canvas-hint strong {
    font-size: 18px;
    color: #e8eef8;
  }
  .canvas-hint span {
    font-size: 13px;
  }
  .clock {
    position: absolute;
    left: 14px;
    bottom: 12px;
    font-size: 11px;
    color: #64708a;
    direction: ltr;
    font-variant-numeric: tabular-nums;
  }
  .sidebar {
    grid-area: side;
    width: 64px;
    background: rgba(12, 16, 24, 0.92);
    border-inline-start: 1px solid rgba(255, 255, 255, 0.07);
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 8px;
    padding: 8px 6px;
    overflow: hidden;
    z-index: 4;
  }
  .areas {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .areas button {
    writing-mode: horizontal-tb;
    padding: 8px 4px;
    font-size: 11px;
    line-height: 1.35;
    white-space: normal;
    min-height: 44px;
  }
  .areas button.active {
    background: rgba(79, 209, 197, 0.16);
    border-color: rgba(79, 209, 197, 0.5);
    color: #d7fffa;
  }
  .panel {
    display: none;
  }
  @keyframes pulse {
    0%, 100% { opacity: 1; transform: scale(1); }
    50% { opacity: 0.55; transform: scale(0.85); }
  }
  @media (prefers-reduced-motion: reduce) {
    * {
      animation: none !important;
      transition: none !important;
    }
  }
</style>
