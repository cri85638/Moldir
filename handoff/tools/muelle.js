import * as THREE from 'three'; import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js'; import { VRMLoaderPlugin } from '@pixiv/three-vrm'; import { MeshBVH } from 'three-mesh-bvh'; import { act, ACTS } from './actos.js';
// Mide el busto con muelles: cuanto gira, cuanto se mueve, cuanto tarda en parar y si la piel atraviesa la ropa.
const V = THREE.Vector3, loader = new GLTFLoader(); loader.register((p) => new VRMLoaderPlugin(p)); let vrm, js, body, tops, near, inv = new THREE.Matrix4();
const placed = (o) => { const g = o.geometry, n = g.attributes.position.count, a = new Float32Array(3 * n), v = new V(); for (let i = 0; i < n; i++) { o.getVertexPosition(i, v); o.localToWorld(v); a.set([v.x, v.y, v.z], 3 * i); } return a; };
window.load = async (url) => {
  const g = await loader.loadAsync(url); vrm = g.userData.vrm; const all = [...(vrm.springBoneManager?.joints ?? [])]; js = all.filter((j) => /^(left|right)Bust$/.test(j.bone.name)); const parts = {};
  vrm.scene.traverse((o) => { if (o.isSkinnedMesh) { o.frustumCulled = false; const n = o.name.replace(/_\d+$/, '').replace(/ \(Outline\)/, ''); parts[n] ??= o; } }); body = parts.body; tops = Object.entries(parts).filter(([n]) => /^(top|shirt|sweater|tshirt|blazer|hoodie|sailor|cloth)/.test(n)).map((x) => x[1]);
  const si = body.geometry.attributes.skinIndex, sw = body.geometry.attributes.skinWeight, ids = js.map((j) => body.skeleton.bones.indexOf(j.bone)); near = [];
  for (let i = 0; i < si.count; i++) { let w = 0; for (let k = 0; k < 4; k++) if (ids.includes(si.getComponent(i, k))) w += sw.getComponent(i, k); if (w > 0.05) near.push(i); }
  return { huesos: js.map((j) => j.bone.name), partes: Object.keys(parts), ropa: tops.length, puntos: near.length, triangulos: body.geometry.index.count / 3 };
};
const out = () => { if (!tops.length) return null; const p = placed(body), v = new V(), q = {}, n = new V(), a = new V(), b = new V(), c = new V(); const best = new Array(near.length).fill(9);
  for (const t of tops) { const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(placed(t), 3)); g.setIndex(Array.from(t.geometry.index.array)); const h = new MeshBVH(g), I = g.index.array, P = g.attributes.position;
    near.forEach((i, k) => { v.fromArray(p, 3 * i); const r = h.closestPointToPoint(v, q); if (!r || r.distance >= Math.abs(best[k])) return; const f = 3 * r.faceIndex; a.fromBufferAttribute(P, I[f]); b.fromBufferAttribute(P, I[f + 1]); c.fromBufferAttribute(P, I[f + 2]); n.crossVectors(b.sub(a), c.sub(a)); best[k] = Math.sign(n.dot(v.clone().sub(r.point))) * r.distance; }); } return best; };
window.run = (kind, fps, skin) => {
  const r = { grados: 0, mm: 0, quieto_s: 0, fuera: 0, peor_mm: 0 }, rest = js.map((j) => j.bone.quaternion.clone()); act(vrm, 0, kind); vrm.update(0); vrm.springBoneManager.reset(); vrm.update(0); const at0 = skin ? out() : null; const long = js.map((j) => j.child.position.length());
  const dur = ACTS[kind], N = Math.round((dur + 2.5) * fps), hist = [];
  for (let f = 1; f <= N; f++) { const t = Math.min(f / fps, dur); act(vrm, t, kind); vrm.update(1 / fps); let m = 0; js.forEach((j, i) => { const d = 2 * Math.acos(Math.min(1, Math.abs(j.bone.quaternion.dot(j._initialLocalRotation ?? rest[i])))); m = Math.max(m, d); r.mm = Math.max(r.mm, 1000 * long[i] * 2 * Math.sin(d / 2)); }); hist.push(m); r.grados = Math.max(r.grados, m * 57.296);
    if (skin && at0 && f % skin === 0) { vrm.scene.updateMatrixWorld(true); out().forEach((d, k) => { if (d > 0.0005 && at0[k] <= 0.0005) { r.fuera++; r.peor_mm = Math.max(r.peor_mm, d * 1000); } }); } }
  const end = Math.round(dur * fps); const lim = +new URLSearchParams(location.search).get('x') || 0; r.tope = 100 * hist.slice(0, end).filter((h) => h > 0.97 * Math.max(...hist)).length / end; let last = end; for (let f = end; f < N; f++) if (hist[f] * 57.296 > 0.5) last = f; r.quieto_s = (last - end) / fps; return r;
};
window.isReady = true;
