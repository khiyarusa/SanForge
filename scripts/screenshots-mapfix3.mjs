#!/usr/bin/env node
// Map-fix3 chunk D: proves TXD textures reach the GPU on real-map meshes using
// a fully synthetic fixture GTA folder (procedural DFF mesh + original
// procedural TXD textures). NOT a GTA installation and no Rockstar data.
import { mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { chromium } from 'playwright-core';
import { CHROME_ARGS, ensureServer, findChrome } from './e2e-utils.mjs';

const outDir = 'screenshots/map-fix3';
mkdirSync(outDir, { recursive: true });
const tmpBase = process.env.TMPDIR || join(homedir(), 'workspace', 'sanforge-tmp');
const fixtureRoot = join(tmpBase, 'sanforge-gta-fixture-mapfix3');
rmSync(fixtureRoot, { recursive: true, force: true });
mkdirSync(join(fixtureRoot, 'data/maps'), { recursive: true });
mkdirSync(join(fixtureRoot, 'models'), { recursive: true });

// ---------- RenderWare chunk / DFF builders ----------
function chunk(kind, payload) {
  const out = Buffer.alloc(12 + payload.length);
  out.writeUInt32LE(kind, 0);
  out.writeUInt32LE(12 + payload.length, 4);
  out.writeUInt32LE(0x36003, 8);
  payload.copy(out, 12);
  return out;
}

function buildDff({ vertices, normals, uvs, triangles, textureName }) {
  const flags = 0x40 | 0x80; // normals + texcoords
  const gsLen = 16 + vertices.length * 12 + normals.length * 12 + uvs.length * 8 + triangles.length * 8;
  const gs = Buffer.alloc(gsLen);
  let o = 0;
  for (const v of [flags, triangles.length, vertices.length, 1]) {
    gs.writeUInt32LE(v, o);
    o += 4;
  }
  for (const v of vertices.flat()) {
    gs.writeFloatLE(v, o);
    o += 4;
  }
  for (const v of normals.flat()) {
    gs.writeFloatLE(v, o);
    o += 4;
  }
  for (const v of uvs.flat()) {
    gs.writeFloatLE(v, o);
    o += 4;
  }
  for (const tri of triangles) {
    for (const idx of [...tri, 0]) {
      gs.writeUInt16LE(idx, o);
      o += 2;
    }
  }
  const ms = Buffer.alloc(20);
  let mo = 0;
  for (const v of [0.4, 0.4, 0.4]) {
    ms.writeFloatLE(v, mo);
    mo += 4;
  }
  ms.writeUInt8(255, 12);
  ms.writeUInt8(255, 13);
  ms.writeUInt8(255, 14);
  ms.writeUInt8(255, 15);
  ms.writeUInt32LE(0xffffffff, 16); // textured
  const tex = chunk(0x06, chunk(0x02, Buffer.from(`${textureName}\0`, 'utf8')));
  const material = chunk(0x07, Buffer.concat([chunk(0x01, ms), tex]));
  const matList = Buffer.concat([u32(1), material]);
  const geometryBody = Buffer.concat([chunk(0x01, gs), chunk(0x08, matList)]);
  const geometry = chunk(0x0f, geometryBody);
  const geometryList = Buffer.concat([u32(1), geometry]);
  const frameChunk = chunk(0x03, Buffer.from('fixture_model\0', 'utf8'));
  const frames = Buffer.alloc(4 + 52 + frameChunk.length);
  frames.writeUInt32LE(1, 0);
  let f = 4;
  for (const v of [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]) {
    frames.writeFloatLE(v, f);
    f += 4;
  }
  frames.writeUInt32LE(0xffffffff, f);
  f += 4;
  frameChunk.copy(frames, f);
  return chunk(0x10, Buffer.concat([chunk(0x0e, frames), chunk(0x1a, geometryList)]));
}

function u32(value) {
  const b = Buffer.alloc(4);
  b.writeUInt32LE(value, 0);
  return b;
}

function addQuad(mesh, p0, p1, p2, p3, normal, uvScale = 1) {
  const base = mesh.vertices.length;
  mesh.vertices.push(p0, p1, p2, p3);
  mesh.normals.push(normal, normal, normal, normal);
  // v=0 is the top row (DataTexture flipY=false, RW top-left UV origin).
  mesh.uvs.push(
    [0, uvScale],
    [uvScale, uvScale],
    [uvScale, 0],
    [0, 0],
  );
  mesh.triangles.push([base, base + 1, base + 2], [base, base + 2, base + 3]);
}

function emptyMesh() {
  return { vertices: [], normals: [], uvs: [], triangles: [] };
}

function buildingMesh() {
  const m = emptyMesh();
  const s = 130;
  const h = 280;
  const uv = 2;
  addQuad(m, [-s, -s, 0], [s, -s, 0], [s, -s, h], [-s, -s, h], [0, -1, 0], uv);
  addQuad(m, [s, s, 0], [-s, s, 0], [-s, s, h], [s, s, h], [0, 1, 0], uv);
  addQuad(m, [-s, s, 0], [-s, -s, 0], [-s, -s, h], [-s, s, h], [-1, 0, 0], uv);
  addQuad(m, [s, -s, 0], [s, s, 0], [s, s, h], [s, -s, h], [1, 0, 0], uv);
  addQuad(m, [-s, -s, h], [s, -s, h], [s, s, h], [-s, s, h], [0, 0, 1], uv);
  return buildDff({ ...m, textureName: 'fixture_bricks' });
}

function foliageMesh() {
  const m = emptyMesh();
  const w = 140;
  const h = 300;
  addQuad(m, [-w, 0, 0], [w, 0, 0], [w, 0, h], [-w, 0, h], [0, -1, 0], 1);
  addQuad(m, [0, -w, 0], [0, w, 0], [0, w, h], [0, -w, h], [1, 0, 0], 1);
  return buildDff({ ...m, textureName: 'fixture_leaves' });
}

function plazaMesh() {
  const m = emptyMesh();
  const s = 320;
  addQuad(m, [-s, -s, 0], [s, -s, 0], [s, s, 0], [-s, s, 0], [0, 0, 1], 4);
  return buildDff({ ...m, textureName: 'fixture_paving' });
}

// ---------- procedural original textures (no Rockstar assets) ----------
const SIZE = 64;

function hash2(x, y) {
  let h = (Math.imul(x + 17, 374761393) + Math.imul(y + 31, 668265263)) ^ 0x9e3779b9;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967295;
}

function rgbaBuffer(fn) {
  const out = new Uint8Array(SIZE * SIZE * 4);
  for (let y = 0; y < SIZE; y += 1) {
    for (let x = 0; x < SIZE; x += 1) {
      const [r, g, b, a] = fn(x, y);
      const i = (y * SIZE + x) * 4;
      out[i] = r;
      out[i + 1] = g;
      out[i + 2] = b;
      out[i + 3] = a;
    }
  }
  return out;
}

function bricksRgba() {
  return rgbaBuffer((x, y) => {
    const row = Math.floor(y / 16);
    const ly = y % 16;
    const offset = (row % 2) * 16;
    const lx = (x + offset) % 32;
    const brick = Math.floor((x + offset) / 32);
    const noise = hash2(x, y);
    if (ly < 2 || lx < 2) {
      const m = 196 + Math.floor(noise * 26);
      return [m, m - 10, m - 32, 255];
    }
    const shade = hash2(brick, row);
    let r = 168 + Math.floor(shade * 46);
    let g = 76 + Math.floor(shade * 30);
    let b = 52 + Math.floor(shade * 24);
    if (ly < 4 || lx < 4) {
      r += 18;
      g += 14;
      b += 10;
    } else if (ly > 12 || lx > 28) {
      r -= 26;
      g -= 20;
      b -= 16;
    }
    const grain = Math.floor((noise - 0.5) * 18);
    return [
      Math.max(0, Math.min(255, r + grain)),
      Math.max(0, Math.min(255, g + grain)),
      Math.max(0, Math.min(255, b + grain)),
      255,
    ];
  });
}

function pavingRgba() {
  return rgbaBuffer((x, y) => {
    const cx = Math.floor(x / 16);
    const cy = Math.floor(y / 16);
    const gx = x % 16;
    const gy = y % 16;
    const n = Math.floor((hash2(x, y) - 0.5) * 10);
    if (gx < 4 || gy < 4) {
      return [70 + n, 74 + n, 80 + n, 255];
    }
    const light = (cx + cy) % 2 === 0;
    let base = light ? [182, 175, 160] : [150, 158, 168];
    // 4x4 accent block in the centre of each 16px tile (aligned to DXT blocks)
    if (gx >= 8 && gx < 12 && gy >= 8 && gy < 12) {
      base = light ? [116, 142, 150] : [196, 170, 132];
    }
    return [
      Math.max(0, Math.min(255, base[0] + n)),
      Math.max(0, Math.min(255, base[1] + n)),
      Math.max(0, Math.min(255, base[2] + n)),
      255,
    ];
  });
}

const LEAF_BLOBS = [
  [32, 18, 15],
  [17, 27, 12],
  [47, 27, 12],
  [25, 37, 13],
  [41, 39, 12],
  [32, 47, 10],
  [20, 17, 9],
  [44, 16, 9],
  [32, 9, 8],
];
const LEAF_HOLES = [
  [25, 29, 2.6],
  [41, 31, 2.2],
  [31, 43, 2.1],
];

function leavesRgba() {
  return rgbaBuffer((x, y) => {
    const cx = x + 0.5;
    const cy = y + 0.5;
    let inside = false;
    let edge = 99;
    for (const [bx, by, br] of LEAF_BLOBS) {
      const d = Math.hypot(cx - bx, cy - by);
      if (d <= br) inside = true;
      edge = Math.min(edge, Math.abs(d - br));
    }
    if (cy >= 46 && Math.abs(cx - 32) <= 3.5) {
      inside = true;
      edge = Math.min(edge, Math.abs(Math.abs(cx - 32) - 3.5));
    }
    for (const [hx, hy, hr] of LEAF_HOLES) {
      if (Math.hypot(cx - hx, cy - hy) <= hr) inside = false;
    }
    if (!inside) return [22, 48, 24, 0];
    const n = hash2(x, y);
    if (cy >= 46 && Math.abs(cx - 32) <= 3.5) {
      const t = 76 + Math.floor(n * 34);
      return [t + 18, t - 12, Math.max(20, t - 40), 255];
    }
    const bright = edge < 2.5 ? 26 : 0;
    return [
      40 + Math.floor(n * 32) + bright,
      104 + Math.floor(n * 46) + bright,
      46 + Math.floor(n * 26),
      255,
    ];
  });
}

function bgra8(rgba) {
  const out = Buffer.alloc(rgba.length);
  for (let i = 0; i < rgba.length; i += 4) {
    out[i] = rgba[i + 2];
    out[i + 1] = rgba[i + 1];
    out[i + 2] = rgba[i];
    out[i + 3] = rgba[i + 3];
  }
  return out;
}

function toRgb565(r, g, b) {
  return ((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3);
}

function fromRgb565(c) {
  const r = (c >> 11) & 0x1f;
  const g = (c >> 5) & 0x3f;
  const b = c & 0x1f;
  return [(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)];
}

function colorPalette(c0, c1, forceFour) {
  const a = fromRgb565(c0);
  const b = fromRgb565(c1);
  const out = [a, b, [0, 0, 0], [0, 0, 0]];
  if (c0 > c1 || forceFour) {
    out[2] = [0, 1, 2].map((i) => Math.floor((2 * a[i] + b[i]) / 3));
    out[3] = [0, 1, 2].map((i) => Math.floor((a[i] + 2 * b[i]) / 3));
  } else {
    out[2] = [0, 1, 2].map((i) => Math.floor((a[i] + b[i]) / 2));
    out[3] = null; // transparent
  }
  return out;
}

function encodeColorBlock(rgba, bx, by, forceFour) {
  const colors = [];
  for (let py = 0; py < 4; py += 1) {
    for (let px = 0; px < 4; px += 1) {
      const x = Math.min(SIZE - 1, bx * 4 + px);
      const y = Math.min(SIZE - 1, by * 4 + py);
      const i = (y * SIZE + x) * 4;
      colors.push([rgba[i], rgba[i + 1], rgba[i + 2]]);
    }
  }
  const lum = (c) => c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
  let min = colors[0];
  let max = colors[0];
  for (const c of colors) {
    if (lum(c) < lum(min)) min = c;
    if (lum(c) > lum(max)) max = c;
  }
  let c0 = toRgb565(max[0], max[1], max[2]);
  let c1 = toRgb565(min[0], min[1], min[2]);
  if (!forceFour && c0 <= c1) {
    if (c1 < 0xffff) c0 = c1 + 1;
    else c1 = c0 - 1;
  }
  const palette = colorPalette(c0, c1, forceFour);
  let bits = 0;
  let idx = 0;
  for (let py = 0; py < 4; py += 1) {
    for (let px = 0; px < 4; px += 1) {
      const c = colors[idx];
      let best = 0;
      let bestDist = Infinity;
      for (let k = 0; k < 4; k += 1) {
        const p = palette[k];
        if (!p) continue;
        const d = (c[0] - p[0]) ** 2 + (c[1] - p[1]) ** 2 + (c[2] - p[2]) ** 2;
        if (d < bestDist) {
          bestDist = d;
          best = k;
        }
      }
      bits |= best << (2 * idx);
      idx += 1;
    }
  }
  const block = Buffer.alloc(8);
  block.writeUInt16LE(c0, 0);
  block.writeUInt16LE(c1, 2);
  block.writeUInt32LE(bits >>> 0, 4);
  return block;
}

function encodeDxt1(rgba) {
  const blocksX = SIZE / 4;
  const blocksY = SIZE / 4;
  const out = Buffer.alloc(blocksX * blocksY * 8);
  for (let by = 0; by < blocksY; by += 1) {
    for (let bx = 0; bx < blocksX; bx += 1) {
      encodeColorBlock(rgba, bx, by, false).copy(out, (by * blocksX + bx) * 8);
    }
  }
  return out;
}

function encodeDxt5(rgba) {
  const blocksX = SIZE / 4;
  const blocksY = SIZE / 4;
  const out = Buffer.alloc(blocksX * blocksY * 16);
  for (let by = 0; by < blocksY; by += 1) {
    for (let bx = 0; bx < blocksX; bx += 1) {
      const block = Buffer.alloc(16);
      block[0] = 255;
      block[1] = 0;
      let bits = 0n;
      let idx = 0;
      for (let py = 0; py < 4; py += 1) {
        for (let px = 0; px < 4; px += 1) {
          const x = bx * 4 + px;
          const y = by * 4 + py;
          const alpha = rgba[(y * SIZE + x) * 4 + 3];
          const sel = alpha < 128 ? 1n : 0n;
          bits |= sel << BigInt(3 * idx);
          idx += 1;
        }
      }
      for (let i = 0; i < 6; i += 1) {
        block[2 + i] = Number((bits >> BigInt(8 * i)) & 0xffn);
      }
      encodeColorBlock(rgba, bx, by, true).copy(block, 8);
      block.copy(out, (by * blocksX + bx) * 16);
    }
  }
  return out;
}

// ---------- TXD builder ----------
function buildTextureChunk(name, format, data, depth, hasAlpha) {
  const meta = Buffer.alloc(76);
  meta.writeUInt32LE(7, 0);
  meta.writeUInt32LE(0x43, 4);
  meta.writeUInt8(1, 8); // wrap U
  meta.writeUInt8(1, 9); // wrap V
  meta.writeUInt8(2, 10); // filter
  meta.writeUInt8(hasAlpha ? 1 : 0, 11);
  Buffer.from(`${name}\0`, 'utf8').copy(meta, 12);
  const raster = Buffer.alloc(14 + data.length);
  raster.writeUInt32LE(format, 0);
  raster.writeUInt16LE(SIZE, 4);
  raster.writeUInt16LE(SIZE, 6);
  raster.writeUInt8(0, 8); // mip level 0
  raster.writeUInt8(depth, 9);
  raster.writeUInt32LE(data.length, 10);
  data.copy(raster, 14);
  return chunk(0x15, Buffer.concat([chunk(0x01, meta), chunk(0x04, raster)]));
}

function buildTxd(textures) {
  const dictStruct = Buffer.alloc(4);
  dictStruct.writeUInt16LE(textures.length, 0);
  dictStruct.writeUInt16LE(0, 2);
  const body = Buffer.concat([
    chunk(0x01, dictStruct),
    ...textures.map((t) => buildTextureChunk(t.name, t.format, t.data, t.depth, t.hasAlpha)),
  ]);
  return chunk(0x16, body);
}

// ---------- VER2 IMG builder ----------
function buildImg(assets) {
  const sector = 2048;
  const headerLen = 8 + assets.length * 32;
  if (headerLen > sector) throw new Error('directory too large');
  const dir = Buffer.alloc(headerLen);
  dir.write('VER2', 0, 'ascii');
  dir.writeUInt32LE(assets.length, 4);
  const parts = [];
  let cursor = sector;
  assets.forEach((asset, i) => {
    const offsetSector = cursor / sector;
    const sizeSectors = Math.max(1, Math.ceil(asset.data.length / sector));
    const entry = Buffer.alloc(32);
    entry.writeUInt32LE(offsetSector, 0);
    entry.writeUInt16LE(sizeSectors, 4);
    entry.writeUInt16LE(0, 6);
    Buffer.from(`${asset.name}\0`, 'ascii').copy(entry, 8);
    entry.copy(dir, 8 + i * 32);
    const padded = Buffer.alloc(sizeSectors * sector);
    asset.data.copy(padded, 0);
    parts.push(padded);
    cursor += sizeSectors * sector;
  });
  const headerSector = Buffer.alloc(sector);
  dir.copy(headerSector, 0);
  return Buffer.concat([headerSector, ...parts]);
}

// ---------- generate fixture files ----------
const bricks = bricksRgba();
const paving = pavingRgba();
const leaves = leavesRgba();
const txdBuilding = buildTxd([
  { name: 'fixture_bricks', format: 0x0500, data: bgra8(bricks), depth: 32, hasAlpha: false },
]);
const txdFoliage = buildTxd([
  { name: 'fixture_leaves', format: 0x0300, data: encodeDxt5(leaves), depth: 8, hasAlpha: true },
]);
const txdPlaza = buildTxd([
  { name: 'fixture_paving', format: 0x0100, data: encodeDxt1(paving), depth: 4, hasAlpha: false },
]);

const img = buildImg([
  { name: 'fixture_building.dff', data: buildingMesh() },
  { name: 'fixture_foliage.dff', data: foliageMesh() },
  { name: 'fixture_plaza.dff', data: plazaMesh() },
  { name: 'fixture_building_txd.txd', data: txdBuilding },
  { name: 'fixture_foliage_txd.txd', data: txdFoliage },
  { name: 'fixture_plaza_txd.txd', data: txdPlaza },
]);
writeFileSync(join(fixtureRoot, 'models/gta3.img'), img);
writeFileSync(join(fixtureRoot, 'data/gta.dat'), 'IDE data/maps/fixture.ide\nIPL data/maps/fixture.ipl\n');
writeFileSync(
  join(fixtureRoot, 'data/maps/fixture.ide'),
  [
    'objs',
    '100, fixture_building, fixture_building_txd, 200, 0',
    '101, fixture_foliage, fixture_foliage_txd, 120, 0',
    '102, fixture_plaza, fixture_plaza_txd, 400, 0',
    'end',
    '',
  ].join('\n'),
);
const BASE_Z = 140;
writeFileSync(
  join(fixtureRoot, 'data/maps/fixture.ipl'),
  [
    'inst',
    `102, fixture_plaza, 0, 0, 0, ${BASE_Z - 4}, 0, 0, 0, 1, -1`,
    `100, fixture_building, 0, 0, 0, ${BASE_Z}, 0, 0, 0, 1, -1`,
    `101, fixture_foliage, 0, -235, -110, ${BASE_Z}, 0, 0, 0, 1, -1`,
    `101, fixture_foliage, 0, 235, -110, ${BASE_Z}, 0, 0, 0, 1, -1`,
    `101, fixture_foliage, 0, -110, -265, ${BASE_Z}, 0, 0, 0, 1, -1`,
    `101, fixture_foliage, 0, 150, -250, ${BASE_Z}, 0, 0, 0, 1, -1`,
    'end',
    '',
  ].join('\n'),
);

// ---------- browser proof ----------
const server = await ensureServer();
const browser = await chromium.launch({ executablePath: findChrome(), headless: true, args: CHROME_ARGS });
const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
const errors = [];
page.on('pageerror', (e) => errors.push(e.message));
page.on('console', (m) => {
  if (m.type() === 'error') errors.push(m.text());
});
const report = {
  fixture: true,
  note: 'Synthetic GTA fixture folder with original procedural meshes/textures — NOT a GTA installation and no Rockstar data',
  checks: {},
};

async function shot(name) {
  await page.screenshot({ path: join(outDir, name), timeout: 60000 });
  console.log('shot', name);
}

try {
  await page.goto(`${server.url}/?quality=high&fixture=1`, { waitUntil: 'domcontentloaded', timeout: 60000 });
  await page.waitForFunction(() => window.__SANFORGE_READY === true, null, { timeout: 90000 });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(1000);

  await page.locator('.gta-input').fill(fixtureRoot);
  await page.locator('.gta-btn').click();
  await page.waitForSelector('.gta-ok', { timeout: 20000 });
  await page.waitForFunction(
    () => {
      const s = window.__SANFORGE_SCENE?.realMapStats?.();
      return Boolean(s && s.models === 3 && s.pendingTextures === 0 && s.texturedModels === 3);
    },
    null,
    { timeout: 30000 },
  );
  await page.waitForTimeout(500);
  const stats = await page.evaluate(() => window.__SANFORGE_SCENE?.realMapStats());
  const okText = (await page.locator('.gta-ok').textContent())?.trim() ?? '';

  // Wide view: plaza + brick building + 4 cutout foliage cards.
  await page.evaluate(() => {
    window.__SANFORGE_SCENE?.setCameraPose([620, 500, 780], [0, 330, 0]);
  });
  await page.waitForTimeout(700);
  await shot('01-fixture-textured-wide.png');

  // Close-up: brick texture detail + alpha-cutout foliage in front.
  await page.evaluate(() => {
    window.__SANFORGE_SCENE?.setCameraPose([185, 300, 430], [0, 285, 110]);
  });
  await page.waitForTimeout(700);
  await shot('02-fixture-textured-close.png');

  // Cutout close-up: crossed cards showing transparent holes in the canopy.
  await page.evaluate(() => {
    window.__SANFORGE_SCENE?.setCameraPose([90, 330, 500], [-90, 315, 230]);
  });
  await page.waitForTimeout(700);
  await shot('03-fixture-alpha-cutout-close.png');

  const metrics = await page.evaluate(() => {
    const cr = document.querySelector('#viewport').getBoundingClientRect();
    return {
      canvasShare: Number(((cr.width * cr.height) / (window.innerWidth * window.innerHeight)).toFixed(4)),
      banner: document.querySelector('.fixture-banner')?.textContent?.trim() ?? '',
      panelVisible: Boolean(document.querySelector('.gta-panel')),
      textureText: document.querySelector('.gta-tex')?.textContent?.trim() ?? '',
      fixtureMode: new URLSearchParams(window.location.search).get('fixture') === '1',
    };
  });
  report.stats = stats;
  report.metrics = metrics;
  report.connectedText = okText;
  report.checks = {
    fixtureBannerVisible: metrics.banner.includes('دادهٔ ساختگی'),
    connectPanelVisible: metrics.panelVisible,
    canvasAtLeast90: metrics.canvasShare >= 0.9,
    threeTexturedModels: stats?.models === 3 && stats?.texturedModels === 3,
    sixInstancesRendered: stats?.instances === 6,
    noMissingTextures: stats?.missingTextures === 0,
    noPendingTextures: stats?.pendingTextures === 0,
    textureCacheWithinLimit: stats?.textureCacheSize === 3 && stats?.textureCacheSize <= stats?.textureCacheLimit,
    uiStatesTxdTextures: metrics.textureText.includes('تکسچر TXD') && metrics.textureText.includes('۳ از ۳'),
    noPageErrors: errors.length === 0,
  };
  report.pageErrors = errors;
  writeFileSync(join(outDir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  console.log(JSON.stringify(report, null, 2));
  if (Object.values(report.checks).some((v) => !v)) {
    console.error('FAIL: map-fix3 screenshot checks failed');
    process.exitCode = 1;
  }
} finally {
  await browser.close();
  await server.stop();
}
