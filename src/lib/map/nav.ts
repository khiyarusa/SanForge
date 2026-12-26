// Stage 65: pure navigation helpers (place search from the open dataset,
// distance measuring, camera bookmarks). No invented places or coordinates.
import type { Place } from '../api';
import { faPlaceName } from '../places';

export interface CameraBookmark {
  id: string;
  name: string;
  pos: [number, number, number];
  target: [number, number, number];
}

export interface WorldPoint {
  x: number;
  y: number;
  z: number;
}

const BOOKMARK_KEY = 'sanforge.cameraBookmarks.v1';
export const MAX_CAMERA_BOOKMARKS = 5;

/** Searches the place list loaded from the public dataset (name/city/category). */
export function searchPlaces(places: Place[], query: string, limit = 8): Place[] {
  const q = query.trim().toLowerCase();
  if (!q) return places.slice(0, limit);
  const fa = (name: string) => faPlaceName(name).toLowerCase();
  const scored: { place: Place; score: number }[] = [];
  for (const place of places) {
    const name = place.name.toLowerCase();
    const nameFa = fa(place.name);
    const city = place.city.toLowerCase();
    const category = place.category.toLowerCase();
    let score = -1;
    if (name.startsWith(q) || nameFa.startsWith(q)) score = 0;
    else if (name.includes(q) || nameFa.includes(q)) score = 1;
    else if (city.includes(q) || category.includes(q)) score = 2;
    if (score >= 0) scored.push({ place, score });
  }
  scored.sort((a, b) => a.score - b.score || a.place.name.localeCompare(b.place.name));
  return scored.slice(0, limit).map((x) => x.place);
}

/** Horizontal world distance in metres (GTA world units are metres). */
export function measureDistance(a: WorldPoint, b: WorldPoint): number {
  return Math.hypot(a.x - b.x, a.y - b.y);
}

export function formatDistance(meters: number): string {
  if (!Number.isFinite(meters) || meters < 0) return '—';
  if (meters >= 1000) return `${(meters / 1000).toFixed(2)} km`;
  return `${Math.round(meters)} m`;
}

export function addCameraBookmark(
  list: CameraBookmark[],
  name: string,
  pose: { pos: [number, number, number]; target: [number, number, number] },
  id: string,
): CameraBookmark[] {
  const cleanName = name.trim() || `نمای ${list.length + 1}`;
  const next = [...list, { id, name: cleanName, pos: [...pose.pos] as [number, number, number], target: [...pose.target] as [number, number, number] }];
  return next.slice(-MAX_CAMERA_BOOKMARKS);
}

export function removeCameraBookmark(list: CameraBookmark[], id: string): CameraBookmark[] {
  return list.filter((b) => b.id !== id);
}

export function loadCameraBookmarks(storage: Pick<Storage, 'getItem'> | null = typeof localStorage !== 'undefined' ? localStorage : null): CameraBookmark[] {
  if (!storage) return [];
  try {
    const raw = storage.getItem(BOOKMARK_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) return [];
    return parsed
      .filter((b): b is CameraBookmark => {
        if (!b || typeof b !== 'object') return false;
        const x = b as Partial<CameraBookmark>;
        return (
          typeof x.id === 'string' &&
          typeof x.name === 'string' &&
          Array.isArray(x.pos) &&
          x.pos.length === 3 &&
          x.pos.every((n) => typeof n === 'number' && Number.isFinite(n)) &&
          Array.isArray(x.target) &&
          x.target.length === 3 &&
          x.target.every((n) => typeof n === 'number' && Number.isFinite(n))
        );
      })
      .slice(-MAX_CAMERA_BOOKMARKS);
  } catch {
    return [];
  }
}

export function saveCameraBookmarks(list: CameraBookmark[], storage: Pick<Storage, 'setItem'> | null = typeof localStorage !== 'undefined' ? localStorage : null): void {
  if (!storage) return;
  try {
    storage.setItem(BOOKMARK_KEY, JSON.stringify(list.slice(-MAX_CAMERA_BOOKMARKS)));
  } catch {
    // quota / privacy mode — bookmarks stay in memory only
  }
}
