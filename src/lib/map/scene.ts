// Three.js scene for the stylized San Andreas map: camera controls, landmarks,
// fly-to bookmarks, minimap and adaptive weak-PC quality.

import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import type { Place, VectorData } from '../api';
import { TerrainField } from './elevation';
import {
  buildCity,
  buildRoadOverlayGeometry,
  buildRoadTexture,
  buildTerrainGeometry,
  buildTrees,
  createClouds,
  createMarker,
  createWater,
  fillCompoundShapes,
  markerPulse,
  type CloudField,
  type MarkerObject,
  type WaterMesh,
} from './geometry';
import { faPlaceName } from '../places';
import { detectQualityTier, pixelRatioFor, QUALITY_CONFIGS, type QualityTier } from './quality';

export type { QualityTier };

export interface SceneOptions {
  canvas: HTMLCanvasElement;
  labelLayer: HTMLElement;
  minimap: HTMLCanvasElement;
  field: TerrainField;
  vector: VectorData;
  landmaskBytes: Uint8Array;
  markers: Place[];
  quality?: QualityTier;
  onStats?: (stats: { fps: number; p95Ms: number; quality: QualityTier; drawCalls: number }) => void;
}

export interface PerfSnapshot {
  ready: boolean;
  fps: number;
  p95Ms: number;
  quality: QualityTier;
  drawCalls: number;
  triangles: number;
  buildings: number;
  trees: number;
}

interface LabelItem {
  el: HTMLDivElement;
  pos: THREE.Vector3;
  place: Place;
}

interface Flight {
  startTime: number;
  duration: number;
  fromPos: THREE.Vector3;
  toPos: THREE.Vector3;
  fromTarget: THREE.Vector3;
  toTarget: THREE.Vector3;
}

interface MiniView {
  targetX: number;
  targetY: number;
  camX: number;
  camZ: number;
}

declare global {
  interface Window {
    __SANFORGE_PERF?: PerfSnapshot;
    __SANFORGE_READY?: boolean;
    __SANFORGE_QUALITY?: QualityTier;
  }
}

function detectQuality(override?: QualityTier): QualityTier {
  const nav = navigator as Navigator & { deviceMemory?: number };
  return detectQualityTier({
    override,
    search: window.location.search,
    cores: nav.hardwareConcurrency ?? 4,
    memoryGb: nav.deviceMemory ?? 4,
  });
}

function easeInOutCubic(t: number): number {
  return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
}

export class SanAndreasScene {
  private opts: SceneOptions;
  private quality: QualityTier;
  private renderer: THREE.WebGLRenderer;
  private scene: THREE.Scene;
  private camera: THREE.PerspectiveCamera;
  private controls: OrbitControls;
  private water: WaterMesh;
  private clouds: CloudField;
  private markers: { marker: MarkerObject; place: Place }[] = [];
  private labels: LabelItem[] = [];
  private minimapCtx: CanvasRenderingContext2D | null;
  private minimapBase: HTMLCanvasElement;
  private miniView: MiniView = { targetX: 0, targetY: 0, camX: 0, camZ: 500 };
  private flight: Flight | null = null;
  private raf = 0;
  private clock = new THREE.Clock();
  private elapsed = 0;
  private disposed = false;
  private keys = new Set<string>();
  private frameTimes: number[] = [];
  private lastStatsAt = 0;
  private statsAccum = 0;
  private startedAt = 0;
  private fps = 0;
  private p95 = 0;
  private lowered = false;
  private adaptiveAllowed = false;
  private resizeObserver: ResizeObserver | null = null;
  private terrainLod: THREE.LOD;
  private markerLabelsHover: string | null = null;
  private roadMaterial: THREE.MeshLambertMaterial;

