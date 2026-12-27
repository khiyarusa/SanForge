import { describe, expect, it } from 'vitest';
import { LANGS, flattenKeys, messages, missingKeys, translate } from './i18n';

describe('i18n catalog (stage 77)', () => {
  it('has identical key sets and non-empty fa/en values', () => {
    expect(missingKeys()).toEqual([]);
    expect(flattenKeys('fa')).toEqual(flattenKeys('en'));
    expect(flattenKeys('fa').length).toBeGreaterThan(40);
  });

  it('translates shell keys and keeps area titles bilingual', () => {
    expect(translate('fa', 'undo')).toBe('واگرد');
    expect(translate('en', 'undo')).toBe('Undo');
    expect(messages.fa.areas.help).toBe('راهنما');
    expect(messages.en.areas.help).toBe('Help');
    expect(messages.fa.titles.export).not.toBe(messages.en.titles.export);
    for (const lang of LANGS) {
      for (const key of flattenKeys(lang)) {
        expect(key.length).toBeGreaterThan(0);
      }
    }
  });


});
