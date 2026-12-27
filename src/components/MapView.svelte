<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import {
    connectGtaFolder,
    fetchBinary,
    fetchCatalogCategories,
    fetchPlaces,
    fetchPlacements,
    fetchSpacingWarnings,
    fetchVector,
    loadGtaRealMap,
    fetchGtaColBounds,
    postHelperArray,
    postTransaction,
    searchCatalog,
    type CatalogCategory,
    type GtaFolderReport,
    type Place,
    type SearchHit,
  } from '$lib/api';
  import { project } from '$lib/project.svelte';
  import { TerrainField } from '$lib/map/elevation';
  import { SanAndreasScene, type QualityTier, type RealMapStats, type SceneNode } from '$lib/map/scene';
  import { bookmarkPlaces, faPlaceName } from '$lib/places';
  import {
    addCameraBookmark,
    formatDistance,
    loadCameraBookmarks,
    measureDistance,
    removeCameraBookmark,
    saveCameraBookmarks,
    searchPlaces,
    type CameraBookmark,
  } from '$lib/map/nav';
  import { formatCount } from '$lib/format';

  let { lang = 'fa' }: { lang?: 'fa' | 'en' } = $props();
  const tr = (fa: string, en: string) => (lang === 'en' ? en : fa);

  interface IrNodeEntry {
    id: string;
    name: string;
    node: Record<string, unknown>;
    layer?: string;
  }

  interface IrState {
    ir: { project: { name: string; target: string; database: string }; nodes: Record<string, IrNodeEntry> };
  }

  let canvas: HTMLCanvasElement | undefined = $state();
  let labelLayer: HTMLDivElement | undefined = $state();
  let minimap: HTMLCanvasElement | undefined = $state();

  let loading = $state(true);
  let loadingText = $state('نقشه داره آماده می‌شه…');
  let progress = $state(8);
  let error = $state('');
  let bookmarks = $state<Place[]>([]);
  let allPlaces = $state<Place[]>([]);
  let placeQuery = $state('');
  let placeInput: HTMLInputElement | undefined = $state();
  let placeResults = $derived(searchPlaces(allPlaces, placeQuery, 6));
  let cameraBookmarks = $state<CameraBookmark[]>([]);
  let bookmarkName = $state('');
  let measureMode = $state(false);
  let measurePoints = $state<{ x: number; y: number; z: number }[]>([]);
  let measured = $state<number | null>(null);
  let activeBookmark = $state('overview');
  let autoRotate = $state(false);
  let stats = $state<{ fps: number; p95Ms: number; quality: QualityTier; drawCalls: number }>({
    fps: 0,
    p95Ms: 0,
    quality: 'medium',
    drawCalls: 0,
  });

  let scene: SanAndreasScene | null = null;
  let sceneReady = $state(false);
  let destroyed = false;

  let searchQuery = $state('');
  let searchKind = $state<'all' | 'object' | 'vehicle'>('all');
  let searchMode = $state<'search' | 'categories' | 'favorites' | 'recent'>('search');
  let categories = $state<CatalogCategory[]>([]);
  let savedResults = $state<SearchHit[]>([]);
  let savedLoading = $state(false);
  let searchResults = $state<SearchHit[]>([]);
  let searchBusy = $state(false);
  let searchError = $state('');
  let pendingPlacement = $state<SearchHit | null>(null);
  let selectedId = $state<string | null>(null);
  let snapOn = $state(true);
  let toast = $state<{ text: string; kind: 'ok' | 'error' } | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  let searchTimer: ReturnType<typeof setTimeout> | undefined;

  const fixtureMode =
    typeof window !== 'undefined' && new URLSearchParams(window.location.search).get('fixture') === '1';
  let gtaPath = $state('');
  let gtaBusy = $state(false);
  let gtaError = $state('');
  let gtaReport = $state<GtaFolderReport | null>(null);
  let realMapStats = $state<(RealMapStats & { skipped: number; total: number }) | null>(null);
  let realMapModelNames = $state<string[]>([]);
  let colPreviewOn = $state(false);
  let colPreviewInfo = $state('');
  let nightMode = $state(false);

  async function connectGta() {
    const path = gtaPath.trim();
    if (!path) {
      gtaError = 'مسیر پوشهٔ GTA را بنویس.';
      return;
    }
    gtaBusy = true;
    gtaError = '';
    try {
      const conn = await connectGtaFolder(path);
      if (!conn.ok || !conn.report) {
        gtaReport = conn.report ?? null;
        gtaError =
          conn.error ??
          (conn.report?.problems?.[0]
            ? `پوشهٔ GTA معتبر نیست: ${conn.report.problems[0]}`
            : 'پوشهٔ GTA معتبر نیست.');
        return;
      }
      const budget = scene?.realMapBudget() ?? { maxInstances: 1200, maxModels: 64 };
      const loaded = await loadGtaRealMap(path, budget.maxInstances, budget.maxModels);
      if (!loaded.ok || !loaded.map) {
        gtaError = loaded.error ?? 'خواندن نقشه از پوشهٔ GTA نشد.';
        return;
      }
      if (!scene) {
        gtaError = 'صحنه هنوز آماده نیست.';
        return;
      }
      scene.setRealMap(loaded.map);
      realMapModelNames = loaded.map.models.map((m) => m.name);
      colPreviewOn = false;
      colPreviewInfo = '';
      nightMode = false;
      const s = scene.realMapStats();
      realMapStats = { ...s, skipped: loaded.map.skipped_models, total: loaded.map.instances_total };
      gtaReport = conn.report;
      showToast(`نقشهٔ واقعی از پوشهٔ GTA خوانده شد: ${formatCount(s.models)} مدل و ${formatCount(s.instances)} نمونه.`);
    } catch (e) {
      console.error(e);
      gtaError = 'ارتباط با هستهٔ برنامه برقرار نشد.';
    } finally {
      gtaBusy = false;
    }
  }

  function disconnectGta() {
    scene?.setRealMap(null);
    realMapStats = null;
    gtaReport = null;
    gtaError = '';
    realMapModelNames = [];
    colPreviewOn = false;
    colPreviewInfo = '';
    nightMode = false;
    showToast('نقشهٔ پیش‌فرض برگشت.');
  }

  async function toggleColPreview() {
    if (colPreviewOn) {
      colPreviewOn = false;
      colPreviewInfo = '';
      scene?.setRealMapColBounds([]);
      return;
    }
    colPreviewOn = true;
    const bounds: { model: string; min: [number, number, number]; max: [number, number, number] }[] = [];
    for (const name of realMapModelNames.slice(0, 96)) {
      const res = await fetchGtaColBounds(gtaPath.trim(), name);
      if (res.ok && res.bounds) bounds.push({ model: name, min: res.bounds.min, max: res.bounds.max });
    }
    scene?.setRealMapColBounds(bounds);
    colPreviewInfo = bounds.length
      ? `پیش‌نمایش برخورد: ${formatCount(bounds.length)} مدل با فایل COL`
      : 'فایل COL برای این مدل‌ها پیدا نشد.';
  }

  function toggleNight() {
    nightMode = !nightMode;
    scene?.setRealMapNightLighting(nightMode);
  }

  function genUuid(): string {
    if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') return crypto.randomUUID();
    const bytes = new Uint8Array(16);
    if (typeof crypto !== 'undefined' && crypto.getRandomValues) crypto.getRandomValues(bytes);
    else for (let i = 0; i < 16; i += 1) bytes[i] = Math.floor(Math.random() * 256);
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    const hex = [...bytes].map((b) => b.toString(16).padStart(2, '0')).join('');
    return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
  }

  function toSceneNode(entry: IrNodeEntry): SceneNode {
    const n = entry.node as {
      type?: string;
      model?: number;
      skin?: number;
      kind?: string;
      zone_kind?: string;
      radius?: number;
      icon?: number;
      text?: string;
      label?: string;
      color?: number;
      distance?: number;
      exit?: { x: number; y: number; z: number };
      min_x?: number;
      min_y?: number;
      max_x?: number;
      max_y?: number;
      width?: number;
      depth?: number;
      height?: number;
      pos?: { x: number; y: number; z: number };
      rot?: { x: number; y: number; z: number } | number;
      color1?: number;
      color2?: number;
    };
    const type = n.type ?? 'object';
    if (type === 'zone') {
      const minX = Number(n.min_x ?? 0);
      const minY = Number(n.min_y ?? 0);
      const maxX = Number(n.max_x ?? 0);
      const maxY = Number(n.max_y ?? 0);
      return {
        id: entry.id,
        name: entry.name,
        type: 'zone',
        pos: { x: (minX + maxX) / 2, y: (minY + maxY) / 2, z: 0 },
        rot: { x: 0, y: 0, z: 0 },
        minX,
        minY,
        maxX,
        maxY,
        zoneKind: String(n.zone_kind ?? 'gang'),
        label: String(n.label ?? ''),
      };
    }
    const pos = n.pos ?? { x: 0, y: 0, z: 0 };
    const rotObj =
      typeof n.rot === 'number'
        ? { x: 0, y: 0, z: n.rot }
        : (n.rot ?? { x: 0, y: 0, z: 0 });
    if (type === 'vehicle') {
      return {
        id: entry.id,
        name: entry.name,
        type: 'vehicle',
        model: Number(n.model ?? 400),
        pos,
        rot: rotObj,
        color1: n.color1,
        color2: n.color2,
      };
    }
    if (type === 'spawn') {
      return {
        id: entry.id,
        name: entry.name,
        type: 'spawn',
        skin: Number(n.skin ?? 0),
        pos,
        rot: rotObj,
      };
    }
    if (type === 'object') {
      return { id: entry.id, name: entry.name, type: 'object', model: Number(n.model ?? 0), pos, rot: rotObj };
    }
    return {
      id: entry.id,
      name: entry.name,
      type: type as SceneNode['type'],
      model: Number(n.model ?? 0),
      skin: Number(n.skin ?? 0),
      pos,
      rot: rotObj,
      radius: n.radius !== undefined ? Number(n.radius) : undefined,
      kind: n.kind !== undefined ? String(n.kind) : undefined,
      label: n.label !== undefined ? String(n.label) : n.text !== undefined ? String(n.text) : undefined,
      icon: n.icon !== undefined ? Number(n.icon) : undefined,
      color: n.color !== undefined ? Number(n.color) : undefined,
      width: n.width !== undefined ? Number(n.width) : undefined,
      depth: n.depth !== undefined ? Number(n.depth) : undefined,
      height: n.height !== undefined ? Number(n.height) : undefined,
      exit: n.exit,
    };
  }

  function extractNodes(state: IrState | null): SceneNode[] {
    if (!state) return [];
    return Object.values(state.ir.nodes).map(toSceneNode);
  }

  let catalogPrefs = $derived.by(() => {
    const state = project.state as unknown as {
      ir?: { systems?: { catalog_favorites?: string[]; catalog_recent?: string[] } };
    } | null;
    return {
      favorites: state?.ir?.systems?.catalog_favorites ?? [],
      recent: state?.ir?.systems?.catalog_recent ?? [],
    };
  });
  let stateNodes = $derived.by(() => extractNodes(project.state as IrState | null));
  let selectedEntry = $derived.by(() => {
    const state = project.state as IrState | null;
    if (!selectedId || !state) return null;
    return state.ir.nodes[selectedId] ?? null;
  });
  let selectedNode = $derived.by(() => (selectedEntry ? toSceneNode(selectedEntry) : null));
  let nodeCount = $derived(stateNodes.length);

  $effect(() => {
    if (!sceneReady || !scene) return;
    const nodes = stateNodes;
    const sel = selectedId;
    const armed = pendingPlacement !== null;
    scene.setNodes(nodes, sel);
    scene.setPlacingMode(armed);
  });

  const qualityFa = (q: QualityTier): string => (q === 'low' ? 'سبک' : q === 'medium' ? 'متوسط' : 'بالا');
  const kindLabel = (t: string): string => {
    const labels: Record<string, string> = {
      vehicle: 'ماشین',
      spawn: 'اسپاون',
      object: 'آبجکت',
      pickup: 'پیکاپ',
      checkpoint: 'چک‌پوینت',
      race_checkpoint: 'چک‌پوینت مسابقه',
      map_icon: 'آیکون نقشه',
      text_label_3d: 'لیبل سه‌بعدی',
      enter_exit: 'ورود/خروج',
      teleport: 'تلپورت',
      zone: 'ناحیه',
      interior: 'اینتریور',
      point_of_interest: 'نقطهٔ مهم',
      actor: 'بازیگر',
    };
    return labels[t] ?? 'آیتم';
  };

  function showToast(text: string, kind: 'ok' | 'error' = 'ok') {
    toast = { text, kind };
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = null;
    }, 3600);
  }

  async function runTx(label_fa: string, commands: unknown[]): Promise<boolean> {
    try {
      const res = await postTransaction({ label_fa, actor: 'human', commands });
      if (!res.ok) {
        showToast(res.issues?.[0]?.message_fa ?? res.error ?? 'انجام نشد.', 'error');
        return false;
      }
      project.applyResult(res);
      return true;
    } catch (e) {
      console.error(e);
      showToast('ارتباط با هستهٔ برنامه برقرار نشد.', 'error');
      return false;
    }
  }

  async function runTxWithId(label_fa: string, commands: unknown[]): Promise<boolean> {
    return runTx(label_fa, commands);
  }

  async function placeHit(hit: SearchHit, x: number, y: number): Promise<void> {
    if (!scene) return;
    const z = scene.groundAt(x, y);
    const id = genUuid();
    let command: unknown;
    let label = '';
    if (hit.kind === 'vehicle') {
      command = {
        type: 'place_vehicle',
        id,
        name: hit.name,
        model: Number(hit.id),
        pos: { x, y, z },
        rot: { x: 0, y: 0, z: 0 },
        color1: 0,
        color2: 0,
      };
      label = `گذاشتن ماشین «${hit.name}»`;
    } else if (hit.kind === 'object') {
      command = {
        type: 'place_object',
        id,
        name: hit.name,
        model: Number(hit.id),
        pos: { x, y, z },
        rot: { x: 0, y: 0, z: 0 },
      };
      label = `گذاشتن آبجکت «${hit.name}»`;
    } else {
      return;
    }
    const ok = await runTxWithId(label, [
      command,
      { type: 'catalog_add_recent', key: `${hit.kind}:${hit.id}` },
    ]);
    if (ok) {
      selectedId = id;
      pendingPlacement = null;
    }
  }

  async function placeAtFocus(hit: SearchHit): Promise<void> {
    if (!scene) return;
    const focus = scene.getFocusGroundPoint();
    const n = nodeCount;
    const ox = ((n % 5) - 2) * 9;
    const oy = ((Math.floor(n / 5) % 5) - 2) * 9;
    await placeHit(hit, focus.x + ox, focus.y + oy);
  }

  function armPlacement(hit: SearchHit) {
    pendingPlacement = hit;
    showToast(`روی نقشه کلیک کن تا «${hit.name}» گذاشته بشه؛ Esc برای لغو.`, 'ok');
  }

  function cancelPlacement() {
    pendingPlacement = null;
  }

  function onSearchInput(ev: Event) {
    searchQuery = (ev.currentTarget as HTMLInputElement).value;
    if (searchTimer) clearTimeout(searchTimer);
    searchTimer = setTimeout(() => void runSearch(), 160);
  }

  async function runSearch() {
    const q = searchQuery.trim();
    if (!q) {
      searchResults = [];
      searchError = '';
      return;
    }
    searchBusy = true;
    try {
      const hits = await searchCatalog(q, searchKind, 24);
      searchResults = hits.filter((h) => h.kind === 'object' || h.kind === 'vehicle').slice(0, 18);
      searchError = searchResults.length === 0 ? 'چیزی پیدا نشد؛ اسم دیگه‌ای امتحان کن.' : '';
    } catch (e) {
      console.error(e);
      searchError = 'جستجو انجام نشد.';
    }
    searchBusy = false;
  }

  function setKind(kind: 'all' | 'object' | 'vehicle') {
    searchKind = kind;
    if (searchQuery.trim()) void runSearch();
  }

  function hitKey(hit: SearchHit): string {
    return `${hit.kind}:${hit.id}`;
  }

  function isFavorite(hit: SearchHit): boolean {
    return catalogPrefs.favorites.includes(hitKey(hit));
  }

  async function toggleFavorite(hit: SearchHit) {
    const ok = await runTx(`${isFavorite(hit) ? 'حذف از' : 'افزودن به'} علاقه‌مندی‌ها`, [
      { type: 'catalog_toggle_favorite', key: hitKey(hit) },
    ]);
    if (ok && (searchMode === 'favorites')) void loadSaved('favorites');
  }

  async function loadSaved(mode: 'favorites' | 'recent') {
    searchMode = mode;
    const keys = mode === 'favorites' ? catalogPrefs.favorites : catalogPrefs.recent;
    savedLoading = true;
    try {
      const hits = await Promise.all(
        keys.map(async (key) => {
          const [kind, id] = key.split(':');
          const found = await searchCatalog(id, kind, 1);
          return found[0] ?? null;
        }),
      );
      savedResults = hits.filter((h): h is SearchHit => h !== null);
    } catch (e) {
      console.error(e);
      savedResults = [];
    } finally {
      savedLoading = false;
    }
  }

  async function switchMode(mode: 'search' | 'categories' | 'favorites' | 'recent') {
    if (mode === 'categories') {
      searchMode = 'categories';
      if (categories.length === 0) {
        try {
          categories = await fetchCatalogCategories();
        } catch (e) {
          console.error(e);
        }
      }
      return;
    }
    if (mode === 'favorites' || mode === 'recent') {
      await loadSaved(mode);
      return;
    }
    searchMode = 'search';
    if (searchQuery.trim()) void runSearch();
  }

  async function openCategory(cat: CatalogCategory) {
    searchMode = 'search';
    searchKind = cat.kind === 'vehicle' ? 'vehicle' : 'object';
    searchQuery = cat.query;
    await runSearch();
  }

  async function arrayRowSelected() {
    const node = selectedNode;
    if (!node) return;
    const step = node.type === 'vehicle' ? 6 : node.type === 'zone' ? 20 : 4;
    try {
      const res = await postHelperArray(node.id, 4, { x: step, y: 0, z: 0 });
      if (!res.ok) {
        showToast(res.issues?.[0]?.message_fa ?? res.error ?? 'ساخت ردیف انجام نشد.', 'error');
        return;
      }
      project.applyResult(res);
      showToast(`ردیف ۵تایی از «${node.name}» ساخته شد.`);
    } catch (e) {
      console.error(e);
      showToast('ارتباط با هستهٔ برنامه برقرار نشد.', 'error');
    }
  }

  async function checkSpacing() {
    try {
      const warnings = await fetchSpacingWarnings(2.5);
      if (warnings.length === 0) {
        showToast('فاصلهٔ آیتم‌ها مناسبه؛ تداخلی پیدا نشد.');
      } else {
        showToast(warnings[0].message_fa, 'error');
      }
    } catch (e) {
      console.error(e);
    }
  }

  async function commitMove(id: string, pos: { x: number; y: number; z: number }) {
    const state = project.state as IrState | null;
    const name = state?.ir.nodes[id]?.name ?? 'آیتم';
    const ok = await runTx(`جابه‌جایی «${name}»`, [{ type: 'move_node', id, pos }]);
    if (!ok && scene) scene.setNodes(extractNodes(state), selectedId);
  }

  async function renameSelected(ev: Event) {
    const input = ev.currentTarget as HTMLInputElement;
    const node = selectedNode;
    if (!node) return;
    const name = input.value.trim();
    if (!name) {
      input.value = node.name;
      showToast('اسم نمی‌تونه خالی باشه.', 'error');
      return;
    }
    const ok = await runTx(`تغییر اسم به «${name}»`, [{ type: 'rename_node', id: node.id, name }]);
    if (!ok) input.value = node.name;
  }

  async function moveField(axis: 'x' | 'y' | 'z', ev: Event) {
    const input = ev.currentTarget as HTMLInputElement;
    const node = selectedNode;
    if (!node) return;
    const val = Number(input.value);
    if (!Number.isFinite(val)) {
      input.value = node.pos[axis].toFixed(2);
      showToast('عدد معتبر وارد کن.', 'error');
      return;
    }
    const pos = { ...node.pos, [axis]: val };
    if ((axis === 'x' || axis === 'y') && snapOn && scene) {
      pos.z = scene.groundAt(pos.x, pos.y);
    }
    const ok = await runTx(`جابه‌جایی «${node.name}»`, [{ type: 'move_node', id: node.id, pos }]);
    if (!ok) input.value = node.pos[axis].toFixed(2);
  }

  async function rotateField(ev: Event) {
    const input = ev.currentTarget as HTMLInputElement;
    const node = selectedNode;
    if (!node) return;
    const val = Number(input.value);
    if (!Number.isFinite(val)) {
      input.value = node.rot.z.toFixed(0);
      return;
    }
    const ok = await runTx(`چرخوندن «${node.name}»`, [
      { type: 'rotate_node', id: node.id, rot: { ...node.rot, z: val } },
    ]);
    if (!ok) input.value = node.rot.z.toFixed(0);
  }

  async function rotateSelected(delta: number) {
    const node = selectedNode;
    if (!node) return;
    const z = (((node.rot.z + delta) % 360) + 360) % 360;
    await runTx(`چرخوندن «${node.name}»`, [
      { type: 'rotate_node', id: node.id, rot: { ...node.rot, z } },
    ]);
  }

  async function groundSnapSelected() {
    const node = selectedNode;
    if (!node || !scene) return;
    const z = scene.groundAt(node.pos.x, node.pos.y);
    await runTx(`چسبوندن «${node.name}» به زمین`, [
      { type: 'move_node', id: node.id, pos: { ...node.pos, z } },
    ]);
  }

  async function duplicateSelected() {
    const node = selectedNode;
    if (!node || !scene) return;
    const id = genUuid();
    const x = node.pos.x + 6;
    const y = node.pos.y + 6;
    const z = scene.groundAt(x, y);
    const name = `${node.name} — کپی`;
    let command: unknown;
    if (node.type === 'vehicle') {
      command = {
        type: 'place_vehicle',
        id,
        name,
        model: node.model ?? 400,
        pos: { x, y, z },
        rot: node.rot,
        color1: node.color1 ?? 0,
        color2: node.color2 ?? 0,
      };
    } else if (node.type === 'spawn') {
      command = {
        type: 'place_spawn',
        id,
        name,
        skin: node.skin ?? 0,
        pos: { x, y, z },
        rot: node.rot.z,
      };
    } else {
      command = {
        type: 'place_object',
        id,
        name,
        model: node.model ?? 0,
        pos: { x, y, z },
        rot: node.rot,
      };
    }
    if (node.type !== 'object' && node.type !== 'vehicle' && node.type !== 'spawn') {
      const entry = selectedEntry;
      if (!entry) return;
      const commands = [
        {
          type: 'create_node',
          entry: {
            id,
            name,
            node: entry.node,
            ...(entry.layer ? { layer: entry.layer } : {}),
          },
        },
        { type: 'move_node', id, pos: { x, y, z } },
      ];
      const ok = await runTx(`کپی «${node.name}»`, commands);
      if (ok) selectedId = id;
      return;
    }
    const ok = await runTx(`کپی «${node.name}»`, [command]);
    if (ok) selectedId = id;
  }

  async function deleteSelected() {
    const node = selectedNode;
    if (!node) return;
    const ok = await runTx(`حذف «${node.name}»`, [{ type: 'remove_node', id: node.id }]);
    if (ok) selectedId = null;
  }

  function setSnap(on: boolean) {
    snapOn = on;
    scene?.setSnap(on);
  }

  function onKeydown(ev: KeyboardEvent) {
    const target = ev.target as HTMLElement | null;
    if (target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable)) return;
    const key = ev.key.toLowerCase();
    if ((ev.ctrlKey || ev.metaKey) && key === 'z') {
      ev.preventDefault();
      if (ev.shiftKey) void project.redo();
      else void project.undo();
      return;
    }
    if ((ev.ctrlKey || ev.metaKey) && key === 'y') {
      ev.preventDefault();
      void project.redo();
      return;
    }
    if ((ev.ctrlKey || ev.metaKey) && key === 'd' && selectedId) {
      ev.preventDefault();
      void duplicateSelected();
      return;
    }
    if (!ev.ctrlKey && !ev.metaKey && !ev.altKey) {
      if (key === 'm') {
        ev.preventDefault();
        toggleMeasure();
        return;
      }
      if (key === 'l') {
        ev.preventDefault();
        placeInput?.focus();
        return;
      }
      if (key === 'b') {
        ev.preventDefault();
        saveCameraBookmark();
        return;
      }
      if (key === 'f' && selectedId) {
        ev.preventDefault();
        jumpToNode(selectedId);
        return;
      }
    }
    if (ev.key === 'Escape') {
      if (measureMode) {
        toggleMeasure();
        return;
      }
      if (pendingPlacement) cancelPlacement();
      else if (selectedId) selectedId = null;
      return;
    }
    if ((ev.key === 'Delete' || ev.key === 'Backspace') && selectedId) {
      ev.preventDefault();
      void deleteSelected();
      return;
    }
    if ((key === 'r') && selectedId) {
      void rotateSelected(ev.shiftKey ? -90 : 90);
    }
  }

  onMount(async () => {
    window.addEventListener('keydown', onKeydown);
    void project.refresh();
    if (!canvas || !labelLayer || !minimap) return;
    try {
      progress = 18;
      loadingText = 'گرفتن نقشه و فهرست مکان‌ها…';
      const [places, vector, placements] = await Promise.all([
        fetchPlaces(),
        fetchVector(),
        fetchPlacements(),
      ]);
      if (destroyed) return;
      progress = 48;
      loadingText = 'خوندن ارتفاع زمین…';
      const [hfBytes, maskBytes, landuseMaskBytes] = await Promise.all([
        fetchBinary('/api/map/heightfield.bin'),
        fetchBinary('/api/map/landmask.bin'),
        fetchBinary('/api/map/landuse-mask.bin'),
      ]);
      if (destroyed) return;
      progress = 68;
      loadingText = 'ساختن جزیره و خیابون‌ها…';
      const field = new TerrainField(hfBytes, maskBytes);
      const marks = bookmarkPlaces(places);
      bookmarks = marks;
      allPlaces = places;
      cameraBookmarks = loadCameraBookmarks();
      void fetchCatalogCategories()
        .then((cats) => {
          categories = cats;
        })
        .catch((e) => console.error(e));
      await new Promise((resolve) => setTimeout(resolve, 30));
      if (destroyed) return;
      const t0 = performance.now();
      scene = new SanAndreasScene({
        canvas,
        labelLayer,
        minimap,
        field,
        vector,
        placements,
        landmaskBytes: maskBytes,
        landuseMaskBytes,
        markers: marks,
        onStats: (s) => {
          stats = s;
        },
        onSelect: (id) => {
          selectedId = id;
        },
        onPlaceAt: (x, y) => {
          if (pendingPlacement) void placeHit(pendingPlacement, x, y);
        },
        onMoveCommit: (id, pos) => {
          void commitMove(id, pos);
        },
      });
      scene.onRealMapStats = (s) => {
        if (!realMapStats) return;
        realMapStats = { ...realMapStats, ...s };
      };
      scene.setSnap(snapOn);
      scene.start();
      sceneReady = true;
      console.info(`scene built in ${Math.round(performance.now() - t0)}ms`);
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
    window.removeEventListener('keydown', onKeydown);
    if (toastTimer) clearTimeout(toastTimer);
    if (searchTimer) clearTimeout(searchTimer);
    scene?.dispose();
    scene = null;
    sceneReady = false;
  });

  function flyToPlace(place: Place) {
    activeBookmark = place.id;
    scene?.flyToPlace(place);
  }

  function jumpToNode(id: string) {
    if (!id) return;
    selectedId = id;
    if (!scene?.flyToNode(id)) showToast('این آیتم روی نقشه پیدا نشد.', 'error');
  }

  function saveCameraBookmark() {
    if (!scene) return;
    const pose = scene.getCameraPose();
    const id = genUuid();
    cameraBookmarks = addCameraBookmark(cameraBookmarks, bookmarkName, pose, id);
    saveCameraBookmarks(cameraBookmarks);
    bookmarkName = '';
    showToast('نمای دوربین ذخیره شد.', 'ok');
  }

  function applyCameraBookmark(b: CameraBookmark) {
    scene?.setCameraPose(b.pos, b.target);
    showToast(`نما «${b.name}» اعمال شد.`, 'ok');
  }

  function deleteCameraBookmark(id: string) {
    cameraBookmarks = removeCameraBookmark(cameraBookmarks, id);
    saveCameraBookmarks(cameraBookmarks);
  }

  function toggleMeasure() {
    measureMode = !measureMode;
    if (!measureMode) {
      measurePoints = [];
      measured = null;
      scene?.setMeasurePoints([]);
    }
  }

  function handleMapClick(ev: MouseEvent) {
    if (!measureMode || !scene) return;
    const p = scene.screenToGround(ev.clientX, ev.clientY);
    if (!p) return;
    if (measurePoints.length === 0 || measurePoints.length >= 2) {
      measurePoints = [p];
      measured = null;
    } else {
      const next = [measurePoints[0], p];
      measurePoints = next;
      measured = measureDistance(next[0], next[1]);
    }
    scene.setMeasurePoints(measurePoints);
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

<div class={pendingPlacement !== null ? 'map-wrap placing' : measureMode ? 'map-wrap measuring' : 'map-wrap'}>
  <canvas bind:this={canvas} id="viewport" tabindex="0" aria-label={tr('نقشهٔ سه‌بعدی سن آندریاس', '3D San Andreas map')} onclick={handleMapClick}></canvas>
  <div class="label-layer" bind:this={labelLayer} aria-hidden="true"></div>

  {#if fixtureMode}
    <div class="fixture-banner" dir={lang === 'en' ? 'ltr' : 'rtl'}>{tr('حالت آزمایشی — دادهٔ ساختگی (مش و تکسچر ساختگی)؛ این نصب GTA نیست', 'Fixture mode — synthetic mesh and texture data; this is not a GTA install')}</div>
  {/if}

  <div class="map-meta" dir={lang === 'en' ? 'ltr' : 'rtl'}>
    <div class="meta-title">{tr('سن آندریاس', 'San Andreas')}</div>
    <div class="meta-sub">
      {tr('نقشهٔ زنده', 'Live map')} • {formatCount(nodeCount)} {tr('آیتم روی نقشه', 'items on map')}
      {#if realMapStats}• {formatCount(realMapStats.instances)} {tr('نمونهٔ واقعی GTA', 'real GTA instances')}{/if}
    </div>
  </div>

  <section class="gta-panel" dir={lang === 'en' ? 'ltr' : 'rtl'} aria-label={tr('اتصال به پوشهٔ GTA', 'Connect to GTA folder')}>
    <div class="gta-head">
      <div>
        <strong>{tr('نقشهٔ واقعی از پوشهٔ GTA خودت', 'Real map from your own GTA folder')}</strong>
        <span class="panel-sub">{tr('فقط خواندنی؛ بدون کپی دارایی بازی', 'Read-only; no game assets copied')}</span>
      </div>
      <span class="gta-ro">{tr('فقط خواندنی', 'Read-only')}</span>
    </div>
    <div class="gta-row">
      <input
        class="gta-input"
        dir="ltr"
        type="text"
        placeholder="C:\Games\GTA San Andreas"
        value={gtaPath}
        oninput={(e) => (gtaPath = (e.currentTarget as HTMLInputElement).value)}
        aria-label={tr('مسیر پوشهٔ GTA', 'GTA folder path')}
      />
      <button class="gta-btn" disabled={gtaBusy} onclick={connectGta}>
        {gtaBusy ? tr('داره می‌خونه…', 'Reading…') : tr('اتصال', 'Connect')}
      </button>
    </div>
    <p class="gta-note">
      {tr('داده‌های IDE/IPL و مش‌های DFF از روی فایل‌های خود بازی خونده می‌شن؛ چیزی توی پوشهٔ GTA، مخزن یا خروجی نوشته نمی‌شه.', 'IDE/IPL data and DFF meshes are read from your own game files; nothing is written to the GTA folder, repo or output.')}
    </p>
    {#if gtaError}
      <p class="gta-error" role="alert">{gtaError}</p>
    {/if}
    {#if gtaReport && realMapStats}
      <div class="gta-ok">
        <span>
          {tr('وصل شد', 'Connected')} • {formatCount(realMapStats.models)} {tr('مدل', 'models')} • {formatCount(realMapStats.instances)} {tr('نمونه', 'instances')} •
          {formatCount(realMapStats.triangles)} {tr('مثلث', 'triangles')}
        </span>
        <small>
          IDE {formatCount(gtaReport.ide_files)} • IPL {formatCount(gtaReport.ipl_files)} • IMG
          {formatCount(gtaReport.img_entries)}
        </small>
        {#if realMapStats.pendingTextures > 0}
          <small class="gta-tex">
            خواندن تکسچرهای TXD… ({formatCount(realMapStats.texturedModels)} از {formatCount(realMapStats.models)} مدل)
          </small>
        {:else}
          <small class="gta-tex">
            تکسچر TXD: {formatCount(realMapStats.texturedModels)} از {formatCount(realMapStats.models)} مدل
            {#if realMapStats.missingTextures > 0}
              • {formatCount(realMapStats.missingTextures)} تکسچر پیدا نشد؛ رنگ متریال جایگزین شد
            {:else if realMapStats.texturedModels < realMapStats.models}
              • بقیه با رنگ متریال
            {/if}
          </small>
        {/if}
        {#if realMapStats.skipped > 0}
          <small>{formatCount(realMapStats.skipped)} مدل خونده نشد (فرمت پشتیبانی‌نشده)</small>
        {/if}
        <div class="stream-budget" data-visible-chunks={realMapStats.visibleChunks}>
          <div class="stream-row">
            <span>قطعه‌های در دید</span>
            <b dir="ltr">{formatCount(realMapStats.visibleChunks)} / {formatCount(realMapStats.chunks)}</b>
          </div>
          <div class="budget-track">
            <div class="stream-fill" style={`width:${realMapStats.chunks > 0 ? Math.round((realMapStats.visibleChunks / realMapStats.chunks) * 100) : 0}%`}></div>
          </div>
          <div class="stream-row">
            <span>نمونه‌های در دید</span>
            <b dir="ltr">{formatCount(realMapStats.visibleInstances)} / {formatCount(realMapStats.instances)}</b>
          </div>
          <div class="budget-track">
            <div class="stream-fill" style={`width:${realMapStats.instances > 0 ? Math.round((realMapStats.visibleInstances / realMapStats.instances) * 100) : 0}%`}></div>
          </div>
          <small>
            بُرش استریم {formatCount(realMapStats.streamDistance)} متر • {formatCount(realMapStats.drawCalls)} draw call •
            {formatCount(realMapStats.visibleTriangles)} مثلث در دید
          </small>
        </div>
        <small class="fidelity-line">
          متریال {formatCount(realMapStats.materials)} • تکسچر {formatCount(realMapStats.texturedMaterials)} •
          برش {formatCount(realMapStats.cutoutMaterials)} • ترکیب {formatCount(realMapStats.blendMaterials)} •
          mip تا {formatCount(realMapStats.maxMipLevels)}
          {#if realMapStats.vertexColoredModels > 0}• رنگ رأس فعال{/if}
        </small>
        <div class="fidelity-row">
          <button
            class={colPreviewOn ? 'fid-btn on' : 'fid-btn'}
            aria-pressed={colPreviewOn}
            onclick={toggleColPreview}
          >{tr('پیش‌نمایش برخورد (COL)', 'Collision preview (COL)')}</button>
          <button
            class={nightMode ? 'fid-btn on' : 'fid-btn'}
            aria-pressed={nightMode}
            onclick={toggleNight}
          >{tr('نور شب (تقریبی)', 'Night lighting (approx.)')}</button>
        </div>
        {#if colPreviewInfo}<small class="col-info">{colPreviewInfo}</small>{/if}
        <button class="gta-clear" onclick={disconnectGta}>{tr('برگرد به نقشهٔ پیش‌فرض', 'Back to default map')}</button>
      </div>
    {/if}
  </section>

  <div class="controls-hint" dir={lang === 'en' ? 'ltr' : 'rtl'}>
    <span>{tr('کشیدن: چرخش', 'Drag: orbit')}</span>
    <span>{tr('اسکرول: زوم', 'Scroll: zoom')}</span>
    <span>WASD: {tr('پرواز', 'fly')}</span>
    <span>{tr('دابل‌کلیک: پرش', 'Double-click: jump')}</span>
    <span>R: {tr('چرخش', 'rotate')} • Del: {tr('حذف', 'delete')}</span>
  </div>

  <section class="search-panel" dir={lang === 'en' ? 'ltr' : 'rtl'} aria-label={tr('جستجو و چیدمان', 'Search and placement')}>
    <div class="panel-head">
      <div>
        <strong>{tr('بذار روی نقشه', 'Place on map')}</strong>
        <span class="panel-sub">{tr('دنبال آبجکت یا ماشین بگرد', 'Search objects or vehicles')}</span>
      </div>
      {#if pendingPlacement}
        <button class="mini-btn" onclick={cancelPlacement}>{tr('لغو', 'Cancel')}</button>
      {/if}
    </div>
    <div class="search-row">
      <input
        class="search-input"
        type="search"
        placeholder={tr('مثلاً درخت، دیوار، Infernus', 'e.g. tree, wall, Infernus')}
        value={searchQuery}
        oninput={onSearchInput}
        aria-label={tr('جستجوی کاتالوگ', 'Catalog search')}
      />
      {#if searchBusy}<span class="spinner" aria-hidden="true"></span>{/if}
    </div>
    <div class="mode-tabs" role="tablist" aria-label={tr('حالت کاتالوگ', 'Catalog mode')}>
      <button class={searchMode === 'search' ? 'mode active' : 'mode'} onclick={() => switchMode('search')}>جستجو</button>
      <button class={searchMode === 'categories' ? 'mode active' : 'mode'} onclick={() => switchMode('categories')}>دسته‌بندی</button>
      <button class={searchMode === 'favorites' ? 'mode active' : 'mode'} onclick={() => switchMode('favorites')}>علاقه‌مندی</button>
      <button class={searchMode === 'recent' ? 'mode active' : 'mode'} onclick={() => switchMode('recent')}>اخیر</button>
    </div>
    {#if searchMode === 'search' || searchMode === 'favorites' || searchMode === 'recent'}
      <div class="kind-tabs" role="tablist" aria-label={tr('نوع آیتم', 'Item type')}>
        <button class={searchKind === 'all' ? 'kind active' : 'kind'} onclick={() => setKind('all')}>همه</button>
        <button class={searchKind === 'object' ? 'kind active' : 'kind'} onclick={() => setKind('object')}>آبجکت</button>
        <button class={searchKind === 'vehicle' ? 'kind active' : 'kind'} onclick={() => setKind('vehicle')}>ماشین</button>
      </div>
    {/if}
    {#if pendingPlacement}
      <div class="armed-hint">روی نقشه کلیک کن تا «{pendingPlacement.name}» بذاری • Esc برای لغو</div>
    {/if}
    {#if searchMode === 'categories'}
      <div class="category-grid">
        {#each categories as cat (cat.id)}
          <button class="category-card" onclick={() => openCategory(cat)}>
            <span class="cat-top">
              <span class={cat.kind === 'vehicle' ? 'cat-swatch vehicle' : 'cat-swatch'}></span>
              <strong>{cat.label_fa}</strong>
              <span class="cat-count" dir="ltr">{formatCount(cat.count)}</span>
            </span>
            <span class="cat-preview">
              {#each cat.preview.slice(0, 3) as p (p.id)}
                <span dir="ltr">{p.name}</span>
              {/each}
            </span>
          </button>
        {/each}
        {#if categories.length === 0}
          <p class="search-note">دسته‌ها هنوز آماده نیستن؛ یک لحظه بعد دوباره امتحان کن.</p>
        {/if}
      </div>
    {:else if searchMode === 'favorites' || searchMode === 'recent'}
      {#if savedLoading}
        <p class="search-note">داره لیست رو می‌خونه…</p>
      {:else if savedResults.length === 0}
        <p class="search-note">
          {searchMode === 'favorites' ? 'هنوز چیزی رو ستاره نزدی؛ از نتیجه‌های جستجو ستاره بزن.' : 'هنوز چیزی نذاشتی؛ اولین آیتم که بذاری اینجا میاد.'}
        </p>
      {:else}
        <ul class="results">
          {#each savedResults as hit (`${hit.kind}-${hit.id}`)}
            <li class="result">
              <button class="result-main" onclick={() => armPlacement(hit)} title={tr('بذار روی نقشه', 'Place on map')}>
                <span class="badge">{hit.kind === 'vehicle' ? 'ماشین' : 'آبجکت'}</span>
                <span class="result-name" dir="ltr">{hit.name}</span>
                <span class="result-id" dir="ltr">#{hit.id}</span>
              </button>
              <button class={isFavorite(hit) ? 'result-star on' : 'result-star'} onclick={() => toggleFavorite(hit)} title={tr('علاقه‌مندی', 'Favorite')}>★</button>
              <button class="result-quick" onclick={() => placeAtFocus(hit)} title={tr('بذار وسط صحنه', 'Place at scene center')}>{tr('وسط', 'Center')}</button>
            </li>
          {/each}
        </ul>
      {/if}
    {:else}
      {#if searchError}
        <p class="search-note">{searchError}</p>
      {:else if searchResults.length === 0 && !searchBusy}
        <p class="search-note">اسم آبجکت یا ماشین رو بنویس؛ فارسی هم قبوله.</p>
      {/if}
      {#if searchResults.length > 0}
        <ul class="results">
          {#each searchResults as hit (`${hit.kind}-${hit.id}`)}
            <li class={pendingPlacement?.kind === hit.kind && pendingPlacement?.id === hit.id ? 'result armed' : 'result'}>
              <button class="result-main" onclick={() => armPlacement(hit)} title={tr('بذار روی نقشه', 'Place on map')}>
                <span class="badge">{hit.kind === 'vehicle' ? 'ماشین' : 'آبجکت'}</span>
                <span class="result-name" dir="ltr">{hit.name}</span>
                <span class="result-id" dir="ltr">#{hit.id}</span>
              </button>
              <button class={isFavorite(hit) ? 'result-star on' : 'result-star'} onclick={() => toggleFavorite(hit)} title={tr('علاقه‌مندی', 'Favorite')}>★</button>
              <button class="result-quick" onclick={() => placeAtFocus(hit)} title={tr('بذار وسط صحنه', 'Place at scene center')}>{tr('وسط', 'Center')}</button>
            </li>
          {/each}
        </ul>
      {/if}
    {/if}
  </section>

  {#if selectedNode}
    <aside class="inspector" dir={lang === 'en' ? 'ltr' : 'rtl'} aria-label={tr('ویژگی‌های آیتم انتخاب‌شده', 'Selected item properties')}>
      <div class="panel-head">
        <div>
          <strong>{tr('ویژگی‌ها', 'Properties')}</strong>
          <span class="panel-sub">
            {kindLabel(selectedNode.type)} •
            <span dir="ltr">#{selectedNode.model ?? selectedNode.skin ?? '—'}</span>
          </span>
        </div>
        <button class="mini-btn" onclick={() => (selectedId = null)} aria-label={tr('بستن', 'Close')}>✕</button>
      </div>
      <label class="field">
        <span>{tr('اسم', 'Name')}</span>
        <input value={selectedNode.name} onchange={renameSelected} />
      </label>
      <div class="coord-grid">
        <label class="field">
          <span>X</span>
          <input type="number" step="0.5" value={selectedNode.pos.x.toFixed(2)} onchange={(e) => moveField('x', e)} />
        </label>
        <label class="field">
          <span>Y</span>
          <input type="number" step="0.5" value={selectedNode.pos.y.toFixed(2)} onchange={(e) => moveField('y', e)} />
        </label>
        <label class="field">
          <span>Z</span>
          <input type="number" step="0.5" value={selectedNode.pos.z.toFixed(2)} onchange={(e) => moveField('z', e)} />
        </label>
      </div>
      <label class="field">
        <span>{tr('چرخش (درجه)', 'Rotation (deg)')}</span>
        <input type="number" step="15" value={selectedNode.rot.z.toFixed(0)} onchange={rotateField} />
      </label>
      <label class="check-row">
        <input type="checkbox" checked={snapOn} onchange={(e) => setSnap((e.currentTarget as HTMLInputElement).checked)} />
        <span>{tr('چسبیدن به زمین و شبکهٔ ۱ متری', 'Snap to ground and 1m grid')}</span>
      </label>
      <div class="btn-row">
        <button class="action" onclick={() => rotateSelected(90)}>{tr('۹۰° بچرخون', 'Rotate 90°')}</button>
        <button class="action" onclick={groundSnapSelected}>{tr('بچسبون به زمین', 'Snap to ground')}</button>
      </div>
      <div class="btn-row">
        <button class="action" onclick={duplicateSelected}>{tr('کپی', 'Duplicate')}</button>
        <button class="action danger" onclick={deleteSelected}>{tr('حذف', 'Delete')}</button>
      </div>
      <div class="helper-box">
        <span class="helper-title">{tr('چیدمان سریع', 'Quick array')}</span>
        <div class="btn-row">
          <button class="action" onclick={arrayRowSelected}>{tr('ردیف ۵تایی', 'Row of 5')}</button>
          <button class="action" onclick={checkSpacing}>{tr('بررسی تداخل', 'Check spacing')}</button>
        </div>
      </div>
      <p class="inspector-hint">{tr('با کلیک و کشیدن روی نقشه جابه‌جا کن؛ فلش‌های رنگی برای محورها هستن.', 'Click and drag on the map to move; colored arrows are axes.')}</p>
    </aside>
  {/if}

  <section class="nav-panel" dir={lang === 'en' ? 'ltr' : 'rtl'} aria-label={tr('ناوبری سریع نقشه', 'Quick map navigation')}>
    <div class="nav-head">
      <strong>{tr('ناوبری سریع', 'Quick navigation')}</strong>
      <span class="nav-hint">{tr('L جستجو • M اندازه‌گیری • B ذخیرهٔ نما', 'L search • M measure • B save view')}</span>
    </div>
    <div class="nav-block">
      <input
        bind:this={placeInput}
        class="nav-input place-input"
        type="search"
        placeholder={tr('جستجوی مکان از دادهٔ عمومی… (L)', 'Search places from public data… (L)')}
        aria-label={tr('جستجوی مکان', 'Place search')}
        value={placeQuery}
        oninput={(e) => (placeQuery = (e.currentTarget as HTMLInputElement).value)}
      />
      {#if placeQuery.trim()}
        <div class="place-results">
          {#each placeResults as place (place.id)}
            <button class="place-hit" onclick={() => flyToPlace(place)}>
              <span>{faPlaceName(place.name)}</span>
              <small dir="ltr">{place.category}</small>
            </button>
          {:else}
            <p class="nav-empty">{tr('جایی با این اسم توی دادهٔ عمومی پیدا نشد.', 'No place with this name in the public dataset.')}</p>
          {/each}
        </div>
      {/if}
      <small class="nav-source">{tr('مکان‌ها فقط از دیتاست عمومی پروژه (data/provenance.json)؛ چیزی ساخته نمی‌شه.', 'Places come only from the project public dataset (data/provenance.json); nothing is invented.')}</small>
    </div>
    <div class="nav-block">
      <label class="nav-label" for="node-jump">{tr('پرش به آیتم روی نقشه', 'Jump to item on map')}</label>
      {#if stateNodes.length > 0}
        <select id="node-jump" class="nav-input node-jump" aria-label={tr('پرش به آیتم', 'Jump to item')} onchange={(e) => jumpToNode((e.currentTarget as HTMLSelectElement).value)}>
          <option value="">{tr('انتخاب کن…', 'Choose…')}</option>
          {#each stateNodes as node (node.id)}
            <option value={node.id}>{node.name}</option>
          {/each}
        </select>
      {:else}
        <p class="nav-empty">{tr('هنوز آیتمی روی نقشه نیست.', 'No items on the map yet.')}</p>
      {/if}
    </div>
    <div class="nav-block">
      <div class="nav-row">
        <input
          class="nav-input bookmark-name"
          type="text"
          placeholder={tr('اسم نمای دوربین', 'Camera view name')}
          aria-label={tr('اسم نمای دوربین', 'Camera view name')}
          value={bookmarkName}
          oninput={(e) => (bookmarkName = (e.currentTarget as HTMLInputElement).value)}
        />
        <button class="nav-btn save-bookmark" onclick={saveCameraBookmark}>{tr('ذخیرهٔ نما', 'Save view')}</button>
      </div>
      {#if cameraBookmarks.length > 0}
        <div class="camera-bookmarks">
          {#each cameraBookmarks as b (b.id)}
            <span class="cam-chip">
              <button class="cam-go" onclick={() => applyCameraBookmark(b)} title={tr('پرش به این نما', 'Jump to this view')}>{b.name}</button>
              <button class="cam-del" onclick={() => deleteCameraBookmark(b.id)} aria-label={`${tr('حذف', 'Delete')} ${b.name}`}>✕</button>
            </span>
          {/each}
        </div>
      {:else}
        <p class="nav-empty">{tr('نمای دوربین ذخیره نشده؛ با دکمه یا کلید B ذخیره کن.', 'No saved camera views; save one with the button or B key.')}</p>
      {/if}
    </div>
    <div class="nav-block measure-block">
      <button class={measureMode ? 'nav-btn measure-toggle on' : 'nav-btn measure-toggle'} aria-pressed={measureMode} onclick={toggleMeasure}>
        {measureMode ? tr('اندازه‌گیری فعال — دو نقطه بزن (Esc)', 'Measuring — click two points (Esc)') : tr('اندازه‌گیری فاصله (M)', 'Measure distance (M)')}
      </button>
      {#if measureMode}
        <p class="nav-measure" role="status">
          {#if measured !== null}
            فاصله: <b dir="ltr">{formatDistance(measured)}</b> — برای اندازه‌گیری دوباره کلیک کن.
          {:else if measurePoints.length === 1}
            نقطهٔ دوم را روی نقشه کلیک کن.
          {:else}
            نقطهٔ اول را روی نقشه کلیک کن.
          {/if}
        </p>
      {/if}
    </div>
  </section>

  <div class="minimap-box" dir="ltr">
    <canvas bind:this={minimap} class="minimap" width="360" height="360" aria-label={tr('نقشهٔ کوچک', 'Minimap')}></canvas>
    <div class="minimap-caption" dir={lang === 'en' ? 'ltr' : 'rtl'}>{tr('نقشهٔ کوچک', 'Minimap')}</div>
  </div>

  <nav class="bookmarks" dir={lang === 'en' ? 'ltr' : 'rtl'} aria-label={tr('مکان‌های نقشه', 'Map places')}>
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
    <button class={autoRotate ? 'chip icon active' : 'chip icon'} onclick={toggleAutoRotate} title={tr('چرخش آرام دوربین', 'Slow camera orbit')}>
      {autoRotate ? 'توقف چرخش' : 'چرخش آرام'}
    </button>
  </nav>

  <div class="perf-chip" dir="rtl" title={tr('اندازه‌گیری زندهٔ صحنه', 'Live scene measurement')}>
    <i class={stats.fps >= 28 ? 'dot good' : 'dot warn'}></i>
    <span dir="ltr">{formatCount(Math.round(stats.fps))} fps</span>
    <span>کیفیت {qualityFa(stats.quality)}</span>
  </div>

  {#if toast}
    <div class={toast.kind === 'error' ? 'toast error' : 'toast'} role="status">{toast.text}</div>
  {/if}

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
  .map-wrap.placing canvas#viewport {
    cursor: crosshair;
  }
  .label-layer {
    position: absolute;
    inset: 0;
    pointer-events: none;
    overflow: hidden;
    z-index: 3;
  }
  .fixture-banner {
    position: absolute;
    top: 12px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 6;
    max-width: 460px;
    padding: 6px 12px;
    border-radius: 999px;
    border: 1px solid rgba(246, 196, 83, 0.4);
    background: rgba(54, 40, 14, 0.88);
    color: #ffe1a1;
    font-size: 11px;
    text-align: center;
    backdrop-filter: blur(10px);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35);
  }
  .gta-panel {
    position: absolute;
    top: 74px;
    left: 310px;
    z-index: 5;
    width: 306px;
    background: rgba(9, 15, 25, 0.78);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 16px;
    padding: 11px;
    backdrop-filter: blur(14px);
    box-shadow: 0 14px 38px rgba(0, 0, 0, 0.38);
  }
  .gta-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 8px;
    margin-bottom: 8px;
  }
  .gta-head strong {
    display: block;
    font-size: 12.5px;
    color: #f1f7ff;
  }
  .gta-ro {
    flex-shrink: 0;
    font-size: 9.5px;
    padding: 2px 7px;
    border-radius: 999px;
    background: rgba(84, 220, 208, 0.16);
    color: #a9f4ee;
  }
  .gta-row {
    display: flex;
    gap: 6px;
  }
  .gta-input {
    flex: 1;
    min-width: 0;
    font-family: inherit;
    font-size: 11px;
    padding: 7px 9px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.05);
    color: #eef4fb;
    outline: none;
  }
  .gta-input:focus {
    border-color: rgba(84, 220, 208, 0.55);
  }
  .gta-btn {
    font-family: inherit;
    font-size: 11px;
    border-radius: 9px;
    border: 1px solid rgba(84, 220, 208, 0.35);
    background: rgba(84, 220, 208, 0.16);
    color: #dcfffb;
    padding: 7px 10px;
    cursor: pointer;
    white-space: nowrap;
  }
  .gta-btn:disabled {
    opacity: 0.55;
    cursor: wait;
  }
  .gta-note {
    margin: 7px 0 0;
    font-size: 10px;
    line-height: 1.75;
    color: #8da0b7;
  }
  .gta-error {
    margin: 7px 0 0;
    font-size: 10.5px;
    line-height: 1.75;
    color: #ffc4bd;
    background: rgba(255, 110, 100, 0.09);
    border: 1px solid rgba(255, 120, 110, 0.25);
    border-radius: 9px;
    padding: 6px 8px;
  }
  .gta-ok {
    margin-top: 8px;
    padding: 7px 8px;
    border-radius: 10px;
    border: 1px solid rgba(84, 220, 208, 0.28);
    background: rgba(47, 184, 173, 0.09);
    display: grid;
    gap: 4px;
    font-size: 10.5px;
    color: #c9f7f2;
    line-height: 1.7;
  }
  .gta-ok small {
    color: #8fc9c3;
    font-size: 9.5px;
  }
  .stream-budget {
    display: grid;
    gap: 3px;
    padding: 6px 7px;
    border-radius: 8px;
    border: 1px solid rgba(84, 220, 208, 0.2);
    background: rgba(7, 20, 26, 0.45);
  }
  .stream-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    font-size: 9.5px;
    color: #bfe7e2;
  }
  .budget-track {
    height: 4px;
    border-radius: 99px;
    background: rgba(255, 255, 255, 0.08);
    overflow: hidden;
  }
  .stream-fill {
    height: 100%;
    border-radius: 99px;
    background: linear-gradient(90deg, #2fe0cf, #8ce7d4);
    transition: width 180ms ease;
  }
  .fidelity-line {
    color: #9fd3ce;
    font-size: 9px;
    line-height: 1.6;
  }
  .fidelity-row {
    display: flex;
    gap: 5px;
    flex-wrap: wrap;
  }
  .fid-btn {
    font-family: inherit;
    font-size: 9.5px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.04);
    color: #d6e6f4;
    padding: 4px 7px;
    cursor: pointer;
  }
  .fid-btn.on {
    border-color: rgba(246, 196, 83, 0.6);
    background: rgba(246, 196, 83, 0.16);
    color: #ffe6aa;
  }
  .col-info {
    color: #ffd88a;
    font-size: 9.5px;
  }
  .gta-clear {
    justify-self: start;
    font-family: inherit;
    font-size: 10px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.14);
    background: rgba(255, 255, 255, 0.05);
    color: #d5e0ee;
    padding: 4px 8px;
    cursor: pointer;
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
    bottom: 206px;
    left: 14px;
    z-index: 4;
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    max-width: 270px;
    font-size: 10.5px;
    color: #a8b8cc;
  }
  .controls-hint span {
    background: rgba(8, 14, 23, 0.55);
    border: 1px solid rgba(255, 255, 255, 0.06);
    padding: 3px 8px;
    border-radius: 999px;
    backdrop-filter: blur(8px);
  }
  .search-panel,
  .inspector {
    position: absolute;
    z-index: 5;
    width: 286px;
    background: rgba(9, 15, 25, 0.78);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 16px;
    padding: 11px;
    backdrop-filter: blur(14px);
    box-shadow: 0 14px 38px rgba(0, 0, 0, 0.38);
  }
  .search-panel {
    top: 74px;
    left: 14px;
  }
  .inspector {
    top: 82px;
    right: 14px;
    width: 274px;
  }
  .panel-head {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 8px;
    margin-bottom: 9px;
  }
  .panel-head strong {
    display: block;
    font-size: 13.5px;
    color: #f1f7ff;
  }
  .panel-sub {
    display: block;
    font-size: 10.5px;
    color: #8496ad;
    margin-top: 2px;
  }
  .mini-btn {
    font-family: inherit;
    font-size: 11px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.05);
    color: #d5e0ee;
    padding: 4px 8px;
    cursor: pointer;
  }
  .mini-btn:hover {
    background: rgba(79, 209, 197, 0.14);
  }
  .search-row {
    position: relative;
    display: flex;
    align-items: center;
  }
  .search-input {
    width: 100%;
    font-family: inherit;
    font-size: 12px;
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.11);
    background: rgba(255, 255, 255, 0.05);
    color: #eef4fb;
    outline: none;
  }
  .search-input::placeholder {
    color: #6f8198;
  }
  .search-input:focus {
    border-color: rgba(84, 220, 208, 0.55);
  }
  .spinner {
    position: absolute;
    left: 10px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    border: 2px solid rgba(255, 255, 255, 0.18);
    border-top-color: #5fe3d8;
    animation: spin 0.7s linear infinite;
  }
  .kind-tabs {
    display: flex;
    gap: 5px;
    margin-top: 7px;
  }
  .kind {
    font-family: inherit;
    font-size: 11px;
    padding: 4px 10px;
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.035);
    color: #b8c7da;
    cursor: pointer;
  }
  .kind.active {
    background: rgba(79, 209, 197, 0.16);
    border-color: rgba(84, 220, 208, 0.5);
    color: #dffffb;
  }
  .armed-hint {
    margin-top: 7px;
    font-size: 11px;
    line-height: 1.7;
    color: #ffe6a8;
    background: rgba(246, 196, 83, 0.1);
    border: 1px solid rgba(246, 196, 83, 0.25);
    border-radius: 9px;
    padding: 5px 8px;
  }
  .search-note {
    margin: 9px 2px 0;
    font-size: 11px;
    line-height: 1.8;
    color: #8ea1b8;
  }
  .results {
    list-style: none;
    margin: 9px 0 0;
    padding: 0;
    max-height: 214px;
    overflow-y: auto;
    display: grid;
    gap: 5px;
  }
  .result {
    display: flex;
    gap: 4px;
  }
  .result-main {
    flex: 1;
    min-width: 0;
    font-family: inherit;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.07);
    background: rgba(255, 255, 255, 0.035);
    color: #e4edf8;
    cursor: pointer;
    text-align: right;
  }
  .result.armed .result-main {
    border-color: rgba(246, 196, 83, 0.55);
    background: rgba(246, 196, 83, 0.12);
  }
  .result-main:hover {
    background: rgba(84, 220, 208, 0.11);
    border-color: rgba(84, 220, 208, 0.35);
  }
  .badge {
    flex-shrink: 0;
    font-size: 9.5px;
    padding: 2px 6px;
    border-radius: 999px;
    background: rgba(84, 220, 208, 0.14);
    color: #9befE6;
  }
  .result-name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 11.5px;
    direction: ltr;
    text-align: left;
  }
  .result-id {
    flex-shrink: 0;
    font-size: 10px;
    color: #7d90a8;
  }
  .result-quick {
    font-family: inherit;
    font-size: 10.5px;
    flex-shrink: 0;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.04);
    color: #cbd8e8;
    padding: 0 7px;
    cursor: pointer;
  }
  .result-quick:hover {
    background: rgba(79, 209, 197, 0.14);
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin-bottom: 8px;
    font-size: 10.5px;
    color: #8ea1b8;
  }
  .field input {
    font-family: inherit;
    font-size: 12px;
    padding: 6px 8px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(255, 255, 255, 0.045);
    color: #eef4fb;
    direction: ltr;
    text-align: left;
    width: 100%;
    box-sizing: border-box;
  }
  .field input:focus {
    outline: none;
    border-color: rgba(84, 220, 208, 0.55);
  }
  .coord-grid {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 6px;
  }
  .check-row {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 11px;
    color: #b9c8da;
    margin: 2px 0 9px;
    cursor: pointer;
  }
  .btn-row {
    display: flex;
    gap: 6px;
    margin-bottom: 6px;
  }
  .action {
    flex: 1;
    font-family: inherit;
    font-size: 11px;
    padding: 7px 6px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.09);
    background: rgba(255, 255, 255, 0.045);
    color: #dbe6f4;
    cursor: pointer;
    transition: transform 150ms ease, background 150ms ease;
  }
  .action:hover {
    background: rgba(84, 220, 208, 0.13);
    transform: translateY(-1px);
  }
  .action.danger {
    color: #ffb4ad;
    border-color: rgba(255, 120, 110, 0.28);
    background: rgba(255, 110, 100, 0.08);
  }
  .action.danger:hover {
    background: rgba(255, 110, 100, 0.18);
  }
  .inspector-hint {
    margin: 4px 0 0;
    font-size: 10px;
    line-height: 1.7;
    color: #7d90a8;
  }
  .mode-tabs {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
    margin-top: 8px;
  }
  .mode {
    font-family: inherit;
    font-size: 9.5px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.035);
    color: #a8b9cd;
    padding: 4px 2px;
    cursor: pointer;
    transition: background 150ms ease, border-color 150ms ease;
  }
  .mode:hover {
    border-color: rgba(84, 220, 208, 0.3);
  }
  .mode.active {
    background: rgba(84, 220, 208, 0.14);
    border-color: rgba(84, 220, 208, 0.42);
    color: #e7fffc;
  }
  .category-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
    margin-top: 9px;
    max-height: 250px;
    overflow-y: auto;
    padding-inline-end: 2px;
  }
  .category-card {
    font-family: inherit;
    text-align: right;
    border-radius: 10px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.035);
    color: #dbe7f4;
    padding: 7px 8px;
    cursor: pointer;
    display: grid;
    gap: 5px;
    transition: transform 150ms ease, border-color 150ms ease;
  }
  .category-card:hover {
    transform: translateY(-1px);
    border-color: rgba(84, 220, 208, 0.35);
  }
  .cat-top {
    display: flex;
    align-items: center;
    gap: 5px;
    font-size: 10.5px;
  }
  .cat-top strong {
    flex: 1;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .cat-swatch {
    width: 9px;
    height: 9px;
    border-radius: 2px;
    background: linear-gradient(135deg, #4fd1c5, #3c8ce7);
    flex-shrink: 0;
  }
  .cat-swatch.vehicle {
    background: linear-gradient(135deg, #f6c453, #e58b5b);
  }
  .cat-count {
    font-size: 9px;
    color: #8fa3ba;
  }
  .cat-preview {
    display: grid;
    gap: 1px;
    font-size: 8.5px;
    color: #7f93aa;
    overflow: hidden;
  }
  .cat-preview span {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .result-star {
    font-family: inherit;
    font-size: 12px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.035);
    color: #75869b;
    border-radius: 8px;
    padding: 3px 6px;
    cursor: pointer;
  }
  .result-star.on {
    color: #f6c453;
    border-color: rgba(246, 196, 83, 0.4);
    background: rgba(246, 196, 83, 0.12);
  }
  .helper-box {
    margin-top: 8px;
    padding: 7px 8px;
    border-radius: 10px;
    border: 1px solid rgba(84, 220, 208, 0.2);
    background: rgba(84, 220, 208, 0.05);
  }
  .helper-title {
    font-size: 10px;
    color: #9be7c4;
  }
  .nav-panel {
    position: absolute;
    top: 12px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 5;
    width: 368px;
    max-width: calc(100vw - 420px);
    background: rgba(9, 15, 25, 0.8);
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 16px;
    padding: 9px 10px;
    backdrop-filter: blur(14px);
    box-shadow: 0 14px 38px rgba(0, 0, 0, 0.38);
    display: grid;
    gap: 7px;
  }
  .nav-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 11.5px;
  }
  .nav-hint {
    font-size: 9px;
    color: #7f93aa;
    direction: ltr;
  }
  .nav-block {
    display: grid;
    gap: 4px;
  }
  .nav-row {
    display: flex;
    gap: 5px;
  }
  .nav-input {
    font-family: inherit;
    font-size: 10.5px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(255, 255, 255, 0.05);
    color: #e6eef8;
    padding: 6px 8px;
    width: 100%;
    min-width: 0;
  }
  .nav-label {
    font-size: 9.5px;
    color: #8da0b7;
  }
  .nav-btn {
    font-family: inherit;
    font-size: 10px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.05);
    color: #dfe9f5;
    padding: 6px 9px;
    cursor: pointer;
    white-space: nowrap;
  }
  .nav-btn.on {
    border-color: rgba(246, 196, 83, 0.6);
    background: rgba(246, 196, 83, 0.16);
    color: #ffe6aa;
  }
  .place-results {
    display: grid;
    gap: 3px;
    max-height: 150px;
    overflow: auto;
  }
  .place-hit {
    font-family: inherit;
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    font-size: 10px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.07);
    background: rgba(255, 255, 255, 0.035);
    color: #dbe7f4;
    padding: 5px 8px;
    cursor: pointer;
  }
  .place-hit small {
    color: #7f93aa;
    font-size: 8.5px;
  }
  .nav-empty,
  .nav-source {
    margin: 0;
    font-size: 9px;
    line-height: 1.6;
    color: #7f93aa;
  }
  .camera-bookmarks {
    display: flex;
    flex-wrap: wrap;
    gap: 4px;
  }
  .cam-chip {
    display: inline-flex;
    border-radius: 8px;
    overflow: hidden;
    border: 1px solid rgba(84, 220, 208, 0.3);
    background: rgba(47, 184, 173, 0.1);
  }
  .cam-go,
  .cam-del {
    font-family: inherit;
    border: 0;
    background: transparent;
    color: #d9fffa;
    font-size: 9.5px;
    padding: 4px 7px;
    cursor: pointer;
  }
  .cam-del {
    color: #ffb4ac;
    border-inline-start: 1px solid rgba(255, 255, 255, 0.1);
  }
  .nav-measure {
    margin: 0;
    font-size: 9.5px;
    color: #ffe0a3;
  }
  .map-wrap.measuring #viewport {
    cursor: crosshair;
  }
  @media (max-width: 1100px) {
    .nav-panel {
      width: 300px;
      max-width: calc(100vw - 330px);
    }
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
  .toast {
    position: absolute;
    top: 14px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 9;
    background: rgba(13, 30, 27, 0.94);
    border: 1px solid rgba(84, 220, 208, 0.4);
    color: #d8fffa;
    font-size: 12px;
    padding: 8px 14px;
    border-radius: 12px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.35);
    max-width: 70%;
    text-align: center;
    line-height: 1.8;
  }
  .toast.error {
    background: rgba(38, 17, 17, 0.95);
    border-color: rgba(255, 120, 110, 0.45);
    color: #ffd7d2;
  }
  .loading-layer,
  .error-layer {
    position: absolute;
    inset: 0;
    z-index: 12;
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
  @keyframes spin {
    to { transform: rotate(360deg); }
  }
  @media (max-width: 980px) {
    .search-panel,
    .inspector {
      width: 240px;
    }
    .controls-hint {
      display: none;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .loader-logo,
    .spinner {
      animation: none !important;
    }
    .loader-fill,
    .chip,
    .action {
      transition: none !important;
    }
  }
</style>