  constructor(opts: SceneOptions) {
    this.opts = opts;
    this.quality = detectQuality(opts.quality);
    const fixedQuality = Boolean(opts.quality) || new URLSearchParams(window.location.search).has('quality');
    this.adaptiveAllowed = !fixedQuality;
    window.__SANFORGE_QUALITY = this.quality;
    const qcfg = QUALITY_CONFIGS[this.quality];
    const canvas = opts.canvas;
    this.renderer = new THREE.WebGLRenderer({
      canvas,
      antialias: qcfg.antialias,
      powerPreference: 'high-performance',
    });
    this.renderer.setPixelRatio(pixelRatioFor(this.quality, window.devicePixelRatio || 1));
    this.renderer.setClearColor('#0a1624');
    this.renderer.outputColorSpace = THREE.SRGBColorSpace;
    this.renderer.toneMapping = THREE.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1.08;

    this.scene = new THREE.Scene();
    this.scene.fog = new THREE.FogExp2('#13263a', 0.000085);

    this.camera = new THREE.PerspectiveCamera(46, 1, 5, 22000);
    this.camera.position.set(100, 3550, 4200);

    this.controls = new OrbitControls(this.camera, canvas);
    this.controls.enableDamping = true;
    this.controls.dampingFactor = 0.075;
    this.controls.minDistance = 30;
    this.controls.maxDistance = 7200;
    this.controls.maxPolarAngle = Math.PI * 0.485;
    this.controls.minPolarAngle = 0.08;
    this.controls.target.set(0, 60, 0);
    this.controls.screenSpacePanning = false;
    this.controls.zoomSpeed = 0.9;
    this.controls.rotateSpeed = 0.65;
    this.controls.panSpeed = 0.9;

    this.buildSkyAndLights();
    const roadTexture = buildRoadTexture(opts.vector, qcfg.roadTextureSize);
    this.roadMaterial = new THREE.MeshLambertMaterial({
      map: roadTexture,
      transparent: true,
      depthWrite: false,
      polygonOffset: true,
      polygonOffsetFactor: -2,
      polygonOffsetUnits: -2,
      alphaTest: 0.02,
    });
    this.terrainLod = this.buildTerrain();
    this.scene.add(this.terrainLod);

    this.water = createWater(opts.landmaskBytes);
    this.scene.add(this.water.mesh);

    this.buildNature();

    this.clouds = createClouds(qcfg.clouds);
    this.clouds.group.visible = this.quality !== 'low';
    this.scene.add(this.clouds.group);

    this.buildMarkers(opts.markers);

    this.minimapCtx = opts.minimap.getContext('2d');
    this.minimapBase = this.renderMinimapBase(opts.vector);

    this.attachEvents();
    this.resize();
    (window as Window & { __SANFORGE_SCENE?: SanAndreasScene }).__SANFORGE_SCENE = this;
  }

  private buildSkyAndLights(): void {
    const skyGeo = new THREE.SphereGeometry(10500, 24, 14);
    const skyMat = new THREE.ShaderMaterial({
      side: THREE.BackSide,
      depthWrite: false,
      uniforms: {
        topColor: { value: new THREE.Color('#050d18') },
        horizonColor: { value: new THREE.Color('#1c384e') },
        glowColor: { value: new THREE.Color('#4b5a62') },
      },
      vertexShader: `
        varying vec3 vPos;
        void main() {
          vPos = normalize(position);
          gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
        }
      `,
      fragmentShader: `
        uniform vec3 topColor;
        uniform vec3 horizonColor;
        uniform vec3 glowColor;
        varying vec3 vPos;
        void main() {
          float h = clamp(vPos.y * 0.5 + 0.5, 0.0, 1.0);
          vec3 col = mix(horizonColor, topColor, pow(h, 0.65));
          float glow = pow(max(0.0, dot(normalize(vPos), normalize(vec3(-0.55, 0.12, -0.45)))), 8.0);
          col += glowColor * glow * 0.35;
          gl_FragColor = vec4(col, 1.0);
        }
      `,
    });
    const sky = new THREE.Mesh(skyGeo, skyMat);
    sky.frustumCulled = false;
    this.scene.add(sky);

    const hemi = new THREE.HemisphereLight('#bcd7ff', '#453f31', 1.5);
    this.scene.add(hemi);
    const sun = new THREE.DirectionalLight('#fff1d6', 2.35);
    sun.position.set(-2400, 3200, 1700);
    this.scene.add(sun);
    const fill = new THREE.DirectionalLight('#6fa8dc', 0.35);
    fill.position.set(2200, 800, -2600);
    this.scene.add(fill);
  }

  private buildTerrain(): THREE.LOD {
    const qcfg = QUALITY_CONFIGS[this.quality];
    const lowRes = qcfg.terrainLowRes;
    const lod = new THREE.LOD();
    const terrainMat = new THREE.MeshLambertMaterial({ vertexColors: true });
    for (const [res, distance] of [
      [qcfg.terrainHighRes, 0],
      [lowRes, qcfg.terrainLodDistance],
    ] as const) {
      const group = new THREE.Group();
      const terrainMesh = new THREE.Mesh(buildTerrainGeometry(this.opts.field, res), terrainMat);
      const roadMesh = new THREE.Mesh(buildRoadOverlayGeometry(this.opts.field, res), this.roadMaterial);
      roadMesh.renderOrder = 2;
      roadMesh.frustumCulled = false;
      group.add(terrainMesh);
      group.add(roadMesh);
      group.frustumCulled = false;
      lod.addLevel(group, distance);
    }
    lod.frustumCulled = false;
    return lod;
  }

