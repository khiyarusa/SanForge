import { describe, expect, it } from 'vitest';
import { formatCoord, formatCount } from './format';

describe('format helpers', () => {
  it('formats coordinates with two digits and handles non-finite values', () => {
    expect(formatCoord(123.456)).toBe('123.46');
    expect(formatCoord(-0.5)).toBe('-0.50');
    expect(formatCoord(Number.NaN)).toBe('—');
  });

  it('formats counts with Persian digits', () => {
    expect(formatCount(15702)).toContain('۱۵');
  });
});
