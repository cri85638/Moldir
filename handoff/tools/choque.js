import * as THREE from 'three'; import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js'; import { VRMLoaderPlugin } from '@pixiv/three-vrm'; import { MeshBVH } from 'three-mesh-bvh'; import { act, blow, ACTS } from './actos.js';
const V = THREE.Vector3, loader = new GLTFLoader(); loader.register((p) => new VRMLoaderPlugin(p)); let vrm, parts, r, cam, scene, zone, key;
window.load = async (url) => {
  const g = await loader.loadAsync(url); vrm = g.userData.vrm; scene = new THREE.Scene(); scene.background = new THREE.Color(0xe6ebf5); scene.add(vrm.scene); key = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62); scene.add(key, key.target, new THREE.AmbientLight(0xffffff, Math.PI * 0.36));
  parts = {}; vrm.scene.traverse((o) => { if (o.isSkinnedMesh) { o.frustumCulled = false; const n = o.name.replace(/_\d+$/, '').replace(/ \(Outline\)/, ''); if (!parts[n]) parts[n] = o; } });
  const S = g.parser.json.extensions.VRMC_springBone?.springs ?? [], nodes = await g.parser.getDependencies('node'), of = new Map(); for (const s of S) for (const j of s.joints) of.set(nodes[j.node], s.name.replace(/\d+$/, ''));
  const h = parts.hair, sk = h.skeleton.bones, J = h.geometry.attributes.skinIndex, W = h.geometry.attributes.skinWeight; zone = Array.from({ length: J.count }, (_, i) => { let k = 0; for (let e = 1; e < 4; e++) if (W.getComponent(i, e) > W.getComponent(i, k)) k = e; return of.get(sk[J.getComponent(i, k)]) ?? 'fijo'; });
  window.start('quieto'); window.still = depths().out; const b0 = {}; for (const w of ['head', 'trunk', 'arms']) window.still[w].forEach((x, i) => { if (x > 0.005 && zone[i] !== 'fijo') b0[zone[i] + '>' + w] = Math.max(b0[zone[i] + '>' + w] ?? 0, Math.round(x * 1000)); }); return { quieto: b0, parts: Object.keys(parts), springs: S.length, joints: S.reduce((a, s) => a + s.joints.length, 0), bones: sk.length, meets: S.reduce((a, s) => a + s.colliderGroups.length, 0) / S.length };
};
const world = (m) => { const n = m.geometry.attributes.position.count, out = new Float32Array(n * 3), v = new V(); for (let i = 0; i < n; i++) { m.getVertexPosition(i, v); v.applyMatrix4(m.matrixWorld); out.set([v.x, v.y, v.z], i * 3); } return out; };
const bvh = (names) => { const pos = [], idx = []; for (const n of names) { const m = parts[n]; if (!m) continue; const o = pos.length / 3; for (const x of world(m)) pos.push(x); for (const i of m.geometry.index.array) idx.push(i + o); } const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(new Float32Array(pos), 3)); g.setIndex(idx); return new MeshBVH(g); };
const bone = (n) => vrm.humanoid.getRawBoneNode(n).getWorldPosition(new V());
/** How deep each point of the hair lies in head, trunk or arms, in metres; 0 outside. Seen from the middle line of each. */
function depths() {
  vrm.scene.updateMatrixWorld(true); const h = world(parts.hair), n = h.length / 3, head = bvh(['face']), trunk = bvh(['top', 'body', 'neck', 'skirt', 'trousers']); const H = bone('head'), N = bone('neck'), C = bone('hips'), up = new V(0, 1, 0).transformDirection(vrm.humanoid.getRawBoneNode('head').matrixWorld), fw = new V(0, 0, 1).transformDirection(vrm.humanoid.getRawBoneNode('head').matrixWorld);
  const lines = [[C, bone('chest'), 0.24], [bone('chest'), N, 0.24], ...['left', 'right'].flatMap((s) => [[bone(s + 'UpperArm'), bone(s + 'LowerArm'), 0.09], [bone(s + 'LowerArm'), bone(s + 'Hand'), 0.08]])];
  const mid = H.clone().addScaledVector(up, 0.095), p = new V(), q = new V(), d = new V(), ray = new THREE.Ray(), out = { head: new Float32Array(n), trunk: new Float32Array(n), arms: new Float32Array(n) };
  const cast = (tree, a, b) => { d.copy(b).sub(a); const L = d.length(); if (L < 1e-4) return 0.05; ray.origin.copy(a); ray.direction.copy(d).divideScalar(L); const x = tree.raycastFirst(ray, THREE.DoubleSide); return x ? Math.max(0, x.distance - L) : 0; };
  for (let i = 0; i < n; i++) {
    p.fromArray(h, i * 3); const y = q.copy(p).sub(H).dot(up);
    if (y > 0.0 && p.distanceTo(mid) < 0.2) out.head[i] = cast(head, mid, p);
    lines.forEach(([a, b, R], k) => { d.copy(b).sub(a); const t = q.copy(p).sub(a).dot(d) / d.lengthSq(); if (t < (k ? 0.02 : 0) || t > (k === 1 ? 0.93 : 0.98)) return; q.copy(a).addScaledVector(d, t); if (q.distanceTo(p) > R) return; const o = q.clone(); const x = cast(trunk, o, p); const w = k < 2 ? 'trunk' : 'arms'; if (x < 0.08) out[w][i] = Math.max(out[w][i], x); });
  }
  return { out, h };
}
/** One action: where hair goes in, and how far the fringe swings, in millimetres. */
window.run = (kind, every = 10) => {
  vrm.springBoneManager?.reset(); act(vrm, 0, kind); vrm.update(1 / 60); vrm.springBoneManager?.reset(); for (let i = 0; i < 40; i++) { act(vrm, 0, kind); vrm.update(1 / 60); }
  const res = {}, T = ACTS[kind], swing = {}, note = (z, w, x) => { const k = z + '>' + w; const e = res[k] ??= { max: 0, n5: 0, n10: 0 }; e.max = Math.max(e.max, x); if (x > 0.005) e.n5++; if (x > 0.010) e.n10++; };
  const inv = new THREE.Matrix4(), p = new V(); let base, still, frames = 0;
  for (let f = 0; f < T * 60; f++) { const t = f / 60, w = act(vrm, t, kind); blow(vrm, w, t); vrm.update(1 / 60); if (f % every) continue; frames++;
    const { out, h } = depths(); still ??= window.still ??= out; for (const w of ['head', 'trunk', 'arms']) out[w].forEach((x, i) => { x -= still[w][i]; if (x > 0.0005) note(zone[i], w, x); });
    inv.copy(vrm.humanoid.getRawBoneNode('head').matrixWorld).invert(); const L = new Float32Array(h.length); for (let i = 0; i < h.length / 3; i++) { p.fromArray(h, i * 3).applyMatrix4(inv); p.toArray(L, i * 3); } base ??= L; for (let i = 0; i < zone.length; i++) { const s = Math.hypot(L[i * 3] - base[i * 3], L[i * 3 + 1] - base[i * 3 + 1], L[i * 3 + 2] - base[i * 3 + 2]); swing[zone[i]] = Math.max(swing[zone[i]] ?? 0, s); } }
  blow(vrm, 0, 0); return { res, swing, frames, verts: zone.length };
};
window.stage = (w, h, s = 1) => { r ??= new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true }); r.setPixelRatio(s); r.setSize(w, h, false); cam = new THREE.PerspectiveCamera(20, w / h, 0.05, 40); };
window.start = (kind) => { vrm.springBoneManager?.reset(); act(vrm, 0, kind); vrm.update(1 / 60); vrm.springBoneManager?.reset(); for (let i = 0; i < 40; i++) { act(vrm, 0, kind); vrm.update(1 / 60); } };
window.go = (kind, t, dt) => { const n = Math.round(dt * 60); for (let i = 1; i <= n; i++) { const x = t + i / 60, w = act(vrm, x, kind); blow(vrm, w, x); vrm.expressionManager.setValue('blink', x % 4.1 < 0.12 && x > 1 ? 1 : 0); vrm.update(1 / 60); } };
window.shot = (around, up, at, tall, type = 'image/jpeg') => { const d = tall / 2 / Math.tan(Math.PI / 18), a = around * Math.PI / 180, e = up * Math.PI / 180; cam.position.set(at[0] + d * Math.sin(a) * Math.cos(e), at[1] + d * Math.sin(e), at[2] + d * Math.cos(a) * Math.cos(e)); cam.lookAt(...at); key.position.copy(cam.position).add(new V(0.5, 0.9, 0)); key.target.position.set(...at); r.render(scene, cam); return r.domElement.toDataURL(type, 0.92); };
window.nocol = () => { for (const j of vrm.springBoneManager?.joints ?? []) j.colliderGroups.length = 0; };
window.isReady = true;
