import type { Place } from './api';

const FA_NAMES: Record<string, string> = {
  'Los Santos': 'لوس سانتوس',
  'San Fierro': 'سن فیرو',
  'Las Venturas': 'لاس ونتوراس',
  'Mount Chiliad': 'کوه چیلیاد',
  Ganton: 'گنتون',
};

export function faPlaceName(name: string): string {
  return FA_NAMES[name] ?? name;
}

/** Bookmark markers: extracted city + landmark places, in a stable display order. */
export function bookmarkPlaces(places: Place[]): Place[] {
  const order = ['Los Santos', 'San Fierro', 'Las Venturas', 'Mount Chiliad'];
  const picked: Place[] = [];
  for (const name of order) {
    const p = places.find((x) => x.name === name);
    if (p) picked.push(p);
  }
  const ganton = places.find((x) => /ganton/i.test(x.name));
  if (ganton) picked.push({ ...ganton, id: 'bookmark-ganton', name: 'Ganton' });
  return picked;
}
