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
    nodes: Record<string, { id: string; name: string; node: Record<string, unknown> }>;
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

export interface RealGtaModel {
  name: string;
  txd_name: string | null;
  texture_name: string | null;
  color: [number, number, number, number];
  vertices: [number, number, number][];
  normals: [number, number, number][];
  uvs: [number, number][];
  triangles: [number, number, number][];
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
