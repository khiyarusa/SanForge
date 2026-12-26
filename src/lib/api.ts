// Thin API bridge to the Rust core. In Tauri the same commands are exposed
// over IPC; in browser/headless mode the dev server (crates/server) serves
// these JSON endpoints from the identical Rust core.

export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

export interface Place {
  id: string;
  name: string;
  category: string;
  city: string;
  x: number;
  y: number;
  z: number;
  rot: number;
}

export interface VectorData {
  transform: string;
  /** layer -> shapes; shape = contours; contour = [x, y] world points. */
  layers: Record<string, number[][][][]>;
}

export interface MapBuilding {
  pts: number[][];
  cx: number;
  cy: number;
  kind: string;
  name?: string;
}

export interface MapPlacements {
  transform: string;
  buildings: MapBuilding[];
  trees: { x: number; y: number }[];
  landuse: { kind: string; pts: number[][] }[];
  pois: { x: number; y: number; category: string; name?: string }[];
}

export interface SearchHit {
  kind: string;
  id: string;
  name: string;
  category?: string;
  width?: number;
  length?: number;
  height?: number;
  x?: number;
  y?: number;
  z?: number;
}

export interface Issue {
  code: string;
  message_fa: string;
  node?: string;
}

export interface HistoryEntry {
  id: string;
  label_fa: string;
  actor: 'human' | 'ai';
  ts_ms: number;
  commands: unknown[];
  inverses: unknown[];
  affected: string[];
}

export interface ProjectState {
  ir: {
    version: number;
    project: { name: string; target: string; database: string };
    nodes: Record<string, { id: string; name: string; node: Record<string, unknown>; layer?: string }>;
    systems?: Record<string, unknown>;
  };
  can_undo: boolean;
  can_redo: boolean;
  undo_label_fa: string | null;
  redo_label_fa: string | null;
  history: HistoryEntry[];
}

export interface TransactionResult {
  ok: boolean;
  state?: ProjectState;
  changes?: { tx_id: string; label_fa: string; affected: string[]; can_undo: boolean; can_redo: boolean };
  issues?: Issue[];
  error?: string;
}

async function getJson<T>(url: string): Promise<T> {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`${url} → ${res.status}`);
  return (await res.json()) as T;
}

export async function fetchVector(): Promise<VectorData> {
  return getJson<VectorData>('/api/map/vector');
}

export async function fetchPlaces(): Promise<Place[]> {
  return getJson<Place[]>('/api/catalog/places');
}

export async function fetchPlacements(): Promise<MapPlacements> {
  return getJson<MapPlacements>('/api/map/placements');
}

export async function fetchBinary(url: string): Promise<Uint8Array> {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`${url} → ${res.status}`);
  return new Uint8Array(await res.arrayBuffer());
}

export async function fetchState(): Promise<ProjectState> {
  return getJson<ProjectState>('/api/state');
}

export async function postTransaction(payload: {
  label_fa: string;
  actor: 'human' | 'ai';
  commands: unknown[];
}): Promise<TransactionResult> {
  const res = await fetch('/api/transaction', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(payload),
  });
  return (await res.json()) as TransactionResult;
}

export async function postUndo(): Promise<TransactionResult> {
  const res = await fetch('/api/undo', { method: 'POST' });
  return (await res.json()) as TransactionResult;
}

export async function postRedo(): Promise<TransactionResult> {
  const res = await fetch('/api/redo', { method: 'POST' });
  return (await res.json()) as TransactionResult;
}

export interface ExportFile {
  path: string;
  content: string;
}

export interface ExportResult {
  ok: boolean;
  target?: string;
  gamemode?: string;
  files?: ExportFile[];
  manifest?: Record<string, unknown>;
  issues?: Issue[];
  error?: string;
}

export async function runExport(target: 'openmp' | 'classic'): Promise<ExportResult> {
  const res = await fetch('/api/export', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ target }),
  });
  return (await res.json()) as ExportResult;
}

export interface BootReport {
  target: string;
  ok: boolean;
  message_fa: string;
  compile_ok: boolean;
  compile_warnings: string[];
  compile_excerpt: string[];
  boot_ok: boolean;
  log_excerpt: string[];
  versions: Record<string, string>;
  duration_ms: number;
}

export async function runBootTest(target: 'openmp' | 'classic'): Promise<BootReport> {
  const res = await fetch('/api/boot-test', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ target }),
  });
  return (await res.json()) as BootReport;
}