  private buildNature(): void {
    const qcfg = QUALITY_CONFIGS[this.quality];
    const city = buildCity(this.opts.field, this.opts.vector, qcfg.buildings);
    this.scene.add(city.mesh);
    const trees = buildTrees(this.opts.field, this.opts.vector, qcfg.trees);
    this.scene.add(trees.trunks);
    this.scene.add(trees.crowns);
    this.buildingCount = city.count;
    this.treeCount = trees.count;
  }

  private buildingCount = 0;
  private treeCount = 0;

  private buildMarkers(places: Place[]): void {
    for (const place of places) {
      const ground = this.opts.field.groundAt(place.x, place.y);
      const y = place.category === 'landmark' ? Math.max(ground, place.z) : ground;
      const color = place.category === 'landmark' ? '#ffd166' : '#5ce6da';
      const marker = createMarker(color);
      marker.group.position.set(place.x, y + 1, -place.y);
      const scale = place.category === 'landmark' ? 0.9 : 1;
      marker.group.scale.setScalar(scale);
      this.scene.add(marker.group);
      this.markers.push({ marker, place });

      const el = document.createElement('div');
      el.className = 'map-label';
      el.dataset.place = place.id;
      el.innerHTML = `<span class="map-label-dot"></span><span class="map-label-text">${faPlaceName(place.name)}</span>`;
      this.opts.labelLayer.appendChild(el);
      this.labels.push({
        el,
        pos: new THREE.Vector3(place.x, y + 105, -place.y),
        place,
      });
    }
  }

  private renderMinimapBase(vector: VectorData): HTMLCanvasElement {
    const size = 384;
    const canvas = document.createElement('canvas');
    canvas.width = size;
    canvas.height = size;
    const ctx = canvas.getContext('2d');
    if (!ctx) return canvas;
    ctx.fillStyle = '#0a1e32';
    ctx.fillRect(0, 0, size, size);
    fillCompoundShapes(ctx, vector.layers.offroad ?? [], size, '#5f6849');
    fillCompoundShapes(ctx, vector.layers.land ?? [], size, '#2f5947');
    fillCompoundShapes(ctx, vector.layers.road_casing ?? [], size, '#486075');
    fillCompoundShapes(ctx, vector.layers.road_core ?? [], size, '#9eb3c5');
    fillCompoundShapes(ctx, vector.layers.road_detail ?? [], size, '#c3ced8');
    ctx.strokeStyle = 'rgba(160, 210, 235, 0.25)';
    ctx.lineWidth = 1.5;
    ctx.strokeRect(1, 1, size - 2, size - 2);
    return canvas;
  }

  private attachEvents(): void {
    const canvas = this.opts.canvas;
    this.onPointerDown = () => {
      this.flight = null;
    };
    canvas.addEventListener('pointerdown', this.onPointerDown);
    this.onDoubleClick = (ev: MouseEvent) => this.handleDoubleClick(ev);
    canvas.addEventListener('dblclick', this.onDoubleClick);
    this.onKeyDown = (ev: KeyboardEvent) => {
      if (this.isTyping(ev.target)) return;
      const k = ev.key.toLowerCase();
      if (['w', 'a', 's', 'd', 'q', 'e', 'shift'].includes(k)) {
        if (k !== 'shift') this.keys.add(k);
        else this.keys.add('shift');
      }
    };
    this.onKeyUp = (ev: KeyboardEvent) => {
      const k = ev.key.toLowerCase();
      this.keys.delete(k === 'shift' ? 'shift' : k);
    };
    window.addEventListener('keydown', this.onKeyDown);
    window.addEventListener('keyup', this.onKeyUp);
    this.onMinimapClick = (ev: MouseEvent) => this.handleMinimapClick(ev);
    this.opts.minimap.addEventListener('click', this.onMinimapClick);
    this.onResize = () => this.resize();
    window.addEventListener('resize', this.onResize);
    if (typeof ResizeObserver !== 'undefined') {
      this.resizeObserver = new ResizeObserver(() => this.resize());
      this.resizeObserver.observe(canvas);
    }
  }

