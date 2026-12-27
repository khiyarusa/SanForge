#!/usr/bin/env node
// Stage 76: deterministic synthetic fuzz corpus generator. Writes committed
// corpus files under crates/core/tests/fuzz_corpus/ — all cases are original
// synthetic bytes/text, clearly labelled fixtures; no GTA/Rockstar data.
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const outDir = 'crates/core/tests/fuzz_corpus';
mkdirSync(outDir, { recursive: true });

function prng(seed) {
  let x = (BigInt(seed) * 6364136223846793005n + 1442695040888963407n) & 0xffffffffffffffffn;
  return (len) => {
    const out = [];
    for (let i = 0; i < len; i++) {
      x ^= (x << 13n) & 0xffffffffffffffffn;
      x ^= x >> 7n;
      x ^= (x << 17n) & 0xffffffffffffffffn;
      out.push(Number(x & 0xffn));
    }
    return Buffer.from(out);
  };
}
const hex = (buf) => Buffer.from(buf).toString('hex');
const u32le = (n) => {
  const b = Buffer.alloc(4);
  b.writeUInt32LE(n >>> 0, 0);
  return b;
};
const f32le = (n) => {
  const b = Buffer.alloc(4);
  b.writeFloatLE(n, 0);
  return b;
};
const strBytes = (s) => Buffer.from(s, 'utf8');

function writeCorpus(file, target, labelFa, labelEn, cases) {
  const doc = {
    format: 'sanforge-fuzz-corpus/v1',
    target,
    label_fa: labelFa,
    label_en: labelEn,
    fixture: true,
    license: 'CC0-1.0 (SanForge original synthetic cases — not GTA data)',
    note_fa: 'فقط دادهٔ ساختگی برای تست پایداری پارسر؛ هیچ فایل بازی داخلش نیست.',
    note_en: 'Synthetic parser-stability fixtures only; no game files.',
    cases,
  };
  writeFileSync(join(outDir, `${file}.json`), JSON.stringify(doc, null, 2) + '\n');
}

// DFF / RenderWare
{
  const rnd = prng(7601);
  const chunk = (type, body) => Buffer.concat([u32le(type), u32le(12 + body.length), u32le(0x36003), body]);
  const cases = [
    { name: 'empty', hex: '' },
    { name: 'short_header', hex: hex(strBytes('abc')) },
    { name: 'clump_header_only', hex: hex(chunk(0x10, Buffer.alloc(0))) },
    { name: 'chunk_size_too_small', hex: hex(Buffer.concat([u32le(0x10), u32le(8), u32le(0x36003)])) },
    { name: 'chunk_size_overflow', hex: hex(Buffer.concat([u32le(0x10), u32le(0xffffffff), u32le(0x36003)])) },
    { name: 'clump_truncated_frame_list', hex: hex(Buffer.concat([u32le(0x10), u32le(64), u32le(0x36003), u32le(0x0e), u32le(60), u32le(0x36003)])) },
    { name: 'clump_bad_inner_chunk', hex: hex(Buffer.concat([u32le(0x10), u32le(32), u32le(0x36003), u32le(0x1a), u32le(4), u32le(0x36003)])) },
    { name: 'random_64', hex: hex(rnd(64)) },
    { name: 'random_512', hex: hex(rnd(512)) },
  ];
  writeCorpus('dff_cases', 'dff', 'فایل DFF', 'DFF files', cases);
}

// TXD dictionary / raster slices
{
  const rnd = prng(7602);
  const cases = [
    { name: 'empty', hex: '' },
    { name: 'short_header', hex: hex(Buffer.from([0x16, 0, 0, 0])) },
    { name: 'txd_header_only', hex: hex(Buffer.concat([u32le(0x16), u32le(12), u32le(0x1803ffff)])) },
    { name: 'struct_zero_textures', hex: hex(Buffer.concat([u32le(0x16), u32le(32), u32le(0x1803ffff), u32le(0x01), u32le(20), u32le(0x1803ffff), Buffer.alloc(8)])) },
    { name: 'huge_texture_count', hex: hex(Buffer.concat([u32le(0x16), u32le(32), u32le(0x1803ffff), u32le(0x01), u32le(20), u32le(0x1803ffff), u32le(0xffffffff)])) },
    { name: 'random_64', hex: hex(rnd(64)) },
    { name: 'random_256', hex: hex(rnd(256)) },
    { name: 'dxt1_truncated', hex: hex(Buffer.concat([u32le(0x16), u32le(24), u32le(0x1803ffff), u32le(0x01), u32le(12), u32le(0x1803ffff), strBytes('fx')])) },
  ];
  writeCorpus('txd_cases', 'txd', 'تکسچر TXD', 'TXD textures', cases);
}

