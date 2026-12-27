#!/usr/bin/env node
// Stage 77: fa/en completeness + i18n missing-key CI gate.
// - catalog key parity/emptiness/placeholders (src/lib/messages.json)
// - every UI component is language-aware (lang prop + tr/translate/lang)
// - every simple tr('fa', 'en') pair is non-empty and bilingual
// - no hardcoded Persian aria-label / placeholder / title / alt attributes
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const args = process.argv.slice(2);
const outArg = args.indexOf('--out');
const outPath = outArg >= 0 ? args[outArg + 1] : null;
const failures = [];

function flatten(obj, prefix = '') {
  const out = {};
  for (const [k, v] of Object.entries(obj)) {
    const p = prefix ? `${prefix}.${k}` : k;
    if (v && typeof v === 'object' && !Array.isArray(v)) Object.assign(out, flatten(v, p));
    else out[p] = String(v ?? '');
  }
  return out;
}

const catalog = JSON.parse(readFileSync('src/lib/messages.json', 'utf8'));
const fa = flatten(catalog.fa ?? {});
const en = flatten(catalog.en ?? {});
const faKeys = Object.keys(fa).sort();
const enKeys = Object.keys(en).sort();
for (const k of faKeys) {
  if (!(k in en)) failures.push(`missing en key: ${k}`);
  if (!fa[k].trim()) failures.push(`empty fa value: ${k}`);
  if (k in en && !en[k].trim()) failures.push(`empty en value: ${k}`);
  if (k in en) {
    const vars = (s) => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]).sort().join(',');
    if (vars(fa[k]) !== vars(en[k])) failures.push(`placeholder mismatch: ${k}`);
  }
}
for (const k of enKeys) if (!(k in fa)) failures.push(`missing fa key: ${k}`);

const allowNoLang = new Set(['Skeleton.svelte', 'EmptyState.svelte']);
const svelteFiles = [];
function walk(dir, acc) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === 'node_modules' || entry.name.startsWith('.')) continue;
    const p = join(dir, entry.name);
    if (entry.isDirectory()) walk(p, acc);
    else if (entry.name.endsWith('.svelte')) acc.push(p);
  }
  return acc;
}
walk('src', svelteFiles);

const persian = /[\u0600-\u06FF]/;
const filesReport = [];
let pairsOk = 0;
let pairsBad = 0;
let persianLines = 0;
for (const file of svelteFiles.sort()) {
  const text = readFileSync(file, 'utf8');
  const base = file.split('/').pop();
  const lines = text.split('\n');
  const pLines = lines.filter((l) => persian.test(l)).length;
  persianLines += pLines;
  const hasLangProp = /let\s*\{[^}]*\blang\b/.test(text) || (file.endsWith('App.svelte') && /let lang = \$state/.test(text));
  const hasLangAware = /lang === 'en'|lang === 'fa'|\btr\(|translate\(|t\.areas/.test(text);
  if (!allowNoLang.has(base)) {
    if (!hasLangProp) failures.push(`${file}: missing lang prop`);
    if (!hasLangAware) failures.push(`${file}: no bilingual markup/tr usage`);
  }
  // Check simple tr('fa', 'en') / tr("fa", "en") / tr(`fa`, `en`) pairs.
  const pairRe = /\btr\(\s*(['"`])((?:\\.|(?!\1).)*)\1\s*,\s*(['"`])((?:\\.|(?!\3).)*)\3\s*\)/g;
  let m;
  let filePairs = 0;
  while ((m = pairRe.exec(text))) {
    filePairs++;
    const a = m[2].trim();
    const b = m[4].trim();
    if (!a || !b) {
      pairsBad++;
      failures.push(`${file}: empty tr() pair`);
    } else if (!persian.test(a) || persian.test(b)) {
      pairsBad++;
      failures.push(`${file}: tr() pair is not fa→en: ${a} / ${b}`);
    } else {
      pairsOk++;
    }
  }
  // No hardcoded Persian in user-facing attributes.
  const attrRe = /\b(aria-label|placeholder|title|alt)="([^"]*[\u0600-\u06FF][^"]*)"/g;
  while ((m = attrRe.exec(text))) failures.push(`${file}: hardcoded Persian ${m[1]}="${m[2]}"`);
  filesReport.push({
    file,
    persian_lines: pLines,
    bilingual_pairs: filePairs,
    lang_aware: hasLangProp && hasLangAware,
  });
}

const report = {
  schema: 'sanforge-i18n-audit/v1',
  ok: failures.length === 0,
  catalog_keys: faKeys.length,
  catalog_parity: JSON.stringify(faKeys) === JSON.stringify(enKeys),
  components: svelteFiles.length,
  components_lang_aware: filesReport.filter((f) => f.lang_aware || allowNoLang.has(f.file.split('/').pop())).length,
  bilingual_pairs: pairsOk,
  bad_pairs: pairsBad,
  persian_lines: persianLines,
  failures,
  files: filesReport,
};
if (outPath) writeFileSync(outPath, JSON.stringify(report, null, 2) + '\n');
if (!report.ok) {
  console.error('i18n-audit FAIL:');
  for (const f of failures.slice(0, 60)) console.error(' -', f);
  if (failures.length > 60) console.error(` ... and ${failures.length - 60} more`);
  process.exit(1);
}
console.log(
  `i18n-audit OK — catalog ${faKeys.length} keys fa/en parity, ${svelteFiles.length} components lang-aware, ${pairsOk} bilingual tr() pairs, ${persianLines} Persian content lines`,
);