export async function searchCatalog(q: string, kind = 'all', limit = 24): Promise<SearchHit[]> {
  const url = `/api/catalog/search?q=${encodeURIComponent(q)}&kind=${encodeURIComponent(kind)}&limit=${limit}`;
  return getJson<SearchHit[]>(url);
}

export interface GtaFolderReport {
  root: string;
  has_gta_dat: boolean;
  has_gta3_img: boolean;
  ide_files: number;
  ipl_files: number;
  img_entries: number;
  valid: boolean;
  problems: string[];
}

export interface RealGtaMaterial {
  color: [number, number, number, number];
  texture_name: string | null;
  triangles: [number, number, number][];
}

export interface RealGtaModel {
  name: string;
  txd_name: string | null;
  texture_name: string | null;
  color: [number, number, number, number];
  vertices: [number, number, number][];
  normals: [number, number, number][];
  uvs: [number, number][];
  triangles: [number, number, number][];
  materials?: RealGtaMaterial[];
  vertex_colors?: [number, number, number, number][];
}

export interface RealGtaInstance {
  model: string;
  pos: [number, number, number];
  quat: [number, number, number, number];
  rot_deg: [number, number, number];
  interior: number;
  lod: number;
}

export interface RealGtaMap {
  source: string;
  read_only: boolean;
  root: string;
  report: GtaFolderReport;
  ide_objects: number;
  ipl_instances: number;
  used_models: number;
  skipped_models: number;
  models: RealGtaModel[];
  instances: RealGtaInstance[];
  instances_total: number;
  instances_truncated: boolean;
}

export async function connectGtaFolder(
  path: string,
): Promise<{ ok: boolean; report?: GtaFolderReport; error?: string }> {
  const res = await fetch('/api/gta/connect', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ path }),
  });
  return (await res.json()) as { ok: boolean; report?: GtaFolderReport; error?: string };
}

export async function loadGtaRealMap(
  path: string,
  maxInstances = 1200,
  maxModels = 64,
): Promise<{ ok: boolean; map?: RealGtaMap; error?: string }> {
  const res = await fetch('/api/gta/real-map', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ path, max_instances: maxInstances, max_models: maxModels }),
  });
  return (await res.json()) as { ok: boolean; map?: RealGtaMap; error?: string };
}

export interface GtaTexture {
  name: string;
  width: number;
  height: number;
  hasAlpha: boolean;
  format: string;
  levels: number;
  cached: boolean;
  /** Row-major RGBA8, top-left origin. */
  rgba: Uint8Array;
  alphaMode: 'opaque' | 'cutout' | 'blend';
}

export function classifyTextureAlpha(rgba: Uint8Array): GtaTexture['alphaMode'] {
  let opaque = 0;
  let cut = 0;
  let blend = 0;
  for (let i = 3; i < rgba.length; i += 4) {
    const a = rgba[i];
    if (a >= 250) opaque += 1;
    else if (a <= 8) cut += 1;
    else blend += 1;
  }
  if (cut === 0 && blend === 0) return 'opaque';
  const total = opaque + cut + blend;
  // Mostly hard-edged transparency = cutout (trees/fences); many mid alphas = blended.
  if (blend > total * 0.25) return 'blend';
  return 'cutout';
}

/** Fetches one decoded TXD texture (RGBA8) from the read-only GTA endpoint.
 * Returns null for a missing/unsupported texture so the caller can fall back
 * to the DFF material colour. */
export async function fetchGtaTexture(
  path: string,
  txd: string,
  texture: string,
): Promise<GtaTexture | null> {
  const url = `/api/gta/texture?path=${encodeURIComponent(path)}&txd=${encodeURIComponent(txd)}&texture=${encodeURIComponent(texture)}`;
  let res: Response;
  try {
    res = await fetch(url);
  } catch {
    return null;
  }
  if (!res.ok) return null;
  const width = Number(res.headers.get('X-Texture-Width') ?? 0);
  const height = Number(res.headers.get('X-Texture-Height') ?? 0);
  if (!Number.isFinite(width) || !Number.isFinite(height) || width <= 0 || height <= 0) return null;
  const buffer = new Uint8Array(await res.arrayBuffer());
  if (buffer.length !== width * height * 4) return null;
  const alphaValues = Number(res.headers.get('X-Texture-Has-Alpha') ?? '0') !== 0;
  const headerAlpha = res.headers.get('X-Texture-Alpha-Mode');
  const alphaMode =
    headerAlpha === 'opaque' || headerAlpha === 'cutout' || headerAlpha === 'blend'
      ? headerAlpha
      : classifyTextureAlpha(buffer);
  return {
    name: res.headers.get('X-Texture-Name') ?? texture,
    width,
    height,
    hasAlpha: alphaValues,
    format: res.headers.get('X-Texture-Format') ?? '',
    levels: Number(res.headers.get('X-Texture-Levels') ?? '1'),
    cached: Number(res.headers.get('X-Texture-Cached') ?? '0') !== 0,
    rgba: buffer,
    alphaMode,
  };
}

