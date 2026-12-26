// Stylized 3D stand-ins for IR placement nodes (objects, vehicles, spawns).
// These are original low-poly shapes; no Rockstar models or textures are used.

import * as THREE from 'three';

export type SceneNodeType =
  | 'object'
  | 'vehicle'
  | 'spawn'
  | 'pickup'
  | 'checkpoint'
  | 'race_checkpoint'
  | 'map_icon'
  | 'text_label_3d'
  | 'enter_exit'
  | 'teleport'
  | 'zone'
  | 'interior'
  | 'point_of_interest'
  | 'actor';

export interface SceneNode {
  id: string;
  name: string;
  type: SceneNodeType;
  model?: number;
  skin?: number;
  pos: { x: number; y: number; z: number };
  rot: { x: number; y: number; z: number };
  color1?: number;
  color2?: number;
  // World-depth extras (stage 10+)
  radius?: number;
  kind?: string;
  label?: string;
  icon?: number;
  color?: number;
  zoneKind?: string;
  minX?: number;
  minY?: number;
  maxX?: number;
  maxY?: number;
  width?: number;
  depth?: number;
  height?: number;
  exit?: { x: number; y: number; z: number };
}

const OBJECT_PALETTE = ['#8b6f4e', '#6d7c88', '#7c5f52', '#5d7a62', '#8a7f6a', '#69758f'];

function setNodeData(group: THREE.Group, id: string): void {
  group.userData.nodeId = id;
  group.traverse((child) => {
    child.userData.nodeId = id;
  });
}

function makeTree(): THREE.Group {
  const g = new THREE.Group();
  const trunk = new THREE.Mesh(
    new THREE.CylinderGeometry(0.35, 0.5, 2.6, 7),
    new THREE.MeshLambertMaterial({ color: 0x5c4632 }),
  );
  trunk.position.y = 1.3;
  g.add(trunk);
  const crownMat = new THREE.MeshLambertMaterial({ color: 0x2f7a44 });
  const c1 = new THREE.Mesh(new THREE.ConeGeometry(2.4, 4.4, 8), crownMat);
  c1.position.y = 4.4;
  const c2 = new THREE.Mesh(new THREE.ConeGeometry(1.8, 3.4, 8), crownMat);
  c2.position.y = 6.6;
  g.add(c1, c2);
  return g;
}

function makeLamp(): THREE.Group {
  const g = new THREE.Group();
  const pole = new THREE.Mesh(
    new THREE.CylinderGeometry(0.16, 0.22, 7.2, 7),
    new THREE.MeshLambertMaterial({ color: 0x3a4450 }),
  );
  pole.position.y = 3.6;
  const arm = new THREE.Mesh(
    new THREE.BoxGeometry(1.6, 0.18, 0.18),
    new THREE.MeshLambertMaterial({ color: 0x3a4450 }),
  );
  arm.position.set(0.6, 7.1, 0);
  const lamp = new THREE.Mesh(
    new THREE.SphereGeometry(0.42, 10, 8),
    new THREE.MeshBasicMaterial({ color: 0xffdf9e }),
  );
  lamp.position.set(1.2, 6.9, 0);
  g.add(pole, arm, lamp);
  return g;
}

function makeWall(): THREE.Group {
  const g = new THREE.Group();
  const wall = new THREE.Mesh(
    new THREE.BoxGeometry(8.5, 3.2, 0.8),
    new THREE.MeshLambertMaterial({ color: 0xa6a39b }),
  );
  wall.position.y = 1.6;
  g.add(wall);
  for (const x of [-3.8, 0, 3.8]) {
    const post = new THREE.Mesh(
      new THREE.BoxGeometry(0.6, 3.8, 1.0),
      new THREE.MeshLambertMaterial({ color: 0x8d8a82 }),
    );
    post.position.set(x, 1.9, 0);
    g.add(post);
  }
  return g;
}

function makeBench(): THREE.Group {
  const g = new THREE.Group();
  const mat = new THREE.MeshLambertMaterial({ color: 0x6f5438 });
  const seat = new THREE.Mesh(new THREE.BoxGeometry(3.2, 0.25, 1.2), mat);
  seat.position.y = 0.9;
  const back = new THREE.Mesh(new THREE.BoxGeometry(3.2, 1.0, 0.22), mat);
  back.position.set(0, 1.55, -0.48);
  g.add(seat, back);
  const legMat = new THREE.MeshLambertMaterial({ color: 0x3b3f45 });
  for (const x of [-1.3, 1.3]) {
    const leg = new THREE.Mesh(new THREE.BoxGeometry(0.25, 0.9, 1.0), legMat);
    leg.position.set(x, 0.45, 0);
    g.add(leg);
  }
  return g;
}

