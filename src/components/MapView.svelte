<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { fetchBinary, fetchPlaces, fetchVector, type Place } from '$lib/api';
  import { TerrainField } from '$lib/map/elevation';
  import { SanAndreasScene, type QualityTier } from '$lib/map/scene';
  import { bookmarkPlaces, faPlaceName } from '$lib/places';
  import { formatCount } from '$lib/format';

  let canvas: HTMLCanvasElement | undefined = $state();
  let labelLayer: HTMLDivElement | undefined = $state();
  let minimap: HTMLCanvasElement | undefined = $state();

  let loading = $state(true);
  let loadingText = $state('نقشه داره آماده می‌شه…');
  let progress = $state(8);
  let error = $state('');
  let bookmarks = $state<Place[]>([]);
  let activeBookmark = $state('overview');
  let autoRotate = $state(false);
  let stats = $state<{ fps: number; p95Ms: number; quality: QualityTier; drawCalls: number }>({
    fps: 0,
    p95Ms: 0,
    quality: 'medium',
    drawCalls: 0,
  });

  let scene: SanAndreasScene | null = null;
  let destroyed = false;

  const qualityFa = (q: QualityTier): string => (q === 'low' ? 'سبک' : q === 'medium' ? 'متوسط' : 'بالا');

  onMount(async () => {
    if (!canvas || !labelLayer || !minimap) return;
    try {
      progress = 18;
      loadingText = 'گرفتن نقشه و فهرست مکان‌ها…';
      const [places, vector] = await Promise.all([fetchPlaces(), fetchVector()]);
      if (destroyed) return;
      progress = 48;
      loadingText = 'خوندن ارتفاع زمین…';
      const [hfBytes, maskBytes] = await Promise.all([
        fetchBinary('/api/map/heightfield.bin'),
        fetchBinary('/api/map/landmask.bin'),
      ]);
      if (destroyed) return;
      progress = 68;
      loadingText = 'ساختن جزیره و خیابون‌ها…';
      const field = new TerrainField(hfBytes, maskBytes);
      const marks = bookmarkPlaces(places);
      bookmarks = marks;
      await new Promise((resolve) => setTimeout(resolve, 30));
      if (destroyed) return;
      const t0 = performance.now();
      scene = new SanAndreasScene({
        canvas,
        labelLayer,
        minimap,
        field,
        vector,
        landmaskBytes: maskBytes,
        markers: marks,
        onStats: (s) => {
          stats = s;
        },
      });
      console.info(`scene built in ${Math.round(performance.now() - t0)}ms`);
      scene.start();
      progress = 100;
      loading = false;
    } catch (e) {
      console.error(e);
      error = 'نقشه بارگذاری نشد. یک بار صفحه رو تازه کن؛ اگر درست نشد، سرور پشت برنامه رو چک کن.';
      loading = false;
    }
  });

  onDestroy(() => {
    destroyed = true;
    scene?.dispose();
    scene = null;
  });

  function flyToPlace(place: Place) {
    activeBookmark = place.id;
    scene?.flyToPlace(place);
  }

  function flyOverview() {
    activeBookmark = 'overview';
    scene?.flyToOverview();
  }

  function toggleAutoRotate() {
    autoRotate = !autoRotate;
    scene?.setAutoRotate(autoRotate);
  }
</script>

