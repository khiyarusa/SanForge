import { describe, expect, it } from 'vitest';
import { detectQualityTier, pixelRatioFor, QUALITY_CONFIGS } from './quality';

describe('quality tiers', () => {
  it('picks low for weak PCs and high for strong ones', () => {
    expect(detectQualityTier({ cores: 2, memoryGb: 4 })).toBe('low');
    expect(detectQualityTier({ cores: 4, memoryGb: 4 })).toBe('medium');
    expect(detectQualityTier({ cores: 8, memoryGb: 16 })).toBe('high');
  });

  it('allows URL override used by tests and power users', () => {
    expect(detectQualityTier({ search: '?quality=low', cores: 8, memoryGb: 16 })).toBe('low');
    expect(detectQualityTier({ search: '?quality=high', cores: 2, memoryGb: 2 })).toBe('high');
    expect(detectQualityTier({ override: 'medium', cores: 2, memoryGb: 2 })).toBe('medium');
  });

  it('caps pixel ratio per tier to protect weak GPUs', () => {
    expect(pixelRatioFor('low', 2)).toBe(1);
    expect(pixelRatioFor('medium', 2)).toBe(1.25);
    expect(pixelRatioFor('high', 2)).toBe(1.5);
    expect(pixelRatioFor('high', 1)).toBe(1);
  });

  it('keeps scene budgets ordered low < medium < high', () => {
    expect(QUALITY_CONFIGS.low.buildings).toBeLessThan(QUALITY_CONFIGS.medium.buildings);
    expect(QUALITY_CONFIGS.medium.buildings).toBeLessThan(QUALITY_CONFIGS.high.buildings);
    expect(QUALITY_CONFIGS.low.trees).toBeLessThan(QUALITY_CONFIGS.medium.trees);
    expect(QUALITY_CONFIGS.medium.trees).toBeLessThan(QUALITY_CONFIGS.high.trees);
  });
});