function makeObject(name: string, model: number): THREE.Group {
  const lower = name.toLowerCase();
  if (/tree|plant|palm|bush|grass|tree/.test(lower)) return makeTree();
  if (/lamp|light|streetlight|pole/.test(lower)) return makeLamp();
  if (/wall|fence|barrier|gate/.test(lower)) return makeWall();
  if (/bench|chair|table|seat/.test(lower)) return makeBench();
  const g = new THREE.Group();
  const size = lower.includes('house') || lower.includes('building') || lower.includes('tower') ? 6.5 : 3.6;
  const height = size * (0.9 + ((model % 7) / 10));
  const color = OBJECT_PALETTE[model % OBJECT_PALETTE.length];
  const box = new THREE.Mesh(
    new THREE.BoxGeometry(size, height, size),
    new THREE.MeshLambertMaterial({ color }),
  );
  box.position.y = height / 2;
  g.add(box);
  if (height > 4.5) {
    const cap = new THREE.Mesh(
      new THREE.BoxGeometry(size * 0.7, 0.5, size * 0.7),
      new THREE.MeshLambertMaterial({ color: 0xd7d3c8 }),
    );
    cap.position.y = height + 0.25;
    g.add(cap);
  }
  return g;
}

function vehicleColor(model: number, color1?: number): string {
  if (model === 596) return '#2c4f8f';
  if (model === 416) return '#e9ecef';
  if (model === 420) return '#f2c230';
  if (model === 411 || model === 415) return '#c0392b';
  if (color1 !== undefined && color1 > 0) return `hsl(${(color1 * 47) % 360} 55% 48%)`;
  const palette = ['#b23a48', '#2e6fb7', '#d8dde3', '#3e8e5a', '#c98a2b', '#5b4b8a'];
  return palette[model % palette.length];
}

function makeVehicle(model: number, color1?: number): THREE.Group {
  const g = new THREE.Group();
  const color = vehicleColor(model, color1);
  const bodyMat = new THREE.MeshLambertMaterial({ color });
  const glassMat = new THREE.MeshLambertMaterial({ color: 0x1c2b3a });
  const body = new THREE.Mesh(new THREE.BoxGeometry(4.4, 0.95, 2.0), bodyMat);
  body.position.y = 0.95;
  const cabin = new THREE.Mesh(new THREE.BoxGeometry(2.25, 0.8, 1.75), glassMat);
  cabin.position.set(-0.15, 1.75, 0);
  g.add(body, cabin);
  const roof = new THREE.Mesh(new THREE.BoxGeometry(1.9, 0.16, 1.7), bodyMat);
  roof.position.set(-0.15, 2.2, 0);
  g.add(roof);
  const wheelGeo = new THREE.CylinderGeometry(0.48, 0.48, 0.34, 10);
  wheelGeo.rotateX(Math.PI / 2);
  const wheelMat = new THREE.MeshLambertMaterial({ color: 0x15181d });
  for (const x of [-1.4, 1.4]) {
    for (const z of [-1.0, 1.0]) {
      const wheel = new THREE.Mesh(wheelGeo, wheelMat);
      wheel.position.set(x, 0.48, z);
      g.add(wheel);
    }
  }
  const lightMat = new THREE.MeshBasicMaterial({ color: 0xffe9a8 });
  for (const z of [-0.6, 0.6]) {
    const light = new THREE.Mesh(new THREE.BoxGeometry(0.12, 0.22, 0.42), lightMat);
    light.position.set(2.2, 0.95, z);
    g.add(light);
  }
  return g;
}

function makeSpawn(skin: number): THREE.Group {
  const g = new THREE.Group();
  const ring = new THREE.Mesh(
    new THREE.TorusGeometry(1.9, 0.22, 8, 30),
    new THREE.MeshBasicMaterial({ color: 0x62e6dc, transparent: true, opacity: 0.85 }),
  );
  ring.rotation.x = Math.PI / 2;
  ring.position.y = 0.15;
  const body = new THREE.Mesh(
    new THREE.CapsuleGeometry(0.55, 1.4, 4, 10),
    new THREE.MeshLambertMaterial({ color: skin % 2 === 0 ? 0x4f8bd8 : 0xd57a6c }),
  );
  body.position.y = 1.4;
  g.add(ring, body);
  return g;
}

function makeRing(radius: number, color: number, tube = 0.25): THREE.Group {
  const g = new THREE.Group();
  const ring = new THREE.Mesh(
    new THREE.TorusGeometry(radius, tube, 8, 36),
    new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.85 }),
  );
  ring.rotation.x = Math.PI / 2;
  ring.position.y = 0.25;
  g.add(ring);
  return g;
}

function makeBeacon(color: number, height = 9): THREE.Group {
  const g = new THREE.Group();
  const beam = new THREE.Mesh(
    new THREE.CylinderGeometry(0.22, 0.55, height, 8, 1, true),
    new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.42, side: THREE.DoubleSide }),
  );
  beam.position.y = height / 2;
  const base = new THREE.Mesh(
    new THREE.SphereGeometry(0.55, 12, 10),
    new THREE.MeshBasicMaterial({ color }),
  );
  base.position.y = 0.5;
  g.add(beam, base);
  return g;
}