<div class="map-wrap">
  <canvas bind:this={canvas} id="viewport" aria-label="نقشهٔ سه‌بعدی سن آندریاس"></canvas>
  <div class="label-layer" bind:this={labelLayer} aria-hidden="true"></div>

  <div class="map-meta" dir="rtl">
    <div class="meta-title">سن آندریاس</div>
    <div class="meta-sub">نقشهٔ زنده • داده‌های عمومی</div>
  </div>

  <div class="controls-hint" dir="rtl">
    <span>کشیدن: چرخش</span>
    <span>اسکرول: زوم</span>
    <span>راست‌کلیک: جابه‌جایی</span>
    <span>WASD: پرواز</span>
    <span>دابل‌کلیک: پرش به نقطه</span>
  </div>

  <div class="minimap-box" dir="ltr">
    <canvas bind:this={minimap} class="minimap" width="360" height="360" aria-label="نقشهٔ کوچک"></canvas>
    <div class="minimap-caption" dir="rtl">نقشهٔ کوچک</div>
  </div>

  <nav class="bookmarks" dir="rtl" aria-label="مکان‌های نقشه">
    <button class={activeBookmark === 'overview' ? 'chip active' : 'chip'} onclick={flyOverview}>
      <span class="chip-icon" aria-hidden="true">◈</span>
      همهٔ جزیره
    </button>
    {#each bookmarks as place (place.id)}
      <button
        class={activeBookmark === place.id ? 'chip active' : 'chip'}
        onclick={() => flyToPlace(place)}
        title={place.name}
      >
        <span class="chip-icon" aria-hidden="true">{place.category === 'landmark' ? '▲' : '●'}</span>
        {faPlaceName(place.name)}
      </button>
    {/each}
    <button class={autoRotate ? 'chip icon active' : 'chip icon'} onclick={toggleAutoRotate} title="چرخش آرام دوربین">
      {autoRotate ? 'توقف چرخش' : 'چرخش آرام'}
    </button>
  </nav>

  <div class="perf-chip" dir="rtl" title="اندازه‌گیری زندهٔ صحنه">
    <i class={stats.fps >= 28 ? 'dot good' : 'dot warn'}></i>
    <span dir="ltr">{formatCount(Math.round(stats.fps))} fps</span>
    <span>کیفیت {qualityFa(stats.quality)}</span>
  </div>

  {#if loading}
    <div class="loading-layer" dir="rtl">
      <div class="loader-card">
        <div class="loader-logo">◆</div>
        <div class="loader-title">SanForge</div>
        <div class="loader-text">{loadingText}</div>
        <div class="loader-bar"><div class="loader-fill" style={`width:${progress}%`}></div></div>
      </div>
    </div>
  {/if}

  {#if error}
    <div class="error-layer" dir="rtl">
      <div class="error-card">
        <strong>مشکلی پیش اومد</strong>
        <p>{error}</p>
      </div>
    </div>
  {/if}
</div>

<style>
  .map-wrap {
    position: absolute;
    inset: 0;
    overflow: hidden;
  }
  .map-wrap canvas#viewport {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    display: block;
    touch-action: none;
  }
  .label-layer {
    position: absolute;
    inset: 0;
    pointer-events: none;
    overflow: hidden;
    z-index: 3;
  }
  .map-meta {
    position: absolute;
    top: 12px;
    right: 14px;
    z-index: 4;
    background: rgba(8, 14, 23, 0.62);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 12px;
    padding: 8px 12px;
    backdrop-filter: blur(10px);
    text-align: right;
    box-shadow: 0 6px 22px rgba(0, 0, 0, 0.28);
  }
  .meta-title {
    font-weight: 700;
    font-size: 14px;
    color: #f2f7ff;
  }
  .meta-sub {
    font-size: 11px;
    color: #8ea1b8;
    margin-top: 2px;
  }
  .controls-hint {
    position: absolute;
    top: 12px;
    left: 14px;
    z-index: 4;
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    max-width: 430px;
    font-size: 11px;
    color: #a8b8cc;
  }
  .controls-hint span {
    background: rgba(8, 14, 23, 0.55);
    border: 1px solid rgba(255, 255, 255, 0.06);
    padding: 3px 8px;
    border-radius: 999px;
    backdrop-filter: blur(8px);
  }
  .minimap-box {
    position: absolute;
    left: 14px;
    bottom: 14px;
    z-index: 4;
    border-radius: 14px;
    padding: 6px;
    background: rgba(8, 14, 23, 0.7);
    border: 1px solid rgba(255, 255, 255, 0.1);
    box-shadow: 0 10px 26px rgba(0, 0, 0, 0.35);
  }
  .minimap {
    display: block;
    width: 168px;
    height: 168px;
    border-radius: 10px;
    cursor: crosshair;
    background: #0a1e32;
  }
  .minimap-caption {
    font-size: 10px;
    color: #8ea1b8;
    text-align: center;
    padding-top: 4px;
  }
  .bookmarks {
    position: absolute;
    left: 50%;
    bottom: 16px;
    transform: translateX(-50%);
    z-index: 4;
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 7px 9px;
    background: rgba(8, 14, 23, 0.68);
    border: 1px solid rgba(255, 255, 255, 0.09);
    border-radius: 16px;
    backdrop-filter: blur(12px);
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.35);
    white-space: nowrap;
  }
  .chip {
    font-family: inherit;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 7px 11px;
    border-radius: 11px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.045);
    color: #dbe6f4;
    font-size: 12px;
    cursor: pointer;
    white-space: nowrap;
    transition: transform 160ms ease, background 160ms ease, border-color 160ms ease;
  }
  .chip:hover {
    background: rgba(84, 220, 208, 0.14);
    border-color: rgba(84, 220, 208, 0.42);
    transform: translateY(-1px);
  }
  .chip.active {
    background: linear-gradient(135deg, rgba(47, 184, 173, 0.32), rgba(60, 140, 231, 0.28));
    border-color: rgba(84, 220, 208, 0.6);
    color: #eafffd;
  }
  .chip.icon {
    color: #b7c7db;
  }
  .chip-icon {
    font-size: 10px;
    color: #6fe3d8;
  }
  .perf-chip {
    position: absolute;
    right: 14px;
    bottom: 14px;
    z-index: 4;
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 11px;
    color: #a9bbcf;
    background: rgba(8, 14, 23, 0.62);
    border: 1px solid rgba(255, 255, 255, 0.07);
    border-radius: 999px;
    padding: 5px 10px;
    backdrop-filter: blur(8px);
    font-variant-numeric: tabular-nums;
  }
  .perf-chip .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
  }
  .perf-chip .dot.good {
    background: #34d399;
    box-shadow: 0 0 8px #34d399;
  }
  .perf-chip .dot.warn {
    background: #f6c453;
    box-shadow: 0 0 8px #f6c453;
  }
  .loading-layer,
  .error-layer {
    position: absolute;
    inset: 0;
    z-index: 8;
    display: flex;
    align-items: center;
    justify-content: center;
    background: radial-gradient(circle at 50% 40%, #132033 0%, #0a1019 62%, #070a10 100%);
  }
  .loader-card,
  .error-card {
    width: min(360px, 80vw);
    text-align: center;
    padding: 26px 24px;
    border-radius: 20px;
    background: rgba(13, 20, 31, 0.86);
    border: 1px solid rgba(255, 255, 255, 0.09);
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.45);
  }
  .loader-logo {
    color: #4fd1c5;
    font-size: 26px;
    animation: glow 1.8s ease-in-out infinite;
  }
  .loader-title {
    font-weight: 700;
    font-size: 20px;
    margin-top: 4px;
    font-family: 'Inter', 'Vazirmatn', sans-serif;
    letter-spacing: 0.02em;
  }
  .loader-text {
    color: #9fb0c6;
    font-size: 13px;
    margin: 10px 0 16px;
  }
  .loader-bar {
    height: 6px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.08);
    overflow: hidden;
  }
  .loader-fill {
    height: 100%;
    border-radius: 999px;
    background: linear-gradient(90deg, #2fb8ad, #4f8bff);
    transition: width 260ms ease;
  }
  .error-card strong {
    color: #ffd9a0;
    font-size: 16px;
  }
  .error-card p {
    color: #b9c7d9;
    font-size: 13px;
    line-height: 1.9;
    margin: 10px 0 0;
  }
  @keyframes glow {
    0%, 100% { opacity: 1; transform: scale(1); }
    50% { opacity: 0.65; transform: scale(0.94); }
  }
  @media (prefers-reduced-motion: reduce) {
    .loader-logo { animation: none; }
    .loader-fill, .chip { transition: none; }
  }
</style>
