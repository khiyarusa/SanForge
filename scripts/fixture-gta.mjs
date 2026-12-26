// Shared synthetic GTA fixture builder for stage 63/64 screenshot proofs.
// Everything here is original procedural data — NOT a GTA installation and
// contains no Rockstar bytes. Fixtures are written outside the repo (TMPDIR).
import { mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';

export function chunk(kind, payload) {
  const out = Buffer.alloc(12 + payload.length);
  out.writeUInt32LE(kind, 0);
  out.writeUInt32LE(12 + payload.length, 4);
  out.writeUInt32LE(0x36003, 8);
  payload.copy(out, 12);
  return out;
}
export function u32(value) {
  const b = Buffer.alloc(4);
  b.writeUInt32LE(value, 0);
  return b;
}
export function buildDff({ vertices, normals, uvs, triangles, textureName }) {
  const flags = 0x40 | 0x80;
  const gsLen = 16 + vertices.length * 12 + normals.length * 12 + uvs.length * 8 + triangles.length * 8;
  const gs = Buffer.alloc(gsLen);
  let o = 0;
  for (const v of [flags, triangles.length, vertices.length, 1]) {
    gs.writeUInt32LE(v, o);
    o += 4;
  }
  for (const v of vertices.flat()) { gs.writeFloatLE(v, o); o += 4; }
  for (const v of normals.flat()) { gs.writeFloatLE(v, o); o += 4; }
  for (const v of uvs.flat()) { gs.writeFloatLE(v, o); o += 4; }
  for (const tri of triangles) {
    for (const idx of [...tri, 0]) { gs.writeUInt16LE(idx, o); o += 2; }
  }
  const ms = Buffer.alloc(20);
  let mo = 0;
  for (const v of [0.4, 0.4, 0.4]) { ms.writeFloatLE(v, mo); mo += 4; }
  ms.writeUInt8(255, 12); ms.writeUInt8(255, 13); ms.writeUInt8(255, 14); ms.writeUInt8(255, 15);
  ms.writeUInt32LE(0xffffffff, 16);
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
  for (const v of [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]) { frames.writeFloatLE(v, f); f += 4; }
  frames.writeUInt32LE(0xffffffff, f); f += 4;
  frameChunk.copy(frames, f);
  return chunk(0x10, Buffer.concat([chunk(0x0e, frames), chunk(0x1a, geometryList)]));
}
export function addQuad(mesh, p0, p1, p2, p3, normal, uvScale = 1) {
  const base = mesh.vertices.length;
  mesh.vertices.push(p0, p1, p2, p3);
  mesh.normals.push(normal, normal, normal, normal);
  mesh.uvs.push([0, uvScale], [uvScale, uvScale], [uvScale, 0], [0, 0]);
  mesh.triangles.push([base, base + 1, base + 2], [base, base + 2, base + 3]);
}
export function buildingMesh(textureName = 'fixture_bricks', s = 32, h = 76) {
  const m = { vertices: [], normals: [], uvs: [], triangles: [] };
  const uv = 2;
  addQuad(m, [-s, -s, 0], [s, -s, 0], [s, -s, h], [-s, -s, h], [0, -1, 0], uv);
  addQuad(m, [s, s, 0], [-s, s, 0], [-s, s, h], [s, s, h], [0, 1, 0], uv);
  addQuad(m, [-s, s, 0], [-s, -s, 0], [-s, -s, h], [-s, s, h], [-1, 0, 0], uv);
  addQuad(m, [s, -s, 0], [s, s, 0], [s, s, h], [s, -s, h], [1, 0, 0], uv);
  addQuad(m, [-s, -s, h], [s, -s, h], [s, s, h], [-s, s, h], [0, 0, 1], uv);
  return buildDff({ ...m, textureName });
}
export function buildTxdRgba8(name, size, fn) {
  const rgba = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const [r, g, b, a] = fn(x, y);
      const i = (y * size + x) * 4;
      rgba[i] = r; rgba[i + 1] = g; rgba[i + 2] = b; rgba[i + 3] = a;
    }
  }
  const bgra = Buffer.alloc(rgba.length);
  for (let i = 0; i < rgba.length; i += 4) {
    bgra[i] = rgba[i + 2]; bgra[i + 1] = rgba[i + 1]; bgra[i + 2] = rgba[i]; bgra[i + 3] = rgba[i + 3];
  }
  const meta = Buffer.alloc(76);
  meta.writeUInt32LE(7, 0); meta.writeUInt32LE(0x43, 4);
  meta.writeUInt8(1, 8); meta.writeUInt8(1, 9); meta.writeUInt8(2, 10); meta.writeUInt8(0, 11);
  Buffer.from(`${name}\0`, 'utf8').copy(meta, 12);
  const raster = Buffer.alloc(14 + bgra.length);
  raster.writeUInt32LE(0x0500, 0); // BGRA8
  raster.writeUInt16LE(size, 4); raster.writeUInt16LE(size, 6);
  raster.writeUInt8(0, 8); raster.writeUInt8(32, 9); raster.writeUInt32LE(bgra.length, 10);
  bgra.copy(raster, 14);
  const dict = Buffer.alloc(4); dict.writeUInt16LE(1, 0);
  return chunk(0x16, Buffer.concat([chunk(0x01, dict), chunk(0x15, Buffer.concat([chunk(0x01, meta), chunk(0x04, raster)]))]));
}
export function buildImg(assets) {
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
function hash2(x, y) {
  let h = (Math.imul(x + 17, 374761393) + Math.imul(y + 31, 668265263)) ^ 0x9e3779b9;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 4294967295;
}
export function bricksFn(x, y) {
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
  const grain = Math.floor((noise - 0.5) * 18);
  return [Math.max(0, Math.min(255, r + grain)), Math.max(0, Math.min(255, g + grain)), Math.max(0, Math.min(255, b + grain)), 255];
}
/** Writes a synthetic fixture GTA folder (original procedural building grid). */
export function writeSyntheticGtaGrid(root, { gridN = 11, spacing = 280, baseZ = 120 } = {}) {
  rmSync(root, { recursive: true, force: true });
  mkdirSync(join(root, 'data/maps'), { recursive: true });
  mkdirSync(join(root, 'models'), { recursive: true });
  const img = buildImg([
    { name: 'fixture_building.dff', data: buildingMesh('fixture_bricks') },
    { name: 'fixture_building_txd.txd', data: buildTxdRgba8('fixture_bricks', 64, bricksFn) },
  ]);
  writeFileSync(join(root, 'models/gta3.img'), img);
  writeFileSync(join(root, 'data/gta.dat'), 'IDE data/maps/fixture.ide\nIPL data/maps/fixture.ipl\n');
  writeFileSync(join(root, 'data/maps/fixture.ide'), 'objs\n100, fixture_building, fixture_building_txd, 900, 0\nend\n');
  const lines = ['inst'];
  const half = (gridN - 1) / 2;
  for (let gy = 0; gy < gridN; gy += 1) {
    for (let gx = 0; gx < gridN; gx += 1) {
      const x = (gx - half) * spacing;
      const y = (gy - half) * spacing;
      lines.push(`100, fixture_building, 0, ${x}, ${y}, ${baseZ}, 0, 0, 0, 1, -1`);
    }
  }
  lines.push('end', '');
  writeFileSync(join(root, 'data/maps/fixture.ipl'), lines.join('\n'));
  return { instances: gridN * gridN, spacing, baseZ };
}

// ---------- Stage 64: multi-material / prelit / alpha / mip / COL fixture ----------
export function buildDffMulti(mesh, materials) {
  const flags = 0x40 | 0x80 | 0x08;
  const nV = mesh.vertices.length;
  const nT = mesh.triangles.length;
  const gsLen = 16 + nV * 12 + nV * 12 + nV * 4 + nV * 8 + nT * 8;
  const gs = Buffer.alloc(gsLen);
  let o = 0;
  for (const v of [flags, nT, nV, 1]) { gs.writeUInt32LE(v, o); o += 4; }
  for (const v of mesh.vertices.flat()) { gs.writeFloatLE(v, o); o += 4; }
  for (const n of mesh.normals.flat()) { gs.writeFloatLE(n, o); o += 4; }
  for (const c of mesh.colors) { gs[o] = c[0]; gs[o + 1] = c[1]; gs[o + 2] = c[2]; gs[o + 3] = c[3]; o += 4; }
  for (const uv of mesh.uvs.flat()) { gs.writeFloatLE(uv, o); o += 4; }
  for (const t of mesh.triangles) {
    gs.writeUInt16LE(t.idx[0], o); gs.writeUInt16LE(t.idx[1], o + 2); gs.writeUInt16LE(t.idx[2], o + 4);
    gs.writeUInt16LE(t.mat, o + 6); o += 8;
  }
  const matChunks = materials.map((m) => {
    const ms = Buffer.alloc(20);
    let mo = 0;
    for (const v of [0.35, 0.35, 0.35]) { ms.writeFloatLE(v, mo); mo += 4; }
    ms[12] = m.color[0]; ms[13] = m.color[1]; ms[14] = m.color[2]; ms[15] = m.color[3];
    ms.writeUInt32LE(0xffffffff, 16);
    const tex = chunk(0x06, chunk(0x02, Buffer.from(`${m.textureName}\0`, 'utf8')));
    return chunk(0x07, Buffer.concat([chunk(0x01, ms), tex]));
  });
  const ml = Buffer.concat([u32(materials.length), ...matChunks]);
  const geometry = chunk(0x0f, Buffer.concat([chunk(0x01, gs), chunk(0x08, ml)]));
  const gl = Buffer.concat([u32(1), geometry]);
  const frameChunk = chunk(0x03, Buffer.from('fixture_multi\0', 'utf8'));
  const frames = Buffer.alloc(4 + 52 + frameChunk.length);
  frames.writeUInt32LE(1, 0);
  let f = 4;
  for (const v of [1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]) { frames.writeFloatLE(v, f); f += 4; }
  frames.writeUInt32LE(0xffffffff, f); f += 4;
  frameChunk.copy(frames, f);
  return chunk(0x10, Buffer.concat([chunk(0x0e, frames), chunk(0x1a, gl)]));
}

export function bgra8FromFn(fn, size) {
  const rgba = new Uint8Array(size * size * 4);
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const [r, g, b, a] = fn(x, y);
      const i = (y * size + x) * 4;
      rgba[i] = r; rgba[i + 1] = g; rgba[i + 2] = b; rgba[i + 3] = a;
    }
  }
  const out = Buffer.alloc(rgba.length);
  for (let i = 0; i < rgba.length; i += 4) {
    out[i] = rgba[i + 2]; out[i + 1] = rgba[i + 1]; out[i + 2] = rgba[i]; out[i + 3] = rgba[i + 3];
  }
  return out;
}