function makePickup(kind: string | undefined): THREE.Group {
  const color = kind === 'enter_exit' ? 0x4fd1c5 : kind === 'teleport' ? 0xb48cff : 0xf6c453;
  const g = new THREE.Group();
  const body = new THREE.Mesh(
    new THREE.OctahedronGeometry(0.85, 0),
    new THREE.MeshLambertMaterial({ color, emissive: color, emissiveIntensity: 0.35 }),
  );
  body.position.y = 1.2;
  body.rotation.y = Math.PI / 4;
  g.add(body, makeRing(1.5, color, 0.14));
  return g;
}

function makeZone(node: SceneNode): THREE.Group {
  const g = new THREE.Group();
  const w = Math.max(2, Math.abs((node.maxX ?? 0) - (node.minX ?? 0)));
  const d = Math.max(2, Math.abs((node.maxY ?? 0) - (node.minY ?? 0)));
  const colors: Record<string, number> = {
    gang: 0x66cc66,
    safe: 0x4fd1c5,
    nodrive: 0xffb454,
    streaming: 0x3c8ce7,
  };
  const color = colors[node.zoneKind ?? 'gang'] ?? 0x66cc66;
  const plane = new THREE.Mesh(
    new THREE.PlaneGeometry(w, d),
    new THREE.MeshBasicMaterial({
      color,
      transparent: true,
      opacity: 0.22,
      side: THREE.DoubleSide,
      depthWrite: false,
    }),
  );
  plane.rotation.x = -Math.PI / 2;
  plane.position.y = 3;
  const edge = new THREE.LineSegments(
    new THREE.EdgesGeometry(new THREE.PlaneGeometry(w, d)),
    new THREE.LineBasicMaterial({ color, transparent: true, opacity: 0.85 }),
  );
  edge.rotation.x = -Math.PI / 2;
  edge.position.y = 3.2;
  g.add(plane, edge);
  return g;
}

function makeInterior(node: SceneNode): THREE.Group {
  const g = new THREE.Group();
  const w = node.width ?? 12;
  const d = node.depth ?? 12;
  const h = Math.max(2.5, (node.height ?? 4) * 0.25);
  const shell = new THREE.Mesh(
    new THREE.BoxGeometry(w, h, d),
    new THREE.MeshLambertMaterial({ color: 0x8e7b66, transparent: true, opacity: 0.42 }),
  );
  shell.position.y = h / 2;
  const edges = new THREE.LineSegments(
    new THREE.EdgesGeometry(new THREE.BoxGeometry(w, h, d)),
    new THREE.LineBasicMaterial({ color: 0xffe08a }),
  );
  edges.position.y = h / 2;
  g.add(shell, edges);
  return g;
}

function makeActor(skin: number): THREE.Group {
  const g = new THREE.Group();
  const body = new THREE.Mesh(
    new THREE.CapsuleGeometry(0.5, 1.35, 4, 10),
    new THREE.MeshLambertMaterial({ color: skin % 3 === 0 ? 0x5d7fcf : skin % 3 === 1 ? 0xc9715f : 0x69a67c }),
  );
  body.position.y = 1.35;
  g.add(body, makeRing(1.4, 0xffe08a, 0.12));
  return g;
}

function makeMarkerPin(color: number): THREE.Group {
  const g = new THREE.Group();
  const pin = new THREE.Mesh(
    new THREE.ConeGeometry(0.75, 2.4, 8),
    new THREE.MeshLambertMaterial({ color }),
  );
  pin.rotation.x = Math.PI;
  pin.position.y = 4.2;
  const stem = new THREE.Mesh(
    new THREE.CylinderGeometry(0.12, 0.12, 3.2, 6),
    new THREE.MeshLambertMaterial({ color: 0xe8eef8 }),
  );
  stem.position.y = 1.6;
  g.add(pin, stem);
  return g;
}

export function buildNodeObject(node: SceneNode): THREE.Group {
  let inner: THREE.Group;
  if (node.type === 'vehicle') inner = makeVehicle(node.model ?? 400, node.color1);
  else if (node.type === 'spawn') inner = makeSpawn(node.skin ?? 0);
  else if (node.type === 'zone') inner = makeZone(node);
  else if (node.type === 'pickup' || node.type === 'enter_exit' || node.type === 'teleport') {
    inner = makePickup(node.type === 'pickup' ? 'pickup' : node.type);
  } else if (node.type === 'checkpoint') {
    inner = makeRing(node.radius ?? 4, 0xff5c5c);
  } else if (node.type === 'race_checkpoint') {
    inner = makeRing(node.radius ?? 4, 0xffa63d);
  } else if (node.type === 'map_icon' || node.type === 'text_label_3d' || node.type === 'point_of_interest') {
    inner = makeMarkerPin(node.type === 'map_icon' ? 0x62e6dc : 0xf6c453);
  } else if (node.type === 'interior') {
    inner = makeInterior(node);
  } else if (node.type === 'actor') {
    inner = makeActor(node.skin ?? 0);
  } else inner = makeObject(node.name, node.model ?? 0);
  const wrapper = new THREE.Group();
  wrapper.add(inner);
  wrapper.position.set(node.pos.x, node.pos.z, -node.pos.y);
  wrapper.rotation.y = (node.rot.z * Math.PI) / 180;
  setNodeData(wrapper, node.id);
  return wrapper;
}
