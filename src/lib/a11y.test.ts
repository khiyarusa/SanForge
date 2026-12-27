import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { QUALITY_CONFIGS } from './map/quality';

function luminance(hex: string): number {
  const h = hex.replace('#', '');
  const rgb = [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
  const lin = rgb.map((c) => (c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4)));
  return 0.2126 * lin[0] + 0.7152 * lin[1] + 0.0722 * lin[2];
}
function contrast(a: string, b: string): number {
  const la = luminance(a);
  const lb = luminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

describe('accessibility contrast tokens', () => {
  it('main text and muted labels meet WCAG AA on dark surfaces', () => {
    expect(contrast('#e8eef8', '#070a10')).toBeGreaterThanOrEqual(7);
    expect(contrast('#dfe6f2', '#090e17')).toBeGreaterThanOrEqual(7);
    expect(contrast('#9fb0c6', '#070a10')).toBeGreaterThanOrEqual(4.5);
    expect(contrast('#8fa3ba', '#0b1018')).toBeGreaterThanOrEqual(4.5);
    expect(contrast('#a9f4ee', '#0b1018')).toBeGreaterThanOrEqual(4.5);
    expect(contrast('#ffc4bd', '#0b1018')).toBeGreaterThanOrEqual(4.5);
  });

  it('light theme tokens meet WCAG AA/AAA on light surfaces', () => {
    expect(contrast('#0f172a', '#ffffff')).toBeGreaterThanOrEqual(7);
    expect(contrast('#142033', '#ffffff')).toBeGreaterThanOrEqual(7);
    expect(contrast('#0b1220', '#f6f9fd')).toBeGreaterThanOrEqual(7);
    expect(contrast('#334155', '#f6f9fd')).toBeGreaterThanOrEqual(4.5);
    expect(contrast('#14532d', '#dcfce7')).toBeGreaterThanOrEqual(4.5);
    expect(contrast('#7f1d1d', '#fee2e2')).toBeGreaterThanOrEqual(4.5);
    expect(contrast('#78350f', '#fef3c7')).toBeGreaterThanOrEqual(4.5);
    expect(contrast('#ffffff', '#0f766e')).toBeGreaterThanOrEqual(4.5);
  });

  it('focus-visible outline covers buttons, inputs, selects, textareas and links', () => {
    const css = readFileSync('src/app.css', 'utf8');
    expect(css).toMatch(/button:focus-visible/);
    expect(css).toMatch(/input:focus-visible/);
    expect(css).toMatch(/select:focus-visible/);
    expect(css).toMatch(/textarea:focus-visible/);
    expect(css).toMatch(/a:focus-visible/);
    expect(css).toMatch(/html\[data-theme='light'\]/);
  });

  it('quality tiers cap pixel ratio for weak devices', () => {
    expect(QUALITY_CONFIGS.low.maxPixelRatio).toBe(1);
    expect(QUALITY_CONFIGS.medium.maxPixelRatio).toBeLessThanOrEqual(1.25);
    expect(QUALITY_CONFIGS.high.maxPixelRatio).toBeLessThanOrEqual(1.5);
  });
});
