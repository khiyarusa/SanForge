import { describe, expect, it } from 'vitest';
import { classifyTextureAlpha } from './api';

function rgba(rows: [number, number, number, number][]): Uint8Array {
  const out = new Uint8Array(rows.length * 4);
  rows.forEach((p, i) => out.set(p, i * 4));
  return out;
}

describe('classifyTextureAlpha', () => {
  it('treats fully opaque textures as opaque', () => {
    expect(classifyTextureAlpha(rgba(Array.from({ length: 16 }, () => [10, 20, 30, 255])))).toBe(
      'opaque',
    );
  });

  it('treats hard-edged transparency as cutout', () => {
    const rows: [number, number, number, number][] = [
      [10, 20, 30, 255],
      [0, 0, 0, 0],
      [10, 20, 30, 255],
      [0, 0, 0, 0],
    ];
    expect(classifyTextureAlpha(rgba(rows))).toBe('cutout');
  });

  it('treats many semi-transparent pixels as blend', () => {
    const rows: [number, number, number, number][] = [
      [10, 20, 30, 255],
      [10, 20, 30, 128],
      [10, 20, 30, 90],
      [10, 20, 30, 40],
    ];
    expect(classifyTextureAlpha(rgba(rows))).toBe('blend');
  });
});
