// Three.js scene for the stylized San Andreas map: camera controls, landmarks,
// fly-to bookmarks, minimap and adaptive weak-PC quality.

import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { fetchGtaTexture, type GtaTexture, type Place, type RealGtaMap, type VectorData } from '../api';
import { TerrainField } from './elevation';
import {
  buildPlacedBuildings,
  buildPlacedTrees,
  buildRoadOverlayGeometry,
  buildRoadTexture,
  buildTerrainGeometry,
  createClouds,
  createMarker,
  createWater,
  fillCompoundShapes,
  markerPulse,
  type CloudField,
  type LanduseMask,
  type MapPlacements,
  type MarkerObject,
  type WaterMesh,
} from './geometry';
import { faPlaceName } from '../places';
import { buildNodeObject, type SceneNode } from './placements';
import { detectQualityTier, pixelRatioFor, QUALITY_CONFIGS, type QualityTier } from './quality';

export type { QualityTier, SceneNode };

export interface SceneOptions {
  canvas: HTMLCanvasElement;
  labelLayer: HTMLElement;
  minimap: HTMLCanvasElement;
  field: TerrainField;
  vector: VectorData;
  placements: MapPlacements;
  landmaskBytes: Uint8Array;
  /** Stage 67: 256x256 landuse tint grid rasterized in the Rust core. */
  landuseMaskBytes: Uint8Array;
  markers: Place[];
  quality?: QualityTier;
  onStats?: (stats: { fps: number; p95Ms: number; quality: QualityTier; drawCalls: number }) => void;
  onSelect?: (id: string | null) => void;
  onPlaceAt?: (x: number, y: number) => void;
  onMoveCommit?: (id: string, pos: { x: number; y: number; z: number }) => void;
}

interface DragState {
  kind: 'ground' | 'axis';
  axis?: 'x' | 'y' | 'z';
  id: string;
  startPos: { x: number; y: number; z: number };
  pending: { x: number; y: number; z: number };
  startClientX: number;
  startClientY: number;
  moved: boolean;
}

export interface RealMapStats {
  models: number;
  instances: number;
  triangles: number;
  texturedModels: number;
  pendingTextures: number;
  missingTextures: number;
  textureCacheSize: number;
  textureCacheLimit: number;
  /** Stage 63 streaming: chunked instancing + distance culling. */
  chunks: number;
  visibleChunks: number;
  visibleInstances: number;
  visibleTriangles: number;
  streamDistance: number;
  drawCalls: number;
  /** Stage 64 fidelity: multi-material + alpha + prelit + COL preview + night. */
  materials: number;
  texturedMaterials: number;
  cutoutMaterials: number;
  blendMaterials: number;
  vertexColoredModels: number;
  maxMipLevels: number;
  colPreviewBoxes: number;
  nightLighting: boolean;
}

interface RealMapChunk {
  mesh: THREE.InstancedMesh;
  center: THREE.Vector3;
  radius: number;
  instances: number;
  triangles: number;
  model: string;
}

interface TextureCacheEntry {
  texture: THREE.Texture;
  users: Set<THREE.MeshLambertMaterial>;
  alphaMode: GtaTexture['alphaMode'];
}