// COL bounds
{
  const rnd = prng(7603);
  const colHeader = (magic, declared, fill) => {
    const b = Buffer.alloc(80, fill);
    b.write(magic, 0, 'ascii');
    b.writeUInt32LE(declared, 4);
    b.write('synthetic_fixture_col', 8, 'ascii');
    b.writeUInt16LE(1225, 30);
    for (const [off, val] of [[32, -1], [36, -2], [40, 0], [44, 1], [48, 2], [52, 5], [56, 0], [60, 0], [64, 2], [68, 4]]) {
      b.writeFloatLE(val, off);
    }
    return b;
  };
  const nanCol = colHeader('COL2', 80, 0);
  nanCol.writeFloatLE(Number.NaN, 32);
  const badBox = colHeader('COL2', 80, 0);
  badBox.writeFloatLE(10, 32);
  badBox.writeFloatLE(5, 44);
  const cases = [
    { name: 'empty', hex: '' },
    { name: 'short_63', hex: hex(Buffer.alloc(63, 0x41)) },
    { name: 'bad_magic', hex: hex(colHeader('COL9', 80, 0)) },
    { name: 'declared_too_small', hex: hex(colHeader('COL1', 10, 0)) },
    { name: 'declared_too_big', hex: hex(colHeader('COL2', 500, 0)) },
    { name: 'nan_float', hex: hex(nanCol) },
    { name: 'inverted_bounds', hex: hex(badBox) },
    { name: 'synthetic_valid_col2', hex: hex(colHeader('COL2', 80, 0)) },
    { name: 'random_96', hex: hex(rnd(96)) },
  ];
  writeCorpus('col_cases', 'col', 'فایل COL', 'COL collision files', cases);
}

// IMG VER2 directory
{
  const rnd = prng(7604);
  const img = (count, body) => Buffer.concat([strBytes('VER2'), u32le(count), body]);
  const entry = Buffer.alloc(32, 0);
  entry.writeUInt32LE(1, 0);
  entry.writeUInt16LE(4, 4);
  entry.writeUInt16LE(2, 6);
  entry.write('fixture_model.dff', 8, 'ascii');
  const cases = [
    { name: 'empty', hex: '' },
    { name: 'bad_magic', hex: hex(Buffer.concat([strBytes('VER3'), u32le(0)])) },
    { name: 'missing_count', hex: hex(strBytes('VER2')) },
    { name: 'huge_count', hex: hex(img(0xffffffff, Buffer.alloc(0))) },
    { name: 'count_one_no_entry', hex: hex(img(1, Buffer.alloc(0))) },
    { name: 'truncated_entry', hex: hex(img(2, entry)) },
    { name: 'two_entries', hex: hex(img(2, Buffer.concat([entry, entry]))) },
    { name: 'random_128', hex: hex(rnd(128)) },
  ];
  writeCorpus('img_cases', 'img', 'آرشیو IMG', 'IMG archives', cases);
}

// IPL text
{
  const cases = [
    { name: 'empty', text: '' },
    { name: 'garbage', text: 'not an ipl file\n%%%\n' },
    { name: 'inst_not_closed', text: 'inst\n1, fixture, 0, 10, 20, 30, 0, 0, 0, 1, -1\n' },
    { name: 'nan_quaternion', text: 'inst\n1, fixture, 0, 1e40, -1e40, NaN, NaN, 0, 0, 1, -1\nend\n' },
    { name: 'short_fields', text: 'inst\n1, fixture\nend\n' },
    { name: 'many_garbage_fields', text: 'inst\n' + Array.from({ length: 40 }, () => 'x'.repeat(20)).join(',') + '\nend\n' },
    { name: 'crlf_comments', text: '# comment\r\ninst\r\n// c\r\n1, fx, 0, 1, 2, 3, 0, 0, 0, 1\r\nend\r\n' },
    { name: 'huge_line', text: 'inst\n' + '9,'.repeat(5000) + '1\nend\n' },
  ];
  writeCorpus('ipl_text_cases', 'ipl_text', 'متن IPL', 'IPL text', cases);
}

