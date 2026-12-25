// Original stylized rendering geometry built from extracted public map data:
// terrain heightfield, road polygons, instanced city blocks/trees, water,
// clouds and landmark markers. No Rockstar meshes or textures are used.

import * as THREE from 'three';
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

function smooth01(edge0: number, edge1: number, v: number): number {
  if (edge0 === edge1) return v >= edge1 ? 1 : 0;
  return clamp01((v - edge0) / (edge1 - edge0));
}

function band(v: number, a: number, b: number, c: number, d: number): number {
  return smooth01(a, b, v) * (1 - smooth01(c, d, v));
}

function terrainColor(field: TerrainField, x: number, y: number, h: number, land: boolean): THREE.Color {
  if (!land) return new THREE.Color('#0d2233');
  const slopeDx = Math.abs(field.heightAt(x + 24, y) - field.heightAt(x - 24, y)) / 48;
  const slopeDy = Math.abs(field.heightAt(x, y + 24) - field.heightAt(x, y - 24)) / 48;
  const slope = Math.hypot(slopeDx, slopeDy);

  const lowGrass = new THREE.Color('#4d7a44');
  const midGrass = new THREE.Color('#6f8b4d');
  const dry = new THREE.Color('#b09a66');
  const rock = new THREE.Color('#8a7f6d');
  const peak = new THREE.Color('#c8bfae');
  const urbanWarm = new THREE.Color('#8e9382');
  const urbanCool = new THREE.Color('#7d898b');

  const wobble = (Math.sin(x * 0.0031) + Math.cos(y * 0.0037)) * 0.5;
  const desertW = smooth01(420, 1250, y + wobble * 420) * smooth01(-1350, -520, x + wobble * 260);
  const losSantosW =
    band(x, -120, 320, 2680, 3000) * band(y, -3000, -2700, -620, -320);
  const sanFierroW =
    band(x, -3000, -2800, -1340, -1040) * band(y, -1150, -780, 1000, 1420);

  let base = mixColor(lowGrass, midGrass, clamp01(h / 140));
  base = mixColor(base, dry, desertW * 0.86);
  base = mixColor(base, urbanWarm, losSantosW * 0.82);
  base = mixColor(base, urbanCool, sanFierroW * 0.78);

  if (h > 170) base = mixColor(base, rock, (h - 170) / 150);
  if (h > 320) base = mixColor(base, peak, (h - 320) / 170);
  if (slope > 0.5) base = mixColor(base, rock, clamp01((slope - 0.5) / 0.8));
  if (desertW < 0.2 && losSantosW < 0.2 && sanFierroW < 0.2 && slope < 0.35) {
    base = mixColor(base, new THREE.Color('#3f6b3a'), 0.18);
  }

  // Subtle deterministic variation so terrain reads as alive, not flat colour.
  const n = Math.sin(x * 0.011) * Math.cos(y * 0.013) + Math.sin((x + y) * 0.0047) * 0.5;
  const lift = 1 + n * 0.055;
  base.r = clamp01(base.r * lift);
  base.g = clamp01(base.g * lift);
  base.b = clamp01(base.b * lift);
  return base;
}

