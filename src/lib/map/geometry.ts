// Stylized rendering geometry built strictly from extracted public map data:
// heightfield terrain, road polygons, real OSAM mapped building footprints/trees
// and landuse tints, water, clouds and landmark markers. No Rockstar meshes or
// textures are used and no map placements are invented.

import * as THREE from 'three';
import { mergeGeometries } from 'three/examples/jsm/utils/BufferGeometryUtils.js';
import type { TerrainField } from './elevation';
import type { VectorData } from '../api';

export const WORLD_HALF = 3000;

function mulberry32(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a += 0x6d2b79f5;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function clamp01(v: number): number {
  return Math.max(0, Math.min(1, v));
}

function mixColor(a: THREE.Color, b: THREE.Color, t: number): THREE.Color {
  return a.clone().lerp(b, clamp01(t));
}

export interface MapLanduse {
  kind: string;
  pts: number[][];
}

export interface MapBuilding {
  pts: number[][];
  cx: number;
  cy: number;
  kind: string;
  name?: string;
}

export interface MapPlacements {
  transform: string;
  buildings: MapBuilding[];
  trees: { x: number; y: number }[];
  landuse: MapLanduse[];
  pois: { x: number; y: number; category: string; name?: string }[];
}

export interface LanduseMask {
  size: number;
  /** index into LANDUSE_PALETTE per cell, 0 = unmapped/neutral */
  cells: Uint8Array;
}

/** Real OSAM landuse categories (CC-BY-SA-3.0) -> subtle terrain tints. */
const LANDUSE_COLORS: Record<string, { color: string; rgb: [number, number, number]; tint: THREE.Color; weight: number }> = {
  sand: { color: '#d8c58d', rgb: [216, 197, 141], tint: new THREE.Color('#c9b47c'), weight: 0.8 },
  forest: { color: '#355f3e', rgb: [53, 95, 62], tint: new THREE.Color('#3c6a45'), weight: 0.6 },
  grass: { color: '#587a4a', rgb: [88, 122, 74], tint: new THREE.Color('#5a7d4c'), weight: 0.45 },
  residential: { color: '#8f9188', rgb: [143, 145, 136], tint: new THREE.Color('#8a8d84'), weight: 0.32 },
  industrial: { color: '#7e8389', rgb: [126, 131, 137], tint: new THREE.Color('#777c83'), weight: 0.4 },
  farm: { color: '#93985f', rgb: [147, 152, 95], tint: new THREE.Color('#8d925c'), weight: 0.45 },
};
const LANDUSE_ORDER = Object.keys(LANDUSE_COLORS);
const LANDUSE_CODES = LANDUSE_ORDER.map((k) => LANDUSE_COLORS[k].rgb);

/** Rasterize real mapped OSAM landuse polygons into a compact tint grid. */
export function buildLanduseMask(placements: MapPlacements, size = 256): LanduseMask {
  const cells = new Uint8Array(size * size);
  if (!placements.landuse || placements.landuse.length === 0) return { size, cells };
  const canvas = document.createElement('canvas');
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext('2d');
  if (!ctx) return { size, cells };
  ctx.fillStyle = '#000000';
  ctx.fillRect(0, 0, size, size);
  for (const area of placements.landuse) {
    const def = LANDUSE_COLORS[area.kind];
    if (!def || area.pts.length < 3) continue;
    ctx.fillStyle = def.color;
    ctx.beginPath();
    area.pts.forEach((p, i) => {
      const px = ((p[0] + WORLD_HALF) / (WORLD_HALF * 2)) * size;
      const py = ((WORLD_HALF - p[1]) / (WORLD_HALF * 2)) * size;
      if (i === 0) ctx.moveTo(px, py);
      else ctx.lineTo(px, py);
    });
    ctx.closePath();
    ctx.fill();
  }
  const data = ctx.getImageData(0, 0, size, size).data;
  for (let i = 0; i < size * size; i += 1) {
    const r = data[i * 4];
    const g = data[i * 4 + 1];
    const b = data[i * 4 + 2];
    if (r + g + b < 30) continue;
    let best = 0;
    let bestD = Infinity;
    for (let k = 0; k < LANDUSE_CODES.length; k += 1) {
      const [cr, cg, cb] = LANDUSE_CODES[k];
      const d = (r - cr) ** 2 + (g - cg) ** 2 + (b - cb) ** 2;
      if (d < bestD) {
        bestD = d;
        best = k;
      }
    }
    if (bestD < 6000) cells[i] = best + 1;
  }
  return { size, cells };
}

function landuseAt(mask: LanduseMask | undefined, x: number, y: number): string | null {
  if (!mask) return null;
  const ix = Math.floor(((x + WORLD_HALF) / (WORLD_HALF * 2)) * mask.size);
  const iy = Math.floor(((WORLD_HALF - y) / (WORLD_HALF * 2)) * mask.size);
  if (ix < 0 || iy < 0 || ix >= mask.size || iy >= mask.size) return null;
  const code = mask.cells[iy * mask.size + ix];
  if (code === 0) return null;
  return LANDUSE_ORDER[code - 1] ?? null;
}

/** Neutral elevation-based land colour; real OSAM landuse areas tint where mapped. */
function terrainColor(
  field: TerrainField,
  x: number,
  y: number,
  h: number,
  land: boolean,
  mask?: LanduseMask,
): THREE.Color {
  if (!land) return new THREE.Color('#0d2233');
  const slopeDx = Math.abs(field.heightAt(x + 24, y) - field.heightAt(x - 24, y)) / 48;
  const slopeDy = Math.abs(field.heightAt(x, y + 24) - field.heightAt(x, y - 24)) / 48;
  const slope = Math.hypot(slopeDx, slopeDy);

  const low = new THREE.Color('#5c7751');
  const mid = new THREE.Color('#7c8560');
  const high = new THREE.Color('#9a917c');
  const rock = new THREE.Color('#8a857b');
  const peak = new THREE.Color('#cbc5b7');

  let base = mixColor(low, mid, clamp01(h / 160));
  if (h > 210) base = mixColor(base, high, clamp01((h - 210) / 120));
  if (h > 300) base = mixColor(base, rock, clamp01((h - 300) / 130));
  if (h > 380) base = mixColor(base, peak, clamp01((h - 380) / 140));
  if (slope > 0.5) base = mixColor(base, rock, clamp01((slope - 0.5) / 0.8));

  const lu = landuseAt(mask, x, y);
  if (lu) {
    const def = LANDUSE_COLORS[lu];
    if (def) base = mixColor(base, def.tint, def.weight);
  }
  // Subtle deterministic variation so terrain reads as alive, not flat colour.
  const n = Math.sin(x * 0.011) * Math.cos(y * 0.013) + Math.sin((x + y) * 0.0047) * 0.5;
  const lift = 1 + n * 0.045;
  base.r = clamp01(base.r * lift);
  base.g = clamp01(base.g * lift);
  base.b = clamp01(base.b * lift);
  return base;
}

export function buildTerrainGeometry(
  field: TerrainField,
  resolution: number,
  mask?: LanduseMask,
): THREE.BufferGeometry {
  const verts = (resolution + 1) * (resolution + 1);
  const positions = new Float32Array(verts * 3);
  const colors = new Float32Array(verts * 3);
  const indices = new Uint32Array(resolution * resolution * 6);
  const c = new THREE.Color();
  let vi = 0;
  for (let iy = 0; iy <= resolution; iy += 1) {
    const wy = -WORLD_HALF + (iy / resolution) * WORLD_HALF * 2;
    for (let ix = 0; ix <= resolution; ix += 1) {
      const wx = -WORLD_HALF + (ix / resolution) * WORLD_HALF * 2;
      const land = field.landAt(wx, wy);
      const rawH = field.heightAt(wx, wy);
      const h = land ? Math.max(0.35, rawH) : -16;
      positions[vi * 3] = wx;
      positions[vi * 3 + 1] = h;
      positions[vi * 3 + 2] = -wy;
      c.copy(terrainColor(field, wx, wy, land ? rawH : 0, land, mask));
      colors[vi * 3] = c.r;
      colors[vi * 3 + 1] = c.g;
      colors[vi * 3 + 2] = c.b;
      vi += 1;
    }
  }
  let ii = 0;
  const row = resolution + 1;
  for (let iy = 0; iy < resolution; iy += 1) {
    for (let ix = 0; ix < resolution; ix += 1) {
      const a = iy * row + ix;
      const b = a + 1;
      const d = a + row;
      const e = d + 1;
      indices[ii++] = a;
      indices[ii++] = b;
      indices[ii++] = d;
      indices[ii++] = b;
      indices[ii++] = e;
      indices[ii++] = d;
    }
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
  geo.setAttribute('color', new THREE.BufferAttribute(colors, 3));
  geo.setIndex(new THREE.BufferAttribute(indices, 1));
  geo.computeVertexNormals();
  geo.computeBoundingSphere();
  return geo;
}

/** Builder matched to the terrain grid so the road texture drapes over the
 * terrain; water cells sit just above sea level so bridges stay visible. */
export function buildRoadOverlayGeometry(field: TerrainField, resolution: number): THREE.BufferGeometry {
  const verts = (resolution + 1) * (resolution + 1);
  const positions = new Float32Array(verts * 3);
  const uvs = new Float32Array(verts * 2);
  const indices = new Uint32Array(resolution * resolution * 6);
  let vi = 0;
  for (let iy = 0; iy <= resolution; iy += 1) {
    const wy = -WORLD_HALF + (iy / resolution) * WORLD_HALF * 2;
    for (let ix = 0; ix <= resolution; ix += 1) {
      const wx = -WORLD_HALF + (ix / resolution) * WORLD_HALF * 2;
      const land = field.landAt(wx, wy);
      const h = land ? Math.max(0.35, field.heightAt(wx, wy)) : 1.9;
      positions[vi * 3] = wx;
      positions[vi * 3 + 1] = h + 0.65;
      positions[vi * 3 + 2] = -wy;
      uvs[vi * 2] = (wx + WORLD_HALF) / (WORLD_HALF * 2);
      uvs[vi * 2 + 1] = (wy + WORLD_HALF) / (WORLD_HALF * 2);
      vi += 1;
    }
  }
  let ii = 0;
  const row = resolution + 1;
  for (let iy = 0; iy < resolution; iy += 1) {
    for (let ix = 0; ix < resolution; ix += 1) {
      const a = iy * row + ix;
      const b = a + 1;
      const d = a + row;
      const e = d + 1;
      indices[ii++] = a;
      indices[ii++] = b;
      indices[ii++] = d;
      indices[ii++] = b;
      indices[ii++] = e;
      indices[ii++] = d;
    }
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.BufferAttribute(positions, 3));
  geo.setAttribute('uv', new THREE.BufferAttribute(uvs, 2));
  geo.setIndex(new THREE.BufferAttribute(indices, 1));
  geo.computeVertexNormals();
  geo.computeBoundingSphere();
  return geo;
}

export function fillCompoundShapes(
  ctx: CanvasRenderingContext2D,
  shapes: number[][][][],
  size: number,
  fill: string | ((ctx: CanvasRenderingContext2D) => void),
): void {
  for (const shape of shapes) {
    ctx.beginPath();
    for (const contour of shape) {
      if (contour.length < 3) continue;
      for (let i = 0; i < contour.length; i += 1) {
        const px = ((contour[i][0] + WORLD_HALF) / (WORLD_HALF * 2)) * size;
        const py = ((WORLD_HALF - contour[i][1]) / (WORLD_HALF * 2)) * size;
        if (i === 0) ctx.moveTo(px, py);
        else ctx.lineTo(px, py);
      }
      ctx.closePath();
    }
    if (typeof fill === 'function') fill(ctx);
    else {
      ctx.fillStyle = fill;
      ctx.fill('nonzero');
    }
  }
}

/** Renders the extracted vector layers (roads/offroad) to a transparent
 * Canvas2D texture, preserving compound-path fill semantics exactly like SVG. */
export function buildRoadTexture(vector: VectorData, size: number): THREE.CanvasTexture {
  const canvas = document.createElement('canvas');
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext('2d');
  if (ctx) {
    ctx.clearRect(0, 0, size, size);
    ctx.lineJoin = 'round';
    const layers: [string, string][] = [
      ['offroad', 'rgba(190, 166, 122, 0.95)'],
      ['road_casing', 'rgba(158, 168, 178, 0.97)'],
      ['road_core', 'rgba(38, 47, 60, 0.98)'],
      ['road_detail', 'rgba(198, 205, 212, 0.95)'],
    ];
    for (const [layer, color] of layers) {
      const shapes = vector.layers[layer];
      if (shapes && shapes.length > 0) fillCompoundShapes(ctx, shapes, size, color);
    }
  }
  const tex = new THREE.CanvasTexture(canvas);
  tex.flipY = false;
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.magFilter = THREE.LinearFilter;
  tex.minFilter = THREE.LinearMipmapLinearFilter;
  tex.generateMipmaps = true;
  tex.anisotropy = 2;
  tex.needsUpdate = true;
  return tex;
}

/** Stylized extruded prism of one real mapped building footprint (OSAM). */
function buildingPrism(pts: number[][], base: number, top: number, hex: string): THREE.BufferGeometry {
  const pos: number[] = [];
  const n = pts.length;
  for (let i = 0; i < n; i += 1) {
    const a = pts[i];
    const b = pts[(i + 1) % n];
    pos.push(a[0], base, -a[1], b[0], base, -b[1], b[0], top, -b[1]);
    pos.push(a[0], base, -a[1], b[0], top, -b[1], a[0], top, -a[1]);
  }
  const contour = pts.map((q) => new THREE.Vector2(q[0], q[1]));
  const faces = THREE.ShapeUtils.triangulateShape(contour, []);
  for (const face of faces) {
    const a = pts[face[0]];
    const b = pts[face[1]];
    const c = pts[face[2]];
    pos.push(a[0], top, -a[1], b[0], top, -b[1], c[0], top, -c[1]);
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3));
  geo.computeVertexNormals();
  const col = new THREE.Color(hex);
  const colors = new Float32Array((pos.length / 3) * 3);
  for (let i = 0; i < colors.length; i += 3) {
    colors[i] = col.r;
    colors[i + 1] = col.g;
    colors[i + 2] = col.b;
  }
  geo.setAttribute('color', new THREE.BufferAttribute(colors, 3));
  return geo;
}

/** Neutral colour by real OSM building/amenity kind (no random colours). */
function buildingColor(kind: string): string {
  if (kind === 'roof') return '#aab3bb';
  if (kind === 'hangar') return '#a3b0ba';
  if (kind === 'terrace') return '#c6c0b4';
  if (kind === 'police' || kind === 'hospital' || kind === 'fire_station') return '#d2cec4';
  if (kind === 'fast_food' || kind === 'restaurant' || kind === 'shop' || kind === 'convenience') return '#d7d0bf';
  if (kind === 'industrial') return '#b3b5b2';
  return '#cbc6ba';
}

export interface PlacedBuildings {
  mesh: THREE.Mesh | null;
  count: number;
}

/** Real building footprints from OSAM, extruded with a stylized uniform height.
 * Position/shape/rotation all come from the mapped footprint; height has no
 * dataset field so a single constant stylized height is used (never random). */
export function buildPlacedBuildings(
  field: TerrainField,
  placements: MapPlacements,
  maxBuildings: number,
): PlacedBuildings {
  const chosen = placements.buildings.slice(0, maxBuildings);
  const height = 5;
  let merged: THREE.BufferGeometry[] = [];
  for (const b of chosen) {
    if (!b.pts || b.pts.length < 3) continue;
    const ground = field.groundAt(b.cx, b.cy);
    const base = Math.max(0.3, ground - 0.35);
    merged.push(buildingPrism(b.pts, base, Math.max(0.4, ground) + height, buildingColor(b.kind)));
  }
  if (merged.length === 0) return { mesh: null, count: 0 };
  let geometry: THREE.BufferGeometry;
  if (merged.length === 1) geometry = merged[0];
  else {
    geometry = mergeGeometries(merged, false) ?? merged[0];
  }
  const mat = new THREE.MeshLambertMaterial({ vertexColors: true, side: THREE.DoubleSide });
  const mesh = new THREE.Mesh(geometry, mat);
  mesh.frustumCulled = false;
  merged = [];
  return { mesh, count: chosen.length };
}

export interface PlacedTrees {
  trunks: THREE.InstancedMesh;
  crowns: THREE.InstancedMesh;
  count: number;
}

/** Real mapped tree nodes from OSAM; fixed stylized shape, no random size/colour. */
export function buildPlacedTrees(
  field: TerrainField,
  placements: MapPlacements,
  maxTrees: number,
): PlacedTrees {
  const chosen = placements.trees.slice(0, maxTrees);
  const trunkGeo = new THREE.CylinderGeometry(0.28, 0.4, 3.2, 6);
  trunkGeo.translate(0, 1.6, 0);
  const crownGeo = new THREE.ConeGeometry(2.3, 5.0, 7);
  crownGeo.translate(0, 5.4, 0);
  const trunkMat = new THREE.MeshLambertMaterial({ color: 0x5a4630 });
  const crownMat = new THREE.MeshLambertMaterial({ color: 0x356b3f });
  const trunks = new THREE.InstancedMesh(trunkGeo, trunkMat, Math.max(1, chosen.length));
  const crowns = new THREE.InstancedMesh(crownGeo, crownMat, Math.max(1, chosen.length));
  trunks.count = chosen.length;
  crowns.count = chosen.length;
  trunks.frustumCulled = false;
  crowns.frustumCulled = false;
  const dummy = new THREE.Object3D();
  chosen.forEach((s, i) => {
    const h = field.groundAt(s.x, s.y);
    dummy.position.set(s.x, Math.max(0.3, h) - 0.15, -s.y);
    dummy.scale.setScalar(1);
    dummy.rotation.set(0, 0, 0);
    dummy.updateMatrix();
    trunks.setMatrixAt(i, dummy.matrix);
    crowns.setMatrixAt(i, dummy.matrix);
  });
  trunks.instanceMatrix.needsUpdate = true;
  crowns.instanceMatrix.needsUpdate = true;
  return { trunks, crowns, count: chosen.length };
}

export interface WaterMesh {
  mesh: THREE.Mesh;
  uniforms: { uTime: { value: number } };
}

export function createWater(landmaskBytes: Uint8Array): WaterMesh {
  const maskData = new Uint8Array(256 * 256 * 4);
  for (let i = 0; i < 256 * 256; i += 1) {
    const v = landmaskBytes[i];
    maskData[i * 4] = v;
    maskData[i * 4 + 1] = v;
    maskData[i * 4 + 2] = v;
    maskData[i * 4 + 3] = 255;
  }
  const maskTex = new THREE.DataTexture(maskData, 256, 256, THREE.RGBAFormat);
  maskTex.magFilter = THREE.LinearFilter;
  maskTex.minFilter = THREE.LinearFilter;
  maskTex.needsUpdate = true;

  const uniforms = { uTime: { value: 0 }, uMask: { value: maskTex } };
  const geo = new THREE.PlaneGeometry(18000, 18000, 1, 1);
  geo.rotateX(-Math.PI / 2);
  const mat = new THREE.ShaderMaterial({
    uniforms,
    transparent: true,
    depthWrite: false,
    vertexShader: `
      varying vec3 vWorld;
      void main() {
        vec4 wp = modelMatrix * vec4(position, 1.0);
        vWorld = wp.xyz;
        gl_Position = projectionMatrix * viewMatrix * wp;
      }
    `,
    fragmentShader: `
      uniform float uTime;
      uniform sampler2D uMask;
      varying vec3 vWorld;

      void main() {
        vec2 uv = vec2((vWorld.x + 4500.0) / 9000.0, (-vWorld.z + 4500.0) / 9000.0);
        // land mask stored in world x/y (y = -z)
        vec2 muv = vec2((vWorld.x + 3000.0) / 6000.0, (-vWorld.z + 3000.0) / 6000.0);
        float land = 0.0;
        if (muv.x > 0.0 && muv.x < 1.0 && muv.y > 0.0 && muv.y < 1.0) {
          land = texture2D(uMask, muv).r / 255.0;
          float shore = 0.0;
          vec2 o = vec2(0.012, 0.0);
          shore += texture2D(uMask, muv + o).r / 255.0;
          shore += texture2D(uMask, muv - o).r / 255.0;
          shore += texture2D(uMask, muv + vec2(0.0, 0.012)).r / 255.0;
          shore += texture2D(uMask, muv - vec2(0.0, 0.012)).r / 255.0;
          float shallow = clamp((shore * 0.25 + land), 0.0, 1.0);
          float wave = sin(vWorld.x * 0.012 + uTime * 0.7) * 0.5 + 0.5;
          float wave2 = sin(vWorld.z * 0.018 - uTime * 0.5) * 0.5 + 0.5;
          vec3 deep = vec3(0.035, 0.16, 0.31);
          vec3 turq = vec3(0.09, 0.44, 0.55);
          vec3 col = mix(deep, turq, shallow * 0.75 + wave * wave2 * 0.08);
          float glint = pow(wave * wave2, 8.0) * 0.35;
          col += vec3(0.55, 0.8, 0.9) * glint;
          float fade = smoothstep(2500.0, 7000.0, length(vWorld.xz));
          col = mix(col, vec3(0.10, 0.17, 0.25), fade * 0.7);
          gl_FragColor = vec4(col, 0.93);
          return;
        }
        float wave = sin(vWorld.x * 0.01 + uTime * 0.4) * 0.5 + 0.5;
        vec3 base = mix(vec3(0.03, 0.13, 0.26), vec3(0.05, 0.2, 0.36), wave * 0.4);
        float fade = smoothstep(2500.0, 8000.0, length(vWorld.xz));
        base = mix(base, vec3(0.10, 0.17, 0.25), fade * 0.85);
        gl_FragColor = vec4(base, 0.96);
      }
    `,
  });
  const mesh = new THREE.Mesh(geo, mat);
  mesh.position.y = 0;
  mesh.renderOrder = 1;
  return { mesh, uniforms };
}

export interface CloudField {
  group: THREE.Group;
  sprites: { sprite: THREE.Sprite; speed: number }[];
}

export function createClouds(count: number): CloudField {
  const canvas = document.createElement('canvas');
  canvas.width = 128;
  canvas.height = 128;
  const ctx = canvas.getContext('2d');
  if (ctx) {
    const grad = ctx.createRadialGradient(64, 64, 6, 64, 64, 62);
    grad.addColorStop(0, 'rgba(255,255,255,0.75)');
    grad.addColorStop(0.45, 'rgba(235,244,255,0.35)');
    grad.addColorStop(1, 'rgba(255,255,255,0)');
    ctx.fillStyle = grad;
    ctx.fillRect(0, 0, 128, 128);
  }
  const tex = new THREE.CanvasTexture(canvas);
  const group = new THREE.Group();
  const rng = mulberry32(9090);
  const sprites: { sprite: THREE.Sprite; speed: number }[] = [];
  for (let i = 0; i < count; i += 1) {
    const mat = new THREE.SpriteMaterial({
      map: tex,
      transparent: true,
      opacity: 0.22 + rng() * 0.16,
      depthWrite: false,
    });
    const sprite = new THREE.Sprite(mat);
    const px = -3600 + rng() * 7200;
    const pz = -3600 + rng() * 7200;
    sprite.position.set(px, 520 + rng() * 460, pz);
    const s = 800 + rng() * 1000;
    sprite.scale.set(s * (1.6 + rng()), s * 0.55, 1);
    sprites.push({ sprite, speed: 10 + rng() * 16 });
    group.add(sprite);
  }
  return { group, sprites };
}

export interface MarkerObject {
  group: THREE.Group;
  beamMat: THREE.MeshBasicMaterial;
  ringMat: THREE.MeshBasicMaterial;
  ring: THREE.Mesh;
  beam: THREE.Mesh;
  phase: number;
}

export function createMarker(colorHex: string): MarkerObject {
  const group = new THREE.Group();
  const color = new THREE.Color(colorHex);
  const beamMat = new THREE.MeshBasicMaterial({
    color,
    transparent: true,
    opacity: 0.36,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
  });
  const beam = new THREE.Mesh(new THREE.CylinderGeometry(4, 14, 120, 10, 1, true), beamMat);
  beam.position.y = 60;
  group.add(beam);
  const ringMat = new THREE.MeshBasicMaterial({
    color,
    transparent: true,
    opacity: 0.85,
    depthWrite: false,
  });
  const ring = new THREE.Mesh(new THREE.TorusGeometry(34, 2.6, 6, 42), ringMat);
  ring.rotation.x = Math.PI / 2;
  ring.position.y = 2.5;
  group.add(ring);
  return { group, beamMat, ringMat, ring, beam, phase: Math.random() * Math.PI * 2 };
}

export function markerPulse(marker: MarkerObject, time: number): void {
  const p = 0.5 + 0.5 * Math.sin(time * 2.2 + marker.phase);
  const s = 0.82 + p * 0.35;
  marker.ring.scale.setScalar(s);
  marker.ringMat.opacity = 0.35 + 0.5 * (1 - p);
  marker.beamMat.opacity = 0.18 + 0.2 * p;
}