// IPL binary
{
  const rnd = prng(7605);
  const header = (count) => {
    const b = Buffer.alloc(76, 0);
    b.write('bnry', 0, 'ascii');
    b.writeUInt32LE(count, 4);
    return b;
  };
  const cases = [
    { name: 'empty', hex: '' },
    { name: 'bad_magic', hex: hex(Buffer.concat([strBytes('bnrX'), Buffer.alloc(72, 0)])) },
    { name: 'missing_count', hex: hex(Buffer.alloc(76, 0)) },
    { name: 'huge_count', hex: hex(header(0xffffffff)) },
    { name: 'one_record_missing', hex: hex(header(1)) },
    { name: 'random_200', hex: hex(rnd(200)) },
    { name: 'header_plus_partial_record', hex: hex(Buffer.concat([header(1), Buffer.alloc(20, 0x7f)])) },
  ];
  writeCorpus('ipl_binary_cases', 'ipl_binary', 'آی‌پی‌ال باینری', 'Binary IPL', cases);
}

// JSON parsers (canonical IR + pack)
{
  const cases = [
    { name: 'empty', text: '' },
    { name: 'invalid_json', text: '{"version":1,' },
    { name: 'wrong_type', text: '[]' },
    { name: 'bad_version', text: '{"version":999,"project":{},"nodes":{}}' },
    { name: 'deep_nesting', text: '['.repeat(400) + '0' + ']'.repeat(400) },
    { name: 'pack_bad_hash', text: '{"format":"sanforge-pack/v1","hash_alg":"sha256","content_hash":"00","payload":{}}' },
    { name: 'pack_future_ir', text: '{"format":"sanforge-pack/v1","hash_alg":"sha256","content_hash":"0000000000000000000000000000000000000000000000000000000000000000","payload":{"kind":"template","title_fa":"x","description_fa":"","license":"MIT","source":"fixture","author_fa":"x","ir_version":99,"ir":{"version":99,"project":{},"nodes":{}}}}' },
    { name: 'huge_numbers', text: '{"version":1,"project":{"name":"x","target":"openmp","database":"sqlite"},"nodes":{},"systems":{"balances":[1e999999]}}' },
  ];
  writeCorpus('json_cases', 'json', 'JSON پروژه و پک', 'Project/pack JSON', cases);
}

// Typed commands
{
  const cmd = (o) => JSON.stringify(o);
  const cases = [
    { name: 'invalid_json', text: '{"type":' },
    { name: 'unknown_command', text: cmd({ type: 'run_shell', cmd: 'id' }) },
    { name: 'bad_uuid', text: cmd({ type: 'remove_node', id: 'not-a-uuid' }) },
    { name: 'out_of_world', text: cmd({ type: 'place_object', id: '00000000-0000-4000-8000-000000000001', name: 'x', model: 1225, pos: { x: 999999, y: 0, z: 0 }, rot: { x: 0, y: 0, z: 0 } }) },
    { name: 'model_overflow', text: cmd({ type: 'place_object', id: '00000000-0000-4000-8000-000000000002', name: 'x', model: 4294967295, pos: { x: 1, y: 2, z: 3 }, rot: { x: 0, y: 0, z: 0 } }) },
    { name: 'empty_name', text: cmd({ type: 'set_project_name', name: '   ' }) },
    { name: 'destructive_layer_delete', text: cmd({ type: 'layer_delete', id: '00000000-0000-4000-8000-000000000001' }) },
    { name: 'huge_string', text: cmd({ type: 'set_project_name', name: 'x'.repeat(20000) }) },
    { name: 'proto_pollution', text: '{"type":"set_project_name","name":"x","__proto__":{"polluted":true}}' },
  ];
  writeCorpus('command_cases', 'command', 'دستورهای تایپ‌شده', 'Typed commands', cases);
}

console.log('fuzz corpus written to', outDir);