export function buildTerrainGeometry(field: TerrainField, resolution: number): THREE.BufferGeometry {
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
      c.copy(terrainColor(field, wx, wy, land ? rawH : 0, land));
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

function sampleRoadPoints(vector: VectorData): { x: number; y: number }[] {
  const pts: { x: number; y: number }[] = [];
  const step = 18;
  for (const shape of vector.layers.road_core ?? []) {
    for (const contour of shape) {
      for (let i = 0; i < contour.length; i += 1) {
        const a = contour[i];
        const b = contour[(i + 1) % contour.length];
        const dx = b[0] - a[0];
        const dy = b[1] - a[1];
        const len = Math.hypot(dx, dy);
        const n = Math.max(1, Math.ceil(len / step));
        for (let k = 0; k < n; k += 1) {
          pts.push({ x: a[0] + (dx * k) / n, y: a[1] + (dy * k) / n });
        }
      }
    }
  }
  return pts;
}

class RoadIndex {
  private buckets = new Map<string, { x: number; y: number }[]>();
  private cell = 80;

  constructor(pts: { x: number; y: number }[]) {
    for (const p of pts) {
      const key = `${Math.floor(p.x / this.cell)},${Math.floor(p.y / this.cell)}`;
      const arr = this.buckets.get(key);
      if (arr) arr.push(p);
      else this.buckets.set(key, [p]);
    }
  }

  near(cx: number, cy: number, radius: number): { minDist: number; count: number } {
    let minDist = Infinity;
    let count = 0;
    const r2 = radius * radius;
    const c = this.cell;
    const x0 = Math.floor((cx - radius) / c);
    const x1 = Math.floor((cx + radius) / c);
    const y0 = Math.floor((cy - radius) / c);
    const y1 = Math.floor((cy + radius) / c);
    for (let gx = x0; gx <= x1; gx += 1) {
      for (let gy = y0; gy <= y1; gy += 1) {
        const arr = this.buckets.get(`${gx},${gy}`);
        if (!arr) continue;
        for (const p of arr) {
          const dx = p.x - cx;
          const dy = p.y - cy;
          const d2 = dx * dx + dy * dy;
          if (d2 < r2) {
            count += 1;
            if (d2 < minDist * minDist) minDist = Math.sqrt(d2);
          }
        }
      }
    }
    return { minDist, count };
  }
}

function makeBuildingTexture(): THREE.CanvasTexture {
  const canvas = document.createElement('canvas');
  canvas.width = 64;
  canvas.height = 64;
  const ctx = canvas.getContext('2d');
  if (ctx) {
    ctx.fillStyle = '#d7dbe1';
    ctx.fillRect(0, 0, 64, 64);
    const rng = mulberry32(1337);
    const cols = 4;
    const rows = 6;
    for (let r = 0; r < rows; r += 1) {
      for (let c = 0; c < cols; c += 1) {
        const lit = rng() > 0.72;
        ctx.fillStyle = lit ? '#ffe4a3' : rng() > 0.5 ? '#3d4a5d' : '#526078';
        ctx.fillRect(c * 16 + 4, r * 10 + 4, 8, 5);
      }
    }
    ctx.fillStyle = 'rgba(255,255,255,0.16)';
    ctx.fillRect(0, 0, 64, 3);
  }
  const tex = new THREE.CanvasTexture(canvas);
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.magFilter = THREE.LinearFilter;
  tex.anisotropy = 2;
  return tex;
}

export interface CityBuildings {
  mesh: THREE.InstancedMesh;
  count: number;
  centers: { x: number; y: number; height: number }[];
}

export function buildCity(field: TerrainField, vector: VectorData, maxBuildings: number): CityBuildings {
  const roadIndex = new RoadIndex(sampleRoadPoints(vector));
  const rng = mulberry32(20261225);
  const step = 56;
  const candidates: { x: number; y: number; density: number; height: number }[] = [];
  for (let y = -2950; y <= 2950; y += step) {
    for (let x = -2950; x <= 2950; x += step) {
      const jx = x + (rng() - 0.5) * 18;
      const jy = y + (rng() - 0.5) * 18;
      if (!field.landAt(jx, jy)) continue;
      const ground = field.groundAt(jx, jy);
      if (ground < 1 || ground > 180) continue;
      const near = roadIndex.near(jx, jy, 92);
      if (near.count < 4 || near.minDist < 18 || near.minDist > 84) continue;
      const density = near.count;
      if (density < 4) continue;
      candidates.push({ x: jx, y: jy, density, height: ground });
    }
  }
  candidates.sort((a, b) => b.density - a.density);
  const chosen = candidates.slice(0, maxBuildings);
  const boxGeo = new THREE.BoxGeometry(1, 1, 1);
  const mat = new THREE.MeshLambertMaterial({ map: makeBuildingTexture(), color: 0xffffff });
  const mesh = new THREE.InstancedMesh(boxGeo, mat, chosen.length);
  mesh.frustumCulled = false;
  const dummy = new THREE.Object3D();
  const palette = ['#d9dde2', '#e3d7c2', '#d3c3ab', '#c9d3dd', '#eadfd0', '#c7c1b6', '#dfcab8'];
  const color = new THREE.Color();
  const centers: { x: number; y: number; height: number }[] = [];
  chosen.forEach((cand, i) => {
    const r = mulberry32(Math.floor(cand.x * 31 + cand.y * 17) >>> 0);
    const w = 11 + r() * 12;
    const d = 11 + r() * 12;
    const h = 8 + r() * (cand.density > 24 ? 44 : 24);
    dummy.position.set(cand.x, cand.height + h / 2 - 0.3, -cand.y);
    dummy.scale.set(w, h, d);
    dummy.rotation.set(0, (Math.floor(r() * 4) * Math.PI) / 2 + (r() - 0.5) * 0.12, 0);
    dummy.updateMatrix();
    mesh.setMatrixAt(i, dummy.matrix);
    color.set(palette[Math.floor(r() * palette.length)]);
    mesh.setColorAt(i, color);
    if (i % 3 === 0) centers.push({ x: cand.x, y: cand.y, height: h });
  });
  mesh.instanceMatrix.needsUpdate = true;
  if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
  return { mesh, count: chosen.length, centers };
}

export function buildTrees(
  field: TerrainField,
  vector: VectorData,
  maxTrees: number,
): { trunks: THREE.InstancedMesh; crowns: THREE.InstancedMesh; count: number } {
  const roadIndex = new RoadIndex(sampleRoadPoints(vector));
  const rng = mulberry32(424242);
  const step = 52;
  const spots: { x: number; y: number; h: number }[] = [];
  for (let y = -2940; y <= 2940; y += step) {
    for (let x = -2940; x <= 2940; x += step) {
      const jx = x + (rng() - 0.5) * 36;
      const jy = y + (rng() - 0.5) * 36;
      if (!field.landAt(jx, jy)) continue;
      const h = field.groundAt(jx, jy);
      if (h < 2 || h > 230) continue;
      const desert = jx > -650 && jy > 650;
      if (desert && rng() > 0.16) continue;
      const near = roadIndex.near(jx, jy, 44);
      if (near.minDist < 26) continue;
      if (rng() > 0.42) continue;
      spots.push({ x: jx, y: jy, h });
    }
  }
  // deterministic shuffle-ish pick across the whole island
  spots.sort((a, b) => Math.sin(a.x * 0.07 + a.y * 0.11) - Math.sin(b.x * 0.07 + b.y * 0.11));
  const chosen = spots.slice(0, maxTrees);
  const trunkGeo = new THREE.CylinderGeometry(0.55, 0.85, 5, 5);
  trunkGeo.translate(0, 2.5, 0);
  const crownGeo = new THREE.ConeGeometry(5.2, 13, 7);
  crownGeo.translate(0, 10, 0);
  const trunkMat = new THREE.MeshLambertMaterial({ color: 0x5a4630 });
  const crownMat = new THREE.MeshLambertMaterial({ color: 0xffffff });
  const trunks = new THREE.InstancedMesh(trunkGeo, trunkMat, chosen.length);
  const crowns = new THREE.InstancedMesh(crownGeo, crownMat, chosen.length);
  trunks.frustumCulled = false;
  crowns.frustumCulled = false;
  const dummy = new THREE.Object3D();
  const color = new THREE.Color();
  const greens = ['#2f6b3a', '#3d7a42', '#4b8548', '#356c44', '#587f3f'];
  chosen.forEach((s, i) => {
    const r = mulberry32(Math.floor(s.x * 13 + s.y * 29) >>> 0);
    const scale = 0.65 + r() * 0.85;
    dummy.position.set(s.x, s.h - 0.2, -s.y);
    dummy.scale.setScalar(scale);
    dummy.rotation.set(0, r() * Math.PI * 2, 0);
    dummy.updateMatrix();
    trunks.setMatrixAt(i, dummy.matrix);
    crowns.setMatrixAt(i, dummy.matrix);
    color.set(greens[Math.floor(r() * greens.length)]);
    crowns.setColorAt(i, color);
  });
  trunks.instanceMatrix.needsUpdate = true;
  crowns.instanceMatrix.needsUpdate = true;
  if (crowns.instanceColor) crowns.instanceColor.needsUpdate = true;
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