export function buildTxdTextures(textures) {
  const dict = Buffer.alloc(4);
  dict.writeUInt16LE(textures.length, 0);
  const items = textures.map((t) => {
    const meta = Buffer.alloc(76);
    meta.writeUInt32LE(7, 0); meta.writeUInt32LE(0x43, 4);
    meta.writeUInt8(1, 8); meta.writeUInt8(1, 9); meta.writeUInt8(2, 10);
    meta.writeUInt8(t.hasAlpha ? 1 : 0, 11);
    Buffer.from(`${t.name}\0`, 'utf8').copy(meta, 12);
    const slices = t.slices.map((s) => {
      const raster = Buffer.alloc(14 + s.data.length);
      raster.writeUInt32LE(0x0500, 0); // BGRA8
      raster.writeUInt16LE(s.width, 4); raster.writeUInt16LE(s.height, 6);
      raster.writeUInt8(s.level, 8); raster.writeUInt8(32, 9);
      raster.writeUInt32LE(s.data.length, 10);
      s.data.copy(raster, 14);
      return chunk(0x04, raster);
    });
    return chunk(0x15, Buffer.concat([chunk(0x01, meta), ...slices]));
  });
  return chunk(0x16, Buffer.concat([chunk(0x01, dict), ...items]));
}

export function buildCol1(name, min, max) {
  const v = Buffer.alloc(80);
  v.write('COL1', 0, 'ascii');
  v.writeUInt32LE(80, 4);
  Buffer.from(name, 'ascii').copy(v, 8, 0, 22);
  v.writeUInt16LE(100, 30);
  [...min, ...max, (min[0] + max[0]) / 2, (min[1] + max[1]) / 2, (min[2] + max[2]) / 2].forEach((val, i) => {
    v.writeFloatLE(val, 32 + i * 4);
  });
  v.writeFloatLE(75, 68);
  return v;
}

