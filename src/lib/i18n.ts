// Stage 77 — central bilingual message catalog + missing-key guard.
// UI chrome keys live in messages.json; both languages must have identical
// key sets (enforced by vitest and scripts/i18n-audit.mjs in CI).

import raw from './messages.json';

export type Lang = 'fa' | 'en';
export const LANGS: Lang[] = ['fa', 'en'];

export type ShellMessages = {
  brand: string;
  undo: string;
  redo: string;
  ready: string;
  export: string;
  creator: string;
  close: string;
  skipMap: string;
  themeToLight: string;
  themeToDark: string;
  themeToggle: string;
  languageToggle: string;
  loadingProject: string;
  navLabel: string;
  statusTitle: string;
  creatorAbout: string;
  creatorDesc: string;
  creatorBy: string;
  creatorMapData: string;
  creatorUnsigned: string;
  sceneTitle: string;
  sceneStreamer: string;
  sceneNormal: string;
  sceneSites: string;
  sceneZones: string;
  sceneCheckpoints: string;
  scenePickups: string;
  sceneInteriors: string;
  projectUntitled: string;
  languageButton: string;
  languageButtonOther: string;
  areas: Record<'scene' | 'systems' | 'build' | 'export' | 'ai' | 'help', string>;
  areaKeys: Record<'scene' | 'systems' | 'build' | 'export' | 'ai' | 'help', string>;
  titles: Record<string, string>;
};

export const messages: Record<Lang, ShellMessages> = raw as Record<Lang, ShellMessages>;

export function translate(lang: Lang, key: keyof ShellMessages): string {
  const value = messages[lang]?.[key];
  return typeof value === 'string' ? value : String(value ?? key);
}

export function flattenKeys(lang: Lang): string[] {
  const out: string[] = [];
  const walk = (obj: Record<string, unknown>, prefix = '') => {
    for (const [k, v] of Object.entries(obj)) {
      const path = prefix ? `${prefix}.${k}` : k;
      if (v && typeof v === 'object' && !Array.isArray(v)) walk(v as Record<string, unknown>, path);
      else out.push(path);
    }
  };
  walk(messages[lang] as unknown as Record<string, unknown>);
  return out.sort();
}

/** Returns missing/extra/empty keys between fa and en (empty = healthy). */
export function missingKeys(): string[] {
  const fa = new Map<string, string>();
  const en = new Map<string, string>();
  const collect = (lang: Lang, map: Map<string, string>) => {
    const walk = (obj: Record<string, unknown>, prefix = '') => {
      for (const [k, v] of Object.entries(obj)) {
        const path = prefix ? `${prefix}.${k}` : k;
        if (v && typeof v === 'object' && !Array.isArray(v)) walk(v as Record<string, unknown>, path);
        else map.set(path, String(v ?? ''));
      }
    };
    walk(messages[lang] as unknown as Record<string, unknown>);
  };
  collect('fa', fa);
  collect('en', en);
  const problems: string[] = [];
  for (const key of fa.keys()) {
    if (!en.has(key)) problems.push(`missing en key: ${key}`);
    else {
      if (!fa.get(key)!.trim()) problems.push(`empty fa value: ${key}`);
      if (!en.get(key)!.trim()) problems.push(`empty en value: ${key}`);
      const faVars = [...fa.get(key)!.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(',');
      const enVars = [...en.get(key)!.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(',');
      if (faVars !== enVars) problems.push(`placeholder mismatch: ${key}`);
    }
  }
  for (const key of en.keys()) if (!fa.has(key)) problems.push(`missing fa key: ${key}`);
  return problems;
}