export interface GtaColBounds {
  version: string;
  model_id: number;
  name: string;
  min: [number, number, number];
  max: [number, number, number];
  center: [number, number, number];
  radius: number;
}

export async function fetchGtaColBounds(
  path: string,
  name: string,
): Promise<{ ok: boolean; bounds?: GtaColBounds; error?: string }> {
  const url = `/api/gta/col?path=${encodeURIComponent(path)}&name=${encodeURIComponent(name)}`;
  try {
    const res = await fetch(url);
    return (await res.json()) as { ok: boolean; bounds?: GtaColBounds; error?: string };
  } catch {
    return { ok: false, error: 'fetch failed' };
  }
}

export async function validateProject(): Promise<{ ok: boolean; issues: Issue[] }> {
  const res = await fetch('/api/validation');
  return (await res.json()) as { ok: boolean; issues: Issue[] };
}

export async function simulateEconomy(players = 10): Promise<Record<string, unknown>> {
  return getJson<Record<string, unknown>>(`/api/economy/simulate?players=${players}`);
}

export function newUuid(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') return crypto.randomUUID();
  const bytes = new Uint8Array(16);
  if (typeof crypto !== 'undefined' && crypto.getRandomValues) crypto.getRandomValues(bytes);
  else for (let i = 0; i < 16; i += 1) bytes[i] = Math.floor(Math.random() * 256);
  bytes[6] = (bytes[6] & 0x0f) | 0x40;
  bytes[8] = (bytes[8] & 0x3f) | 0x80;
  const hex = [...bytes].map((b) => b.toString(16).padStart(2, '0')).join('');
  return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
}

export interface CatalogCategory {
  id: string;
  label_fa: string;
  kind: string;
  query: string;
  count: number;
  preview: SearchHit[];
}

export async function fetchCatalogCategories(): Promise<CatalogCategory[]> {
  return getJson<CatalogCategory[]>('/api/catalog/categories');
}

export interface HelperResult extends TransactionResult {}

export async function postHelperArray(
  source: string,
  count = 4,
  offset: Vec3 = { x: 5, y: 0, z: 0 },
): Promise<HelperResult> {
  const res = await fetch('/api/helpers/array', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ source, count, offset }),
  });
  return (await res.json()) as HelperResult;
}

export async function postHelperAlign(
  ids: string[],
  axis: 'x' | 'y' | 'z',
  mode: 'min' | 'max' | 'center',
): Promise<HelperResult> {
  const res = await fetch('/api/helpers/align', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ ids, axis, mode }),
  });
  return (await res.json()) as HelperResult;
}

export async function postHelperDistribute(ids: string[], axis: 'x' | 'y' | 'z'): Promise<HelperResult> {
  const res = await fetch('/api/helpers/distribute', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ ids, axis }),
  });
  return (await res.json()) as HelperResult;
}

export async function fetchSpacingWarnings(min = 2.5, ids?: string[]): Promise<Issue[]> {
  const url = ids?.length
    ? `/api/helpers/spacing?min=${min}&ids=${encodeURIComponent(ids.join(','))}`
    : `/api/helpers/spacing?min=${min}`;
  const res = await getJson<{ ok: boolean; warnings: Issue[] }>(url);
  return res.warnings ?? [];
}

export interface TemplateInfo {
  id: string;
  name_fa: string;
  category_fa: string;
  description_fa: string;
  steps_fa: string[];
}

export async function fetchTemplates(): Promise<TemplateInfo[]> {
  const res = await getJson<{ ok: boolean; templates: TemplateInfo[] }>('/api/templates');
  return res.templates;
}

export async function applyTemplate(id: string): Promise<TransactionResult & { applied?: boolean }> {
  const res = await fetch('/api/templates/apply', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ id }),
  });
  return (await res.json()) as TransactionResult & { applied?: boolean };
}