export function writeSyntheticGtaFidelity(root) {
  rmSync(root, { recursive: true, force: true });
  mkdirSync(join(root, 'data/maps'), { recursive: true });
  mkdirSync(join(root, 'models'), { recursive: true });
  const roofFn = (x, y) => {
    const tile = ((x >> 4) + (y >> 4)) % 2;
    const n = Math.floor((((x * 73 + y * 151) % 97) / 97 - 0.5) * 16);
    return tile === 0 ? [122 + n, 132 + n, 146 + n, 255] : [96 + n, 108 + n, 124 + n, 255];
  };
  const signFn = (x, y) => {
    const border = x < 4 || y < 4 || x >= 60 || y >= 60;
    const hole = ((x >> 3) + (y >> 3)) % 2 === 1;
    if (border || hole) return [20, 30, 44, 0];
    return [250, 84, 62, 255];
  };
  const glassFn = (x, y) => {
    const shine = Math.round(40 * (1 - y / 64));
    return [70 + shine, 150 + shine, 205 + shine, 128];
  };
  const txd = buildTxdTextures([
    {
      name: 'fixture_wall',
      hasAlpha: false,
      slices: [
        { level: 0, width: 64, height: 64, data: bgra8FromFn(bricksFn, 64) },
        { level: 1, width: 32, height: 32, data: bgra8FromFn(bricksFn, 32) },
      ],
    },
    { name: 'fixture_roof', hasAlpha: false, slices: [{ level: 0, width: 64, height: 64, data: bgra8FromFn(roofFn, 64) }] },
    { name: 'fixture_sign', hasAlpha: true, slices: [{ level: 0, width: 64, height: 64, data: bgra8FromFn(signFn, 64) }] },
    { name: 'fixture_glass', hasAlpha: true, slices: [{ level: 0, width: 64, height: 64, data: bgra8FromFn(glassFn, 64) }] },
  ]);
  const mesh = { vertices: [], normals: [], colors: [], uvs: [], triangles: [] };
  const addFace = (pts, normal, mat, uvScale = 1, topColor, bottomColor) => {
    const base = mesh.vertices.length;
    pts.forEach((p, i) => {
      mesh.vertices.push(p);
      mesh.normals.push(normal);
      // prelit BGRA8: brighter for top vertices (z high), dimmer for bottom.
      const bright = i >= 2 ? topColor : bottomColor;
      mesh.colors.push([bright[2], bright[1], bright[0], 255]);
      const uv = [[0, uvScale], [uvScale, uvScale], [uvScale, 0], [0, 0]][i];
      mesh.uvs.push(uv);
    });
    mesh.triangles.push({ idx: [base, base + 1, base + 2], mat }, { idx: [base, base + 2, base + 3], mat });
  };
  const top = [255, 246, 228];
  const bottom = [150, 160, 190];
  addFace([[-40, -40, 0], [40, -40, 0], [40, -40, 90], [-40, -40, 90]], [0, -1, 0], 0, 2, top, bottom);
  addFace([[40, 40, 0], [-40, 40, 0], [-40, 40, 90], [40, 40, 90]], [0, 1, 0], 0, 2, top, bottom);
  addFace([[-40, 40, 0], [-40, -40, 0], [-40, -40, 90], [-40, 40, 90]], [-1, 0, 0], 0, 2, top, bottom);
  addFace([[40, -40, 0], [40, 40, 0], [40, 40, 90], [40, -40, 90]], [1, 0, 0], 0, 2, top, bottom);
  addFace([[-40, -40, 90], [40, -40, 90], [40, 40, 90], [-40, 40, 90]], [0, 0, 1], 1, 2, top, top);
  addFace([[-30, -41, 52], [30, -41, 52], [30, -41, 82], [-30, -41, 82]], [0, -1, 0], 2, 1, top, top);
  addFace([[-28, -41.2, 10], [28, -41.2, 10], [28, -41.2, 42], [-28, -41.2, 42]], [0, -1, 0], 3, 1, bottom, bottom);
  const dff = buildDffMulti(mesh, [
    { color: [255, 255, 255, 255], textureName: 'fixture_wall' },
    { color: [255, 255, 255, 255], textureName: 'fixture_roof' },
    { color: [255, 255, 255, 255], textureName: 'fixture_sign' },
    { color: [255, 255, 255, 200], textureName: 'fixture_glass' },
  ]);
  const img = buildImg([
    { name: 'fixture_multi.dff', data: dff },
    { name: 'fixture_multi_txd.txd', data: txd },
  ]);
  writeFileSync(join(root, 'models/gta3.img'), img);
  writeFileSync(join(root, 'models/fixture_multi.col'), buildCol1('fixture_multi', [-40, -40, 0], [40, 40, 90]));
  writeFileSync(join(root, 'data/gta.dat'), 'IDE data/maps/fixture.ide\nIPL data/maps/fixture.ipl\n');
  writeFileSync(join(root, 'data/maps/fixture.ide'), 'objs\n100, fixture_multi, fixture_multi_txd, 900, 0\nend\n');
  const baseZ = 130;
  const spots = [[-120, 0], [0, 0], [120, 0], [0, 120]];
  writeFileSync(
    join(root, 'data/maps/fixture.ipl'),
    ['inst', ...spots.map(([x, y]) => `100, fixture_multi, 0, ${x}, ${y}, ${baseZ}, 0, 0, 0, 1, -1`), 'end', ''].join('\n'),
  );
  return { instances: spots.length, materials: 4, textures: 4, mipLevels: 2 };
}
