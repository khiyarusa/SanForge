import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import type { MapPlacements } from '../api';

const placements = JSON.parse(
  readFileSync(join(process.cwd(), 'data/map/placements.json'), 'utf8'),
) as MapPlacements;

describe('real map placements (OSAM, CC-BY-SA-3.0)', () => {
  it('contains only real mapped footprints and trees', () => {
    expect(placements.buildings.length).toBe(263);
    expect(placements.trees.length).toBe(14);
    expect(placements.landuse.length).toBeGreaterThan(100);
    expect(placements.transform).toContain('OpenSanAndreasMap');
  });

  it('keeps every building footprint in world range with a real polygon', () => {
    for (const b of placements.buildings) {
      expect(b.pts.length).toBeGreaterThanOrEqual(3);
      expect(b.cx).toBeGreaterThanOrEqual(-3000);
      expect(b.cx).toBeLessThanOrEqual(3000);
      expect(b.cy).toBeGreaterThanOrEqual(-3000);
      expect(b.cy).toBeLessThanOrEqual(3000);
      for (const [x, y] of b.pts) {
        expect(Math.abs(x)).toBeLessThanOrEqual(3000);
        expect(Math.abs(y)).toBeLessThanOrEqual(3000);
      }
    }
  });

  it('places trees inside the world', () => {
    for (const t of placements.trees) {
      expect(Math.abs(t.x)).toBeLessThanOrEqual(3000);
      expect(Math.abs(t.y)).toBeLessThanOrEqual(3000);
    }
  });
});