interface TextureJob {
  key: string;
  path: string;
  txd: string;
  texture: string;
  material: THREE.MeshLambertMaterial;
  token: number;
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
  private placementGroup = new THREE.Group();
  private realMapGroup = new THREE.Group();
  private realMapInstances = 0;
  private realMapModels = 0;
  private realMapTriangles = 0;
  private realMapPath = '';
  private realMapToken = 0;
  private realMapPendingTextures = 0;
  private realMapMissingTextures = 0;
  private realMapModelMaterials = new Set<THREE.MeshLambertMaterial>();
  private realMapChunks: RealMapChunk[] = [];
  private realMapVisible = { chunks: 0, instances: 0, triangles: 0 };
  private lastStreamAt = 0;
  private lastVisibleChunks = -1;
  private realMapInstancesByModel = new Map<string, RealGtaMap['instances']>();
  private realMapBasis = new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(1, 0, 0), -Math.PI / 2);
  private realMapColGroup = new THREE.Group();
  private measureGroup = new THREE.Group();
  private realMapColBoxes = 0;
  private realMapVertexColoredModels = 0;
  private realMapMaxMipLevels = 1;
  private realMapNight = false;
  private textureCache = new Map<string, TextureCacheEntry>();
  private textureQueue: TextureJob[] = [];
  private textureActive = 0;
  onRealMapStats: ((stats: RealMapStats) => void) | null = null;
  private nodeGroups = new Map<string, THREE.Group>();
  private nodeData = new Map<string, SceneNode>();
  private selectedId: string | null = null;
  private placingMode = false;
  private snapEnabled = true;
  private gizmo = new THREE.Group();
  private aiCursor = new THREE.Group();
  private dragState: DragState | null = null;
  private downInfo: { x: number; y: number; moved: boolean } | null = null;
  private raycaster = new THREE.Raycaster();
  private landuseMask: LanduseMask;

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
    this.landuseMask = { size: 256, cells: opts.landuseMaskBytes };
    this.terrainLod = this.buildTerrain();
    this.scene.add(this.terrainLod);

    this.water = createWater(opts.landmaskBytes);
    this.scene.add(this.water.mesh);

    this.buildNature();

    this.clouds = createClouds(qcfg.clouds);
    this.clouds.group.visible = this.quality !== 'low';
    this.scene.add(this.clouds.group);

    this.buildMarkers(opts.markers);
    this.scene.add(this.placementGroup);
    this.scene.add(this.realMapGroup);
    this.realMapColGroup.visible = false;
    this.scene.add(this.realMapColGroup);
    this.scene.add(this.measureGroup);
    this.createGizmo();
    this.scene.add(this.gizmo);
    {
      const ringMat = new THREE.MeshBasicMaterial({ color: 0xf6c453, transparent: true, opacity: 0.9, depthTest: false });
      const ring = new THREE.Mesh(new THREE.TorusGeometry(2.1, 0.22, 8, 32), ringMat);
      ring.rotation.x = Math.PI / 2;
      ring.renderOrder = 40;
      const dot = new THREE.Mesh(
        new THREE.SphereGeometry(0.55, 12, 10),
        new THREE.MeshBasicMaterial({ color: 0xfff3c4, depthTest: false }),
      );
      dot.position.y = 0.8;
      dot.renderOrder = 41;
      const beam = new THREE.Mesh(
        new THREE.CylinderGeometry(0.08, 0.08, 12, 6, 1, true),
        new THREE.MeshBasicMaterial({ color: 0xf6c453, transparent: true, opacity: 0.5, depthTest: false }),
      );
      beam.position.y = 6;
      beam.renderOrder = 39;
      this.aiCursor.add(ring, dot, beam);
      this.aiCursor.visible = false;
      this.scene.add(this.aiCursor);
    }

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
      const terrainMesh = new THREE.Mesh(
        buildTerrainGeometry(this.opts.field, res, this.landuseMask),
        terrainMat,
      );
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
    const buildings = buildPlacedBuildings(this.opts.field, this.opts.placements, qcfg.buildings);
    if (buildings.mesh) this.scene.add(buildings.mesh);
    const trees = buildPlacedTrees(this.opts.field, this.opts.placements, qcfg.trees);
    this.scene.add(trees.trunks);
    this.scene.add(trees.crowns);
    this.buildingCount = buildings.count;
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

  private createGizmo(): void {
    const axisColors: Record<'x' | 'y' | 'z', number> = { x: 0xff5b5b, y: 0x5fe07a, z: 0x5aa8ff };
    const axes: ('x' | 'y' | 'z')[] = ['x', 'y', 'z'];
    for (const axis of axes) {
      const mat = new THREE.MeshBasicMaterial({
        color: axisColors[axis],
        depthTest: false,
        transparent: true,
        opacity: 0.95,
      });
      const shaft = new THREE.Mesh(new THREE.CylinderGeometry(0.34, 0.34, 9, 8), mat);
      const tip = new THREE.Mesh(new THREE.ConeGeometry(1.0, 2.6, 10), mat);
      if (axis === 'x') {
        shaft.rotation.z = -Math.PI / 2;
        shaft.position.set(4.5, 0, 0);
        tip.rotation.z = -Math.PI / 2;
        tip.position.set(10.3, 0, 0);
      } else if (axis === 'z') {
        shaft.rotation.x = Math.PI / 2;
        shaft.position.set(0, 0, 4.5);
        tip.rotation.x = Math.PI / 2;
        tip.position.set(0, 0, 10.3);
      } else {
        shaft.position.set(0, 4.5, 0);
        tip.position.set(0, 10.3, 0);
      }
      shaft.userData.axis = axis;
      tip.userData.axis = axis;
      shaft.renderOrder = 30;
      tip.renderOrder = 30;
      this.gizmo.add(shaft, tip);
    }
    const center = new THREE.Mesh(
      new THREE.SphereGeometry(1.1, 10, 8),
      new THREE.MeshBasicMaterial({ color: 0xffffff, depthTest: false, transparent: true, opacity: 0.9 }),
    );
    center.userData.axis = 'y';
    center.renderOrder = 30;
    this.gizmo.add(center);
    this.gizmo.visible = false;
  }

  private updateGizmoTransform(): void {
    if (!this.selectedId) {
      this.gizmo.visible = false;
      return;
    }
    const group = this.nodeGroups.get(this.selectedId);
    if (!group) {
      this.gizmo.visible = false;
      return;
    }
    this.gizmo.visible = true;
    this.gizmo.position.copy(group.position);
    const dist = this.camera.position.distanceTo(group.position);
    const s = THREE.MathUtils.clamp(dist / 680, 0.6, 3.2);
    this.gizmo.scale.setScalar(s);
  }

  private clearPlacementGroup(): void {
    for (const child of [...this.placementGroup.children]) {
      child.traverse((obj) => {
        const mesh = obj as THREE.Mesh;
        if (mesh.geometry) mesh.geometry.dispose();
        const mat = mesh.material as THREE.Material | THREE.Material[] | undefined;
        if (Array.isArray(mat)) mat.forEach((m) => m.dispose());
        else if (mat) mat.dispose();
      });
      this.placementGroup.remove(child);
    }
    this.nodeGroups.clear();
    this.nodeData.clear();
  }

  /** Rebuilds placed nodes from IR state (called after commands/undo/redo). */
  setNodes(nodes: SceneNode[], selectedId: string | null): void {
    this.clearPlacementGroup();
    for (const node of nodes) {
      const group = buildNodeObject(node);
      this.placementGroup.add(group);
      this.nodeGroups.set(node.id, group);
      this.nodeData.set(node.id, { ...node, pos: { ...node.pos }, rot: { ...node.rot } });
    }
    this.selectedId = selectedId && this.nodeGroups.has(selectedId) ? selectedId : null;
    this.updateGizmoTransform();
  }

  setSelected(id: string | null): void {
    this.selectedId = id && this.nodeGroups.has(id) ? id : null;
    this.updateGizmoTransform();
  }

  setPlacingMode(enabled: boolean): void {
    this.placingMode = enabled;
    this.opts.canvas.style.cursor = enabled ? 'crosshair' : '';
  }

  setSnap(enabled: boolean): void {
    this.snapEnabled = enabled;
  }

  /** Replaces the real-map overlay with geometry extracted read-only from the
   * user's own GTA folder (DFF meshes + IPL placements + TXD textures).
   * Pass null to clear. Textures stream in asynchronously; missing textures
   * fall back to the DFF material colour. */
  setRealMap(map: RealGtaMap | null): void {
    this.realMapToken += 1;
    this.clearRealMapTextureCache();
    this.realMapModelMaterials.clear();
    this.realMapInstancesByModel.clear();
    this.realMapVertexColoredModels = 0;
    this.realMapMaxMipLevels = 1;
    const geometries = new Set<THREE.BufferGeometry>();
    const materials = new Set<THREE.Material>();
    for (const child of [...this.realMapGroup.children]) {
      child.traverse((obj) => {
        const mesh = obj as THREE.Mesh;
        if (mesh.geometry) geometries.add(mesh.geometry);
        const mat = mesh.material as THREE.Material | THREE.Material[] | undefined;
        if (Array.isArray(mat)) mat.forEach((m) => materials.add(m));
        else if (mat) materials.add(mat);
      });
      this.realMapGroup.remove(child);
    }
    geometries.forEach((g) => g.dispose());
    materials.forEach((m) => m.dispose());
    this.clearRealMapColPreview();
    this.realMapChunks = [];
    this.realMapVisible = { chunks: 0, instances: 0, triangles: 0 };
    this.lastVisibleChunks = -1;
    this.realMapInstances = 0;
    this.realMapModels = 0;
    this.realMapTriangles = 0;
    this.realMapPath = map?.root ?? '';
    if (!map) {
      this.emitRealMapStats();
      return;
    }
    const qcfg = QUALITY_CONFIGS[this.quality];
    const cellSize = qcfg.realMapCellSize;
    const mapBasis = this.realMapBasis;
    const invBasis = mapBasis.clone().invert();
    const byModel = new Map<string, RealGtaMap['instances']>();
    for (const inst of map.instances) {
      const list = byModel.get(inst.model) ?? [];
      list.push(inst);
      byModel.set(inst.model, list);
    }
    for (const [modelName, instances] of byModel) {
      this.realMapInstancesByModel.set(modelName, instances);
    }
    const pos = new THREE.Vector3();
    const quat = new THREE.Quaternion();
    const matrix = new THREE.Matrix4();
    const one = new THREE.Vector3(1, 1, 1);

    for (const model of map.models) {
      const instances = byModel.get(model.name);
      if (!instances?.length || model.vertices.length === 0 || model.triangles.length === 0) continue;
      const positions = new Float32Array(model.vertices.length * 3);
      model.vertices.forEach((v, i) => {
        positions[i * 3] = v[0];
        positions[i * 3 + 1] = v[2];
        positions[i * 3 + 2] = -v[1];
      });
      const posAttr = new THREE.BufferAttribute(positions, 3);
      let normAttr: THREE.BufferAttribute | null = null;
      if (model.normals.length === model.vertices.length) {
        const normals = new Float32Array(model.normals.length * 3);
        model.normals.forEach((n, i) => {
          normals[i * 3] = n[0];
          normals[i * 3 + 1] = n[2];
          normals[i * 3 + 2] = -n[1];
        });
        normAttr = new THREE.BufferAttribute(normals, 3);
      }
      let uvAttr: THREE.BufferAttribute | null = null;
      if (model.uvs.length === model.vertices.length) {
        const uvs = new Float32Array(model.uvs.length * 2);
        model.uvs.forEach((uv, i) => {
          uvs[i * 2] = uv[0];
          uvs[i * 2 + 1] = uv[1];
        });
        uvAttr = new THREE.BufferAttribute(uvs, 2);
      }
      let colorAttr: THREE.BufferAttribute | null = null;
      if (model.vertex_colors && model.vertex_colors.length === model.vertices.length) {
        const colors = new Float32Array(model.vertices.length * 3);
        model.vertex_colors.forEach((c, i) => {
          // RenderWare prelit colors are BGRA8; Three.js expects linear RGB.
          colors[i * 3] = Math.pow(c[2] / 255, 2.2);
          colors[i * 3 + 1] = Math.pow(c[1] / 255, 2.2);
          colors[i * 3 + 2] = Math.pow(c[0] / 255, 2.2);
        });
        colorAttr = new THREE.BufferAttribute(colors, 3);
        this.realMapVertexColoredModels += 1;
      }
      const groups: { color: [number, number, number, number]; texture_name: string | null; triangles: [number, number, number][] }[] =
        model.materials && model.materials.length > 0
          ? model.materials.filter((m) => m.triangles.length > 0)
          : [{ color: model.color, texture_name: model.texture_name, triangles: model.triangles }];
      if (groups.length === 0) continue;
      // Chunk instances per spatial cell + model so frustum culling and
      // distance streaming work per cell instead of one giant mesh.
      const cells = new Map<string, RealGtaMap['instances']>();
      for (const inst of instances) {
        const key = `${Math.floor(inst.pos[0] / cellSize)}:${Math.floor(inst.pos[1] / cellSize)}`;
        const list = cells.get(key) ?? [];
        list.push(inst);
        cells.set(key, list);
      }
      for (const group of groups) {
        const geometry = new THREE.BufferGeometry();
        geometry.setAttribute('position', posAttr);
        if (normAttr) geometry.setAttribute('normal', normAttr);
        else geometry.computeVertexNormals();
        if (uvAttr) geometry.setAttribute('uv', uvAttr);
        if (colorAttr) geometry.setAttribute('color', colorAttr);
        const indices = new Uint32Array(group.triangles.length * 3);
        group.triangles.forEach((tri: [number, number, number], i: number) => {
          indices[i * 3] = tri[0];
          indices[i * 3 + 1] = tri[1];
          indices[i * 3 + 2] = tri[2];
        });
        geometry.setIndex(new THREE.BufferAttribute(indices, 1));
        geometry.computeBoundingSphere();
        const material = new THREE.MeshLambertMaterial({
          color: new THREE.Color(group.color[0] / 255, group.color[1] / 255, group.color[2] / 255),
          side: THREE.DoubleSide,
          vertexColors: Boolean(colorAttr),
        });
        material.userData.model = model.name;
        material.userData.baseColor = material.color.clone();
        if (group.color[3] < 255) {
          material.transparent = true;
          material.opacity = group.color[3] / 255;
        }
        this.realMapModelMaterials.add(material);
        for (const [key, subset] of cells) {
          const mesh = new THREE.InstancedMesh(geometry, material, subset.length);
          mesh.name = `${model.name}@${key}@${group.texture_name ?? 'mat'}`;
          let sx = 0;
          let sy = 0;
          let sz = 0;
          subset.forEach((inst, i) => {
            pos.set(inst.pos[0], inst.pos[2], -inst.pos[1]);
            sx += pos.x;
            sy += pos.y;
            sz += pos.z;
            quat.set(inst.quat[0], inst.quat[1], inst.quat[2], inst.quat[3]).normalize();
            quat.premultiply(mapBasis).multiply(invBasis);
            matrix.compose(pos, quat, one);
            mesh.setMatrixAt(i, matrix);
          });
          mesh.instanceMatrix.needsUpdate = true;
          mesh.frustumCulled = true;
          mesh.computeBoundingSphere();
          mesh.visible = false;
          this.realMapGroup.add(mesh);
          this.realMapChunks.push({
            mesh,
            center: new THREE.Vector3(sx / subset.length, sy / subset.length, sz / subset.length),
            radius: cellSize * 0.75,
            instances: subset.length,
            triangles: group.triangles.length * subset.length,
            model: model.name,
          });
        }
        this.realMapTriangles += group.triangles.length * instances.length;
        if (group.texture_name && model.txd_name) {
          this.requestRealMapTexture(material, model.txd_name, group.texture_name);
        }
      }
      this.realMapInstances += instances.length;
      this.realMapModels += 1;
    }
    if (this.realMapNight) this.applyRealMapNight();
    this.pumpTextureQueue();
    this.updateRealMapStreaming(performance.now(), true);
    this.emitRealMapStats();
  }

  private clearRealMapColPreview(): void {
    const geos = new Set<THREE.BufferGeometry>();
    const mats = new Set<THREE.Material>();
    for (const child of [...this.realMapColGroup.children]) {
      child.traverse((obj) => {
        const line = obj as THREE.LineSegments;
        if (line.geometry) geos.add(line.geometry);
        if (line.material) mats.add(line.material as THREE.Material);
      });
      this.realMapColGroup.remove(child);
    }
    geos.forEach((g) => g.dispose());
    mats.forEach((m) => m.dispose());
    this.realMapColBoxes = 0;
  }

  /** Stage 64: draws wireframe COL bounding boxes for the given model bounds
   * at every loaded instance (bounded to 240 boxes). */
  setRealMapColBounds(
    items: { model: string; min: [number, number, number]; max: [number, number, number] }[],
  ): void {
    this.clearRealMapColPreview();
    if (items.length === 0) {
      this.emitRealMapStats();
      return;
    }
    const mapBasis = this.realMapBasis;
    const invBasis = mapBasis.clone().invert();
    const material = new THREE.LineBasicMaterial({ color: 0xffd166, transparent: true, opacity: 0.95 });
    const maxBoxes = 240;
    for (const item of items) {
      const instances = this.realMapInstancesByModel.get(item.model.toLowerCase()) ??
        this.realMapInstancesByModel.get(item.model) ?? [];
      if (instances.length === 0) continue;
      const w = Math.max(0.1, item.max[0] - item.min[0]);
      const h = Math.max(0.1, item.max[2] - item.min[2]);
      const d = Math.max(0.1, item.max[1] - item.min[1]);
      const geo = new THREE.EdgesGeometry(new THREE.BoxGeometry(w, h, d));
      const localCenter = new THREE.Vector3(
        (item.min[0] + item.max[0]) / 2,
        (item.min[2] + item.max[2]) / 2,
        -(item.min[1] + item.max[1]) / 2,
      );
      for (const inst of instances) {
        if (this.realMapColBoxes >= maxBoxes) break;
        const lines = new THREE.LineSegments(geo, material);
        const p = new THREE.Vector3(inst.pos[0], inst.pos[2], -inst.pos[1]);
        const q = new THREE.Quaternion(inst.quat[0], inst.quat[1], inst.quat[2], inst.quat[3])
          .normalize()
          .premultiply(mapBasis)
          .multiply(invBasis);
        const off = localCenter.clone().applyQuaternion(q);
        lines.position.copy(p).add(off);
        lines.quaternion.copy(q);
        lines.renderOrder = 25;
        this.realMapColGroup.add(lines);
        this.realMapColBoxes += 1;
      }
    }
    this.realMapColGroup.visible = this.realMapColBoxes > 0;
    this.emitRealMapStats();
  }

  setRealMapColVisible(visible: boolean): void {
    this.realMapColGroup.visible = visible && this.realMapColBoxes > 0;
  }

  private applyRealMapNight(): void {
    for (const mat of this.realMapModelMaterials) {
      const base = mat.userData.baseColor as THREE.Color | undefined;
      if (base) {
        mat.color.copy(base);
        if (this.realMapNight) mat.color.multiplyScalar(0.62);
      }
      mat.emissive.set(this.realMapNight ? 0x0e1c2e : 0x000000);
      mat.needsUpdate = true;
    }
  }

  /** Stage 64: approximation of night lighting on real-map materials. */
  setRealMapNightLighting(enabled: boolean): void {
    this.realMapNight = enabled;
    this.applyRealMapNight();
    this.emitRealMapStats();
  }

  /** Shows only chunks within the quality tier's stream distance and lets
   * Three.js frustum-cull each visible cell (stage 63). */
  private updateRealMapStreaming(now: number, force = false): void {
    if (this.realMapChunks.length === 0) return;
    if (!force && now - this.lastStreamAt < 120) return;
    this.lastStreamAt = now;
    const cfg = QUALITY_CONFIGS[this.quality];
    const limit = cfg.realMapStreamDistance;
    const cam = this.camera.position;
    let chunks = 0;
    let instances = 0;
    let triangles = 0;
    for (const chunk of this.realMapChunks) {
      const distance = Math.hypot(cam.x - chunk.center.x, cam.z - chunk.center.z);
      const visible = distance - chunk.radius <= limit;
      if (chunk.mesh.visible !== visible) chunk.mesh.visible = visible;
      if (visible) {
        chunks += 1;
        instances += chunk.instances;
        triangles += chunk.triangles;
      }
    }
    this.realMapVisible = { chunks, instances, triangles };
    if (chunks !== this.lastVisibleChunks || force) {
      this.lastVisibleChunks = chunks;
      this.emitRealMapStats();
    }
  }

  /** Streaming/extraction budget for the current quality tier (used by UI
   * before requesting a real map from the Rust reader). */
  realMapBudget(): { cellSize: number; streamDistance: number; maxInstances: number; maxModels: number } {
    const cfg = QUALITY_CONFIGS[this.quality];
    return {
      cellSize: cfg.realMapCellSize,
      streamDistance: cfg.realMapStreamDistance,
      maxInstances: cfg.realMapMaxInstances,
      maxModels: cfg.realMapMaxModels,
    };
  }

  private textureCacheLimit(): number {
    if (this.quality === 'high') return 48;
    if (this.quality === 'medium') return 32;
    return 16;
  }

  private realMapAnisotropy(): number {
    const max = this.renderer.capabilities.getMaxAnisotropy();
    const wanted = this.quality === 'high' ? 4 : this.quality === 'medium' ? 2 : 1;
    return Math.min(wanted, max);
  }

  private clearRealMapTextureCache(): void {
    for (const entry of this.textureCache.values()) {
      entry.users.clear();
      entry.texture.dispose();
    }
    this.textureCache.clear();
    this.textureQueue = [];
    this.realMapPendingTextures = 0;
    this.realMapMissingTextures = 0;
  }

  private requestRealMapTexture(
    material: THREE.MeshLambertMaterial,
    txd: string,
    textureName: string,
  ): void {
    const key = `${txd.toLowerCase()}/${textureName.toLowerCase()}`;
    const existing = this.textureCache.get(key);
    if (existing) {
      this.textureCache.delete(key);
      this.textureCache.set(key, existing);
      this.applyRealMapTexture(material, existing);
      return;
    }
    this.realMapPendingTextures += 1;
    this.textureQueue.push({
      key,
      path: this.realMapPath,
      txd,
      texture: textureName,
      material,
      token: this.realMapToken,
    });
  }

  private applyRealMapTexture(material: THREE.MeshLambertMaterial, entry: TextureCacheEntry): void {
    material.map = entry.texture;
    material.userData.alphaMode = entry.alphaMode;
    if (entry.alphaMode === 'cutout') {
      material.alphaTest = 0.5;
      material.transparent = false;
      material.depthWrite = true;
    } else if (entry.alphaMode === 'blend') {
      material.alphaTest = 0.02;
      material.transparent = true;
      material.depthWrite = false;
    } else {
      material.alphaTest = 0;
      material.transparent = false;
      material.depthWrite = true;
    }
    entry.users.add(material);
    material.needsUpdate = true;
  }

  private storeRealMapTexture(key: string, entry: TextureCacheEntry): TextureCacheEntry {
    const existing = this.textureCache.get(key);
    if (existing) {
      entry.texture.dispose();
      this.textureCache.delete(key);
      this.textureCache.set(key, existing);
      return existing;
    }
    this.textureCache.set(key, entry);
    const limit = this.textureCacheLimit();
    while (this.textureCache.size > limit) {
      const oldestKey = this.textureCache.keys().next().value;
      if (oldestKey === undefined) break;
      const old = this.textureCache.get(oldestKey);
      this.textureCache.delete(oldestKey);
      if (!old) continue;
      for (const mat of old.users) {
        if (mat.map === old.texture) {
          mat.map = null;
          mat.alphaTest = 0;
          mat.transparent = false;
          mat.depthWrite = true;
          mat.needsUpdate = true;
        }
      }
      old.users.clear();
      old.texture.dispose();
    }
    return entry;
  }

  private pumpTextureQueue(): void {
    const maxConcurrent = this.quality === 'low' ? 2 : 4;
    while (this.textureActive < maxConcurrent && this.textureQueue.length > 0) {
      const job = this.textureQueue.shift();
      if (!job) break;
      if (job.token !== this.realMapToken) continue;
      const cached = this.textureCache.get(job.key);
      if (cached) {
        this.realMapPendingTextures = Math.max(0, this.realMapPendingTextures - 1);
        this.textureCache.delete(job.key);
        this.textureCache.set(job.key, cached);
        this.applyRealMapTexture(job.material, cached);
        continue;
      }
      this.textureActive += 1;
      void this.loadRealMapTexture(job);
    }
  }

  private async loadRealMapTexture(job: TextureJob): Promise<void> {
    let result: GtaTexture | null = null;
    try {
      result = await fetchGtaTexture(job.path, job.txd, job.texture);
    } catch {
      result = null;
    }
    this.textureActive = Math.max(0, this.textureActive - 1);
    if (job.token !== this.realMapToken) {
      this.pumpTextureQueue();
      return;
    }
    this.realMapPendingTextures = Math.max(0, this.realMapPendingTextures - 1);
    if (!result) {
      this.realMapMissingTextures += 1;
      this.pumpTextureQueue();
      this.emitRealMapStats();
      return;
    }
    this.realMapMaxMipLevels = Math.max(this.realMapMaxMipLevels, result.levels);
    const texture = new THREE.DataTexture(
      result.rgba,
      result.width,
      result.height,
      THREE.RGBAFormat,
      THREE.UnsignedByteType,
    );
    texture.colorSpace = THREE.SRGBColorSpace;
    texture.flipY = false;
    texture.wrapS = THREE.RepeatWrapping;
    texture.wrapT = THREE.RepeatWrapping;
    texture.magFilter = THREE.LinearFilter;
    texture.minFilter = THREE.LinearMipmapLinearFilter;
    texture.generateMipmaps = true;
    texture.anisotropy = this.realMapAnisotropy();
    texture.needsUpdate = true;
    const entry = this.storeRealMapTexture(job.key, {
      texture,
      users: new Set(),
      alphaMode: result.alphaMode,
    });
    this.applyRealMapTexture(job.material, entry);
    this.pumpTextureQueue();
    this.emitRealMapStats();
  }

  private emitRealMapStats(): void {
    this.onRealMapStats?.(this.realMapStats());
  }

  realMapStats(): RealMapStats {
    let texturedMaterials = 0;
    let cutoutMaterials = 0;
    let blendMaterials = 0;
    const texturedModelNames = new Set<string>();
    for (const mat of this.realMapModelMaterials) {
      if (mat.map) {
        texturedMaterials += 1;
        const name = mat.userData.model as string | undefined;
        if (name) texturedModelNames.add(name);
      }
      if (mat.userData.alphaMode === 'cutout') cutoutMaterials += 1;
      if (mat.userData.alphaMode === 'blend') blendMaterials += 1;
    }
    return {
      models: this.realMapModels,
      instances: this.realMapInstances,
      triangles: this.realMapTriangles,
      texturedModels: texturedModelNames.size,
      pendingTextures: this.realMapPendingTextures,
      missingTextures: this.realMapMissingTextures,
      textureCacheSize: this.textureCache.size,
      textureCacheLimit: this.textureCacheLimit(),
      chunks: this.realMapChunks.length,
      visibleChunks: this.realMapVisible.chunks,
      visibleInstances: this.realMapVisible.instances,
      visibleTriangles: this.realMapVisible.triangles,
      streamDistance: QUALITY_CONFIGS[this.quality].realMapStreamDistance,
      drawCalls: this.renderer.info.render.calls,
      materials: this.realMapModelMaterials.size,
      texturedMaterials,
      cutoutMaterials,
      blendMaterials,
      vertexColoredModels: this.realMapVertexColoredModels,
      maxMipLevels: this.realMapMaxMipLevels,
      colPreviewBoxes: this.realMapColBoxes,
      nightLighting: this.realMapNight,
    };
  }

  /** Ground point under the current camera target (for quick placement). */
  getFocusGroundPoint(): { x: number; y: number; z: number } {
    const x = THREE.MathUtils.clamp(this.controls.target.x, -2990, 2990);
    const y = THREE.MathUtils.clamp(-this.controls.target.z, -2990, 2990);
    return { x, y, z: this.opts.field.groundAt(x, y) };
  }

  groundAt(x: number, y: number): number {
    return this.opts.field.groundAt(x, y);
  }

  private activeTerrainMeshes(): THREE.Object3D[] {
    const level = this.terrainLod.children.find((c) => c.visible) ?? this.terrainLod.children[0];
    return level ? [level] : [];
  }

  private pointerNdc(ev: PointerEvent | MouseEvent): THREE.Vector2 {
    const rect = this.opts.canvas.getBoundingClientRect();
    return new THREE.Vector2(
      ((ev.clientX - rect.left) / rect.width) * 2 - 1,
      -((ev.clientY - rect.top) / rect.height) * 2 + 1,
    );
  }

  private raycastTerrain(ev: PointerEvent | MouseEvent): THREE.Vector3 | null {
    this.raycaster.setFromCamera(this.pointerNdc(ev), this.camera);
    const hits = this.raycaster.intersectObjects(this.activeTerrainMeshes(), true);
    return hits.length > 0 ? hits[0].point : null;
  }

  private findNodeId(obj: THREE.Object3D | null): string | null {
    let cur: THREE.Object3D | null = obj;
    while (cur) {
      if (typeof cur.userData.nodeId === 'string') return cur.userData.nodeId;
      cur = cur.parent;
    }
    return null;
  }

  private findAxis(obj: THREE.Object3D | null): 'x' | 'y' | 'z' | null {
    let cur: THREE.Object3D | null = obj;
    while (cur) {
      if (cur.userData.axis === 'x' || cur.userData.axis === 'y' || cur.userData.axis === 'z') {
        return cur.userData.axis;
      }
      cur = cur.parent;
    }
    return null;
  }

  private consume(ev: PointerEvent): void {
    ev.stopImmediatePropagation();
    ev.preventDefault();
    this.controls.enabled = false;
  }

  private handlePlacementPointerDown(ev: PointerEvent): void {
    if (ev.button !== 0) return;
    if (this.placingMode) {
      const hit = this.raycastTerrain(ev);
      if (hit) {
        this.consume(ev);
        this.opts.onPlaceAt?.(hit.x, -hit.z);
      }
      return;
    }
    this.raycaster.setFromCamera(this.pointerNdc(ev), this.camera);
    if (this.selectedId && this.gizmo.visible) {
      const gizmoHits = this.raycaster.intersectObjects(this.gizmo.children, true);
      if (gizmoHits.length > 0) {
        const axis = this.findAxis(gizmoHits[0].object);
        const data = this.nodeData.get(this.selectedId);
        if (axis && data) {
          this.consume(ev);
          this.dragState = {
            kind: 'axis',
            axis,
            id: this.selectedId,
            startPos: { ...data.pos },
            pending: { ...data.pos },
            startClientX: ev.clientX,
            startClientY: ev.clientY,
            moved: false,
          };
          return;
        }
      }
    }
    const nodeHits = this.raycaster.intersectObjects(this.placementGroup.children, true);
    if (nodeHits.length > 0) {
      const id = this.findNodeId(nodeHits[0].object);
      const data = id ? this.nodeData.get(id) : null;
      if (id && data) {
        this.consume(ev);
        this.selectedId = id;
        this.updateGizmoTransform();
      if (this.aiCursor.visible) {
        const s = 1 + Math.sin(this.elapsed * 4) * 0.12;
        this.aiCursor.scale.setScalar(s);
        this.aiCursor.rotation.y = this.elapsed * 1.6;
      }
        this.opts.onSelect?.(id);
        this.dragState = {
          kind: 'ground',
          id,
          startPos: { ...data.pos },
          pending: { ...data.pos },
          startClientX: ev.clientX,
          startClientY: ev.clientY,
          moved: false,
        };
        return;
      }
    }
    this.downInfo = { x: ev.clientX, y: ev.clientY, moved: false };
  }

  private snapVal(v: number, grid = 1): number {
    if (!this.snapEnabled) return v;
    return Math.round(v / grid) * grid;
  }

  private handlePlacementPointerMove(ev: PointerEvent): void {
    if (this.downInfo && Math.hypot(ev.clientX - this.downInfo.x, ev.clientY - this.downInfo.y) > 4) {
      this.downInfo.moved = true;
    }
    const drag = this.dragState;
    if (!drag) return;
    const data = this.nodeData.get(drag.id);
    if (!data) return;
    if (Math.hypot(ev.clientX - drag.startClientX, ev.clientY - drag.startClientY) > 2) drag.moved = true;
    this.raycaster.setFromCamera(this.pointerNdc(ev), this.camera);
    const next = { ...drag.pending };
    const start = drag.startPos;

    if (drag.kind === 'axis' && drag.axis === 'x') {
      const plane = new THREE.Plane().setFromNormalAndCoplanarPoint(
        new THREE.Vector3(1, 0, 0),
        new THREE.Vector3(start.x, start.z, -start.y),
      );
      const hit = new THREE.Vector3();
      if (this.raycaster.ray.intersectPlane(plane, hit)) {
        next.x = this.snapVal(THREE.MathUtils.clamp(hit.x, -2990, 2990));
        if (this.snapEnabled) next.z = this.opts.field.groundAt(next.x, next.y);
        else next.z = start.z;
      }
    } else if (drag.kind === 'axis' && drag.axis === 'z') {
      const plane = new THREE.Plane().setFromNormalAndCoplanarPoint(
        new THREE.Vector3(0, 0, 1),
        new THREE.Vector3(start.x, start.z, -start.y),
      );
      const hit = new THREE.Vector3();
      if (this.raycaster.ray.intersectPlane(plane, hit)) {
        next.y = this.snapVal(THREE.MathUtils.clamp(-hit.z, -2990, 2990));
        if (this.snapEnabled) next.z = this.opts.field.groundAt(next.x, next.y);
        else next.z = start.z;
      }
    } else if (drag.kind === 'axis' && drag.axis === 'y') {
      const dist = this.camera.position.distanceTo(new THREE.Vector3(start.x, start.z, -start.y));
      const scale = Math.max(0.02, dist * 0.0014);
      const dz = (drag.startClientY - ev.clientY) * scale;
      next.z = THREE.MathUtils.clamp(this.snapEnabled ? Math.round((start.z + dz) * 2) / 2 : start.z + dz, -50, 900);
    } else {
      const plane = new THREE.Plane().setFromNormalAndCoplanarPoint(
        new THREE.Vector3(0, 1, 0),
        new THREE.Vector3(start.x, start.z, -start.y),
      );
      const hit = new THREE.Vector3();
      if (this.raycaster.ray.intersectPlane(plane, hit)) {
        next.x = this.snapVal(THREE.MathUtils.clamp(hit.x, -2990, 2990));
        next.y = this.snapVal(THREE.MathUtils.clamp(-hit.z, -2990, 2990));
        next.z = this.snapEnabled ? this.opts.field.groundAt(next.x, next.y) : start.z;
      }
    }
    drag.pending = next;
    const group = this.nodeGroups.get(drag.id);
    if (group) {
      group.position.set(next.x, next.z, -next.y);
      data.pos = next;
      if (this.selectedId === drag.id) this.updateGizmoTransform();
    }
  }

  private finishDrag(ev: PointerEvent): void {
    if (this.dragState) {
      const drag = this.dragState;
      this.dragState = null;
      this.controls.enabled = true;
      if (drag.moved) {
        const data = this.nodeData.get(drag.id);
        if (data) {
          const pos = { ...data.pos };
          if (this.opts.onMoveCommit) this.opts.onMoveCommit(drag.id, pos);
          else this.syncNodeMesh(drag.id, pos);
        }
      } else {
        const data = this.nodeData.get(drag.id);
        if (data) this.syncNodeMesh(drag.id, drag.startPos);
      }
      return;
    }
    const down = this.downInfo;
    this.downInfo = null;
    if (down && !down.moved && ev.button === 0 && !this.placingMode) {
      this.opts.onSelect?.(null);
    }
  }

  private syncNodeMesh(id: string, pos: { x: number; y: number; z: number }): void {
    const data = this.nodeData.get(id);
    const group = this.nodeGroups.get(id);
    if (!data || !group) return;
    data.pos = { ...pos };
    group.position.set(pos.x, pos.z, -pos.y);
    if (this.selectedId === id) this.updateGizmoTransform();
  }

  private attachEvents(): void {
    const canvas = this.opts.canvas;
    this.onPointerDown = (ev: PointerEvent) => {
      this.flight = null;
      this.handlePlacementPointerDown(ev);
    };
    canvas.addEventListener('pointerdown', this.onPointerDown, true);
    this.onPointerMove = (ev: PointerEvent) => this.handlePlacementPointerMove(ev);
    canvas.addEventListener('pointermove', this.onPointerMove);
    this.onPointerUp = (ev: PointerEvent) => this.finishDrag(ev);
    canvas.addEventListener('pointerup', this.onPointerUp);
    canvas.addEventListener('pointercancel', this.onPointerUp);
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

  private onPointerDown: (ev: PointerEvent) => void = () => {};
  private onPointerMove: (ev: PointerEvent) => void = () => {};
  private onPointerUp: (ev: PointerEvent) => void = () => {};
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

  /** Places the camera at an exact pose (used by fixture QA / guided views). */
  setCameraPose(pos: [number, number, number], target: [number, number, number]): void {
    this.flight = null;
    this.camera.position.set(pos[0], pos[1], pos[2]);
    this.controls.target.set(target[0], target[1], target[2]);
    this.controls.update();
  }

  /** Current camera pose for user camera bookmarks (stage 65). */
  getCameraPose(): { pos: [number, number, number]; target: [number, number, number] } {
    return {
      pos: [this.camera.position.x, this.camera.position.y, this.camera.position.z],
      target: [this.controls.target.x, this.controls.target.y, this.controls.target.z],
    };
  }

  /** Converts a screen click to a world ground point (read-only navigation/measure). */
  screenToGround(clientX: number, clientY: number): { x: number; y: number; z: number } | null {
    const rect = this.opts.canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return null;
    const ndc = new THREE.Vector2(
      ((clientX - rect.left) / rect.width) * 2 - 1,
      -((clientY - rect.top) / rect.height) * 2 + 1,
    );
    this.raycaster.setFromCamera(ndc, this.camera);
    const hits = this.raycaster.intersectObjects(this.activeTerrainMeshes(), true);
    if (hits.length === 0) return null;
    const hit = hits[0].point;
    return { x: hit.x, y: -hit.z, z: hit.y };
  }

  /** Flies to an IR node by id (teleport-to-node). */
  flyToNode(id: string): boolean {
    const group = this.nodeGroups.get(id);
    if (!group) return false;
    this.flyToGround(group.position.x, -group.position.z, 800);
    return true;
  }

  /** Draws up to two measure points and the line between them (world coords). */
  setMeasurePoints(points: { x: number; y: number; z: number }[]): void {
    for (const child of [...this.measureGroup.children]) {
      const mesh = child as THREE.Mesh;
      if (mesh.geometry) mesh.geometry.dispose();
      const mat = mesh.material as THREE.Material | THREE.Material[] | undefined;
      if (Array.isArray(mat)) mat.forEach((m) => m.dispose());
      else if (mat) mat.dispose();
      this.measureGroup.remove(child);
    }
    if (points.length === 0) return;
    const toVec = (p: { x: number; y: number; z: number }) => new THREE.Vector3(p.x, p.z + 1.5, -p.y);
    const dotMat = new THREE.MeshBasicMaterial({ color: 0xffd166, depthTest: false });
    for (const p of points) {
      const dot = new THREE.Mesh(new THREE.SphereGeometry(3.2, 12, 10), dotMat);
      dot.position.copy(toVec(p));
      dot.renderOrder = 45;
      this.measureGroup.add(dot);
    }
    if (points.length >= 2) {
      const lineMat = new THREE.LineBasicMaterial({ color: 0xffd166, transparent: true, opacity: 0.95 });
      const geo = new THREE.BufferGeometry().setFromPoints(points.slice(0, 2).map(toVec));
      const line = new THREE.Line(geo, lineMat);
      line.renderOrder = 45;
      this.measureGroup.add(line);
    }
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
      this.updateGizmoTransform();
      if (this.aiCursor.visible) {
        const s = 1 + Math.sin(this.elapsed * 4) * 0.12;
        this.aiCursor.scale.setScalar(s);
        this.aiCursor.rotation.y = this.elapsed * 1.6;
      }
      this.updateRealMapStreaming(now);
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
      if (this.realMapChunks.length > 0) this.emitRealMapStats();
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

  /** Moves the visible AI cursor to a world position (stage 29). */
  aiPointAt(wx: number, wy: number, wz?: number | null, fly = true): void {
    const y = wz ?? this.opts.field.groundAt(wx, wy);
    this.aiCursor.position.set(wx, y + 0.3, -wy);
    this.aiCursor.visible = true;
    if (fly) this.flyToGround(wx, wy, 800);
  }

  aiCursorHide(): void {
    this.aiCursor.visible = false;
  }

  debugState(): { camera: number[]; target: number[]; flying: boolean; selected: string | null; placing: boolean; aiCursor: number[] | null } {
    return {
      camera: this.camera.position.toArray(),
      target: this.controls.target.toArray(),
      flying: Boolean(this.flight),
      selected: this.selectedId,
      placing: this.placingMode,
      aiCursor: this.aiCursor.visible ? this.aiCursor.position.toArray() : null,
    };
  }

  dispose(): void {
    this.disposed = true;
    this.realMapToken += 1;
    this.clearRealMapTextureCache();
    cancelAnimationFrame(this.raf);
    const canvas = this.opts.canvas;
    canvas.removeEventListener('pointerdown', this.onPointerDown, true);
    canvas.removeEventListener('pointermove', this.onPointerMove);
    canvas.removeEventListener('pointerup', this.onPointerUp);
    canvas.removeEventListener('pointercancel', this.onPointerUp);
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