  private onPointerDown: () => void = () => {};
  private onDoubleClick: (ev: MouseEvent) => void = () => {};
  private onKeyDown: (ev: KeyboardEvent) => void = () => {};
  private onKeyUp: (ev: KeyboardEvent) => void = () => {};
  private onMinimapClick: (ev: MouseEvent) => void = () => {};
  private onResize: () => void = () => {};

  private isTyping(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) return false;
    const tag = target.tagName;
    return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable;
  }

  private resize(): void {
    const canvas = this.opts.canvas;
    const width = canvas.clientWidth || window.innerWidth;
    const height = canvas.clientHeight || window.innerHeight;
    if (width < 2 || height < 2) return;
    this.camera.aspect = width / height;
    this.camera.updateProjectionMatrix();
    this.renderer.setSize(width, height, false);
  }

  private handleDoubleClick(ev: MouseEvent): void {
    const canvas = this.opts.canvas;
    const rect = canvas.getBoundingClientRect();
    const ndc = new THREE.Vector2(
      ((ev.clientX - rect.left) / rect.width) * 2 - 1,
      -((ev.clientY - rect.top) / rect.height) * 2 + 1,
    );
    const raycaster = new THREE.Raycaster();
    raycaster.setFromCamera(ndc, this.camera);
    const meshes: THREE.Object3D[] = [];
    this.terrainLod.children.forEach((child) => {
      if (child.visible) meshes.push(child);
    });
    const hits = raycaster.intersectObjects(meshes, false);
    if (hits.length > 0) {
      const p = hits[0].point;
      const wx = p.x;
      const wy = -p.z;
      const ground = this.opts.field.groundAt(wx, wy);
      const offset = this.camera.position.clone().sub(this.controls.target);
      if (offset.length() < 260) offset.setLength(520);
      if (offset.length() > 2600) offset.setLength(1600);
      const target = new THREE.Vector3(wx, ground + 20, p.z);
      this.startFlight(target.clone().add(offset), target, 750);
    }
  }

  private handleMinimapClick(ev: MouseEvent): void {
    const canvas = this.opts.minimap;
    const rect = canvas.getBoundingClientRect();
    const u = (ev.clientX - rect.left) / rect.width;
    const v = (ev.clientY - rect.top) / rect.height;
    const wx = u * 6000 - 3000;
    const wy = 3000 - v * 6000;
    if (!Number.isFinite(wx) || !Number.isFinite(wy)) return;
    this.flyToGround(wx, wy);
  }

  private startFlight(toPos: THREE.Vector3, toTarget: THREE.Vector3, duration = 1150): void {
    this.flight = {
      startTime: performance.now(),
      duration,
      fromPos: this.camera.position.clone(),
      toPos,
      fromTarget: this.controls.target.clone(),
      toTarget,
    };
  }

  private placeView(place: Place): { pos: THREE.Vector3; target: THREE.Vector3 } {
    const ground =
      place.category === 'landmark' ? Math.max(place.z, this.opts.field.heightAt(place.x, place.y)) : this.opts.field.groundAt(place.x, place.y);
    const target = new THREE.Vector3(place.x, ground + (place.category === 'landmark' ? 40 : 24), -place.y);
    if (place.category === 'landmark') {
      return {
        target,
        pos: target.clone().add(new THREE.Vector3(780, 500, 880)),
      };
    }
    return {
      target,
      pos: target.clone().add(new THREE.Vector3(430, 390, 560)),
    };
  }

  flyToOverview(duration = 1150): void {
    this.startFlight(new THREE.Vector3(100, 3550, 4200), new THREE.Vector3(0, 60, 0), duration);
  }

  flyToPlace(place: Place, duration = 1150): void {
    const view = this.placeView(place);
    this.startFlight(view.pos, view.target, duration);
  }

  flyToGround(wx: number, wy: number, duration = 700): void {
    const ground = this.opts.field.groundAt(wx, wy);
    const offset = this.camera.position.clone().sub(this.controls.target);
    if (offset.length() < 260) offset.setLength(520);
    if (offset.length() > 2800) offset.setLength(1900);
    const target = new THREE.Vector3(wx, ground + 20, -wy);
    this.startFlight(target.clone().add(offset), target, duration);
  }

  setAutoRotate(enabled: boolean): void {
    this.controls.autoRotate = enabled;
    this.controls.autoRotateSpeed = 0.55;
  }

  private updateFlight(now: number): void {
    if (!this.flight) return;
    const f = this.flight;
    const t = Math.min(1, (now - f.startTime) / f.duration);
    const e = easeInOutCubic(t);
    this.camera.position.lerpVectors(f.fromPos, f.toPos, e);
    this.controls.target.lerpVectors(f.fromTarget, f.toTarget, e);
    if (t >= 1) this.flight = null;
  }

  private updateFlyKeys(dt: number): void {
    if (this.flight || this.keys.size === 0) return;
    const speed = (this.keys.has('shift') ? 1400 : 650) * dt;
    const forward = new THREE.Vector3();
    this.camera.getWorldDirection(forward);
    forward.y = 0;
    if (forward.lengthSq() < 1e-6) forward.set(0, 0, -1);
    forward.normalize();
    const right = new THREE.Vector3().crossVectors(forward, new THREE.Vector3(0, 1, 0)).normalize();
    const move = new THREE.Vector3();
    if (this.keys.has('w')) move.add(forward);
    if (this.keys.has('s')) move.sub(forward);
    if (this.keys.has('d')) move.add(right);
    if (this.keys.has('a')) move.sub(right);
    if (this.keys.has('e')) move.y += 1;
    if (this.keys.has('q')) move.y -= 1;
    if (move.lengthSq() === 0) return;
    move.normalize().multiplyScalar(speed);
    this.camera.position.add(move);
    this.controls.target.add(move);
    if (this.camera.position.y < 12) this.camera.position.y = 12;
    if (this.controls.target.y < 0) this.controls.target.y = 0;
    const lim = 4200;
    const cx = THREE.MathUtils.clamp(this.camera.position.x, -lim, lim);
    const cz = THREE.MathUtils.clamp(this.camera.position.z, -lim, lim);
    const dx = cx - this.camera.position.x;
    const dz = cz - this.camera.position.z;
    this.camera.position.x = cx;
    this.camera.position.z = cz;
    this.controls.target.x += dx;
    this.controls.target.z += dz;
  }

  private updateLabels(): void {
    const canvas = this.opts.canvas;
    const width = canvas.clientWidth || window.innerWidth;
    const height = canvas.clientHeight || window.innerHeight;
    const overview = this.camera.position.y > 1400;
    const v = new THREE.Vector3();
    for (const item of this.labels) {
      if (!overview) {
        const nearTarget = item.pos.distanceTo(this.controls.target) < 1900;
        const nearCamera = item.pos.distanceTo(this.camera.position) < 1200;
        if (!nearTarget && !nearCamera) {
          item.el.style.opacity = '0';
          item.el.style.pointerEvents = 'none';
          continue;
        }
      }
      v.copy(item.pos).project(this.camera);
      const visible = v.z > -1 && v.z < 1 && Math.abs(v.x) < 1.03 && Math.abs(v.y) < 1.03;
      if (!visible) {
        item.el.style.opacity = '0';
        item.el.style.pointerEvents = 'none';
        continue;
      }
      const x = (v.x * 0.5 + 0.5) * width;
      const y = (-v.y * 0.5 + 0.5) * height;
      const dist = this.camera.position.distanceTo(item.pos);
      const opacity = dist > 6000 ? 0.55 : 1;
      item.el.style.transform = `translate3d(${x.toFixed(1)}px, ${y.toFixed(1)}px, 0) translate(-50%, -100%)`;
      item.el.style.opacity = String(opacity);
    }
  }

  private drawMinimap(): void {
    const ctx = this.minimapCtx;
    if (!ctx) return;
    const canvas = this.opts.minimap;
    const size = canvas.width;
    ctx.clearRect(0, 0, size, size);
    ctx.drawImage(this.minimapBase, 0, 0, size, size);
    const toPx = (wx: number, wy: number): [number, number] => [
      ((wx + 3000) / 6000) * size,
      ((3000 - wy) / 6000) * size,
    ];
    const tx = this.controls.target.x;
    const ty = -this.controls.target.z;
    const cx = this.camera.position.x;
    const cy = -this.camera.position.z;
    this.miniView = { targetX: tx, targetY: ty, camX: cx, camZ: cy };
    const [tpx, tpy] = toPx(tx, ty);
    const [cpx, cpy] = toPx(cx, cy);
    ctx.strokeStyle = 'rgba(255, 220, 130, 0.75)';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(cpx, cpy);
    ctx.lineTo(tpx, tpy);
    ctx.stroke();
    ctx.fillStyle = '#ffd66e';
    ctx.beginPath();
    ctx.arc(tpx, tpy, 4.5, 0, Math.PI * 2);
    ctx.fill();
    ctx.strokeStyle = 'rgba(255,255,255,0.85)';
    ctx.lineWidth = 1.5;
    ctx.stroke();
  }

  start(): void {
    this.clock.start();
    this.startedAt = performance.now();
    const loop = () => {
      if (this.disposed) return;
      this.raf = requestAnimationFrame(loop);
      const dt = Math.min(0.05, this.clock.getDelta());
      const now = performance.now();
      this.elapsed += dt;
      this.updateFlight(now);
      this.controls.update();
      this.updateFlyKeys(dt);
      this.water.uniforms.uTime.value = this.elapsed;
      for (const item of this.clouds.sprites) {
        item.sprite.position.x += item.speed * dt;
        if (item.sprite.position.x > 3900) item.sprite.position.x = -3900;
      }
      for (const m of this.markers) markerPulse(m.marker, this.elapsed);
      this.updateLabels();
      this.renderer.render(this.scene, this.camera);
      this.drawMinimap();
      this.trackPerf(dt, now);
      if (!window.__SANFORGE_READY) {
        window.__SANFORGE_READY = true;
      }
    };
    this.updateLabels();
    this.raf = requestAnimationFrame(loop);
  }

  private trackPerf(dt: number, now: number): void {
    const ms = dt * 1000;
    this.frameTimes.push(ms);
    if (this.frameTimes.length > 90) this.frameTimes.shift();
    this.statsAccum += dt;
    if (now - this.lastStatsAt > 500) {
      this.lastStatsAt = now;
      const sorted = [...this.frameTimes].sort((a, b) => a - b);
      this.p95 = sorted[Math.floor(sorted.length * 0.95)] ?? 0;
      const avg = sorted.reduce((a, b) => a + b, 0) / Math.max(1, sorted.length);
      this.fps = avg > 0 ? 1000 / avg : 0;
      const info = this.renderer.info.render;
      if (this.adaptiveAllowed && !this.lowered && this.quality !== 'low' && this.fps > 0 && this.fps < 22 && now - this.startedAt > 6000) {
        this.lowered = true;
        this.renderer.setPixelRatio(1);
        this.clouds.group.visible = false;
        this.quality = 'low';
        window.__SANFORGE_QUALITY = 'low';
        this.resize();
      }
      const snapshot: PerfSnapshot = {
        ready: true,
        fps: Number(this.fps.toFixed(1)),
        p95Ms: Number(this.p95.toFixed(2)),
        quality: this.quality,
        drawCalls: info.calls,
        triangles: info.triangles,
        buildings: this.buildingCount,
        trees: this.treeCount,
      };
      window.__SANFORGE_PERF = snapshot;
      this.opts.onStats?.({
        fps: snapshot.fps,
        p95Ms: snapshot.p95Ms,
        quality: snapshot.quality,
        drawCalls: snapshot.drawCalls,
      });
    }
  }

  getQuality(): QualityTier {
    return this.quality;
  }

  debugState(): { camera: number[]; target: number[]; flying: boolean } {
    return {
      camera: this.camera.position.toArray(),
      target: this.controls.target.toArray(),
      flying: Boolean(this.flight),
    };
  }

  dispose(): void {
    this.disposed = true;
    cancelAnimationFrame(this.raf);
    const canvas = this.opts.canvas;
    canvas.removeEventListener('pointerdown', this.onPointerDown);
    canvas.removeEventListener('dblclick', this.onDoubleClick);
    window.removeEventListener('keydown', this.onKeyDown);
    window.removeEventListener('keyup', this.onKeyUp);
    window.removeEventListener('resize', this.onResize);
    this.opts.minimap.removeEventListener('click', this.onMinimapClick);
    this.resizeObserver?.disconnect();
    for (const l of this.labels) l.el.remove();
    this.controls.dispose();
    this.scene.traverse((obj) => {
      const mesh = obj as THREE.Mesh;
      if (mesh.geometry) mesh.geometry.dispose();
      const mat = mesh.material as THREE.Material | THREE.Material[] | undefined;
      if (Array.isArray(mat)) mat.forEach((m) => m.dispose());
      else if (mat) mat.dispose();
    });
    this.renderer.dispose();
  }
}
