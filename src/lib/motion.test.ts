import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { clampStaggerIndex, staggerDelayMs, staggerStyle } from './motion';

const root = process.cwd();

describe('liveliness motion helpers (stage 66)', () => {
  it('clamps stagger index to a bounded range', () => {
    expect(clampStaggerIndex(-4)).toBe(0);
    expect(clampStaggerIndex(0)).toBe(0);
    expect(clampStaggerIndex(3.9)).toBe(3);
    expect(clampStaggerIndex(99)).toBe(8);
    expect(clampStaggerIndex(Number.NaN)).toBe(0);
  });

  it('caps stagger delay so long lists never wait behind animation', () => {
    expect(staggerDelayMs(0)).toBe(0);
    expect(staggerDelayMs(3, 30)).toBe(90);
    expect(staggerDelayMs(50, 30)).toBe(240);
  });

  it('builds scoped CSS custom property styles', () => {
    expect(staggerStyle(2)).toBe('--i:2;animation-delay:60ms');
    expect(staggerStyle(40)).toBe('--i:8;animation-delay:240ms');
  });

  it('keeps reduced-motion CSS and cheap transform/opacity keyframes', () => {
    const css = readFileSync(join(root, 'src/app.css'), 'utf8');
    expect(css).toMatch(/@media \(prefers-reduced-motion: reduce\)/);
    expect(css).toMatch(/animation-duration:\s*0\.001ms/);
    expect(css).toMatch(/\.pane-enter/);
    expect(css).toMatch(/\.skeleton::after/);
    const pane = css.match(/@keyframes paneIn \{([\s\S]*?)\n\}/)?.[1] ?? '';
    const rise = css.match(/@keyframes riseIn \{([\s\S]*?)\n\}/)?.[1] ?? '';
    const sweep = css.match(/@keyframes skeletonSweep \{([\s\S]*?)\n\}/)?.[1] ?? '';
    for (const block of [pane, rise, sweep]) {
      expect(block.length).toBeGreaterThan(0);
      expect(block).not.toMatch(/\b(left|top|width|height|margin|padding)\s*:/);
      expect(block).toMatch(/transform|opacity/);
    }
  });

  it('keeps new Persian copy human (no filler phrases) and empty states wired', () => {
    const files: string[] = [];
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const p = join(dir, entry.name);
        if (entry.isDirectory()) walk(p);
        else if (entry.name.endsWith('.svelte')) files.push(p);
      }
    };
    walk(join(root, 'src'));
    const combined = files.map((f) => readFileSync(f, 'utf8')).join('\n');
    for (const banned of ['به عنوان یک', 'لذت ببرید', 'کاملاً آفلاین برای ویندوز']) {
      expect(combined).not.toContain(banned);
    }
    expect(combined).toContain('هنوز شغلی نساختی');
    expect(combined).toContain('در حال خواندن اعتبارسنجی…');
    expect(combined).toContain('empty-visual');
  });
});
