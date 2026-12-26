import { describe, expect, it } from 'vitest';
import type { Place } from '../api';
import {
  addCameraBookmark,
  formatDistance,
  loadCameraBookmarks,
  MAX_CAMERA_BOOKMARKS,
  measureDistance,
  removeCameraBookmark,
  saveCameraBookmarks,
  searchPlaces,
} from './nav';

const places: Place[] = [
  { id: 'p1', name: 'Los Santos', category: 'city', city: 'Los Santos', x: 100, y: 200, z: 10, rot: 0 },
  { id: 'p2', name: 'San Fierro', category: 'city', city: 'San Fierro', x: -100, y: 200, z: 10, rot: 0 },
  { id: 'p3', name: 'Mount Chiliad', category: 'landmark', city: 'Red County', x: -200, y: -100, z: 500, rot: 0 },
];

describe('navigation helpers (stage 65)', () => {
  it('searches dataset places by English and Persian names without inventing places', () => {
    expect(searchPlaces(places, 'san').map((p) => p.id)).toEqual(['p2', 'p1']);
    expect(searchPlaces(places, 'لوس').map((p) => p.id)).toEqual(['p1']);
    expect(searchPlaces(places, 'landmark').map((p) => p.id)).toEqual(['p3']);
    expect(searchPlaces(places, 'zzz-not-there')).toEqual([]);
    expect(searchPlaces(places, '', 2)).toHaveLength(2);
  });

  it('measures world distance and formats metres/kilometres', () => {
    expect(measureDistance({ x: 0, y: 0, z: 0 }, { x: 300, y: 400, z: 99 })).toBeCloseTo(500);
    expect(formatDistance(420)).toBe('420 m');
    expect(formatDistance(1500)).toBe('1.50 km');
    expect(formatDistance(Number.NaN)).toBe('—');
  });

  it('caps camera bookmarks at 5 and persists valid entries only', () => {
    let list = addCameraBookmark([], 'A', { pos: [1, 2, 3], target: [0, 0, 0] }, 'b0');
    for (let i = 1; i <= 7; i += 1) {
      list = addCameraBookmark(list, `B${i}`, { pos: [i, 0, 0], target: [0, 0, 0] }, `b${i}`);
    }
    expect(list).toHaveLength(MAX_CAMERA_BOOKMARKS);
    expect(list[0].id).toBe('b3');
    expect(removeCameraBookmark(list, 'b5')).toHaveLength(4);
    const store = new Map<string, string>();
    const storage = {
      getItem: (k: string) => store.get(k) ?? null,
      setItem: (k: string, v: string) => void store.set(k, v),
    };
    saveCameraBookmarks(list, storage);
    expect(loadCameraBookmarks(storage)).toEqual(list);
    store.set('sanforge.cameraBookmarks.v1', '{broken json');
    expect(loadCameraBookmarks(storage)).toEqual([]);
    store.set('sanforge.cameraBookmarks.v1', JSON.stringify([{ id: 'x', name: 'bad', pos: [1, 2] }]));
    expect(loadCameraBookmarks(storage)).toEqual([]);
  });
});
