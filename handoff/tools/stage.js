// One stage for ours and theirs: same camera, light, framing.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { VRMLoaderPlugin, VRMUtils } from '@pixiv/three-vrm';
const r = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
document.body.append(r.domElement);
const loader = new GLTFLoader(); loader.register((p) => new VRMLoaderPlugin(p));
let vrm, scene, key, amb, meshes = [];
const V = THREE.Vector3;
const isHair = (m) => /hair|ahoge|bangs|cat_ears|髪/i.test(m.name + ' ' + (m.parent?.name ?? '') + ' ' + [].concat(m.material).map((x) => x.name).join(' '));
window.load = async (url, armsDown = true) => {
  const g = await loader.loadAsync(url);
  vrm = g.userData.vrm;
  if (vrm.meta?.metaVersion === '0') VRMUtils.rotateVRM0(vrm);
  scene = new THREE.Scene(); scene.background = new THREE.Color(0xe6ebf5);
  key = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62); amb = new THREE.AmbientLight(0xffffff, Math.PI * 0.36);
  scene.add(key, key.target, amb, vrm.scene);
  if (armsDown) for (const [n, s] of [['leftUpperArm', -1], ['rightUpperArm', 1]]) { const b = vrm.humanoid.getNormalizedBoneNode(n); if (b) b.rotation.z = s * 1.2 * (vrm.meta?.metaVersion === '0' ? -1 : 1); }
  vrm.update(0); scene.updateMatrixWorld(true);
  meshes = []; vrm.scene.traverse((o) => { if (o.isMesh) { o.frustumCulled = false; meshes.push(o); } });
  const names = meshes.map((m) => [m.name, [].concat(m.material).map((x) => x.name).join('|'), m.geometry.attributes.position.count, isHair(m)]);
  const box = bounds(meshes), head = bone('head'), hips = bone('hips');
  return { names, box, head, hips, meta: vrm.meta?.name ?? vrm.meta?.title, license: vrm.meta?.licenseUrl ?? vrm.meta?.licenseName, bones: Object.fromEntries(['neck','head','leftUpperArm','leftLowerArm','leftHand','leftUpperLeg','leftLowerLeg','leftFoot','hips','leftEye'].map((n) => [n, bone(n)])) };
};
const bone = (n) => { const b = vrm.humanoid.getRawBoneNode(n); return b ? b.getWorldPosition(new V()).toArray() : null; };
const points = (ms) => { const out = []; for (const m of ms) { const p = m.geometry.attributes.position, idx = m.geometry.index; const used = new Set(idx ? idx.array : p.array.map((_, i) => i)); const v = new V(); for (const i of used) { m.getVertexPosition(i, v); m.localToWorld(v); out.push([v.x, v.y, v.z]); } } return out; };
const bounds = (ms) => { const lo = [9, 9, 9], hi = [-9, -9, -9]; for (const p of points(ms)) for (let k = 0; k < 3; k++) { lo[k] = Math.min(lo[k], p[k]); hi[k] = Math.max(hi[k], p[k]); } return { lo, hi }; };
window.tris = (filter) => { const re = new RegExp(filter, 'i'); const out = []; const v = new V(); for (const m of meshes) { if (!re.test(m.name + ' ' + [].concat(m.material).map((x) => x.name).join(' '))) continue; const n = m.geometry.attributes.position.count, w = []; for (let i = 0; i < n; i++) { m.getVertexPosition(i, v); m.localToWorld(v); w.push([+v.x.toFixed(5), +v.y.toFixed(5), +v.z.toFixed(5)]); } out.push({ name: m.name + '#' + [].concat(m.material).map((x) => x.name).join('|'), pos: w, idx: Array.from(m.geometry.index.array).slice(m.geometry.groups[0]?.start ?? 0) }); } return out; };
// mode: toon | clay ; hair: show it or not ; at/tall in metres
window.shoot = ({ around = 0, up = 0, at, tall, w = 500, h = 500, hair = true, mode = 'toon', only = null }) => {
  r.setPixelRatio(1); r.setSize(w, h);
  const cam = new THREE.PerspectiveCamera(12, w / h, 0.05, 60);
  const d = tall / 2 / Math.tan(6 * Math.PI / 180), a = around * Math.PI / 180, e = up * Math.PI / 180, c = new V(...at);
  const dir = new V(Math.sin(a) * Math.cos(e), Math.sin(e), Math.cos(a) * Math.cos(e));
  cam.position.copy(c).addScaledVector(dir, d); cam.lookAt(c); cam.updateMatrixWorld();
  const right = new V().setFromMatrixColumn(cam.matrixWorld, 0), upv = new V().setFromMatrixColumn(cam.matrixWorld, 1);
  key.position.copy(c).addScaledVector(right, 0.42).addScaledVector(upv, 0.52).addScaledVector(dir, 1); key.target.position.copy(c); key.target.updateMatrixWorld();
  const old = [];
  for (const m of meshes) {
    old.push([m, m.visible, m.material, m.geometry.groups.slice()]);
    if (!hair && isHair(m)) m.visible = false;
    if (only && !new RegExp(only, 'i').test(m.name + [].concat(m.material).map((x) => x.name).join(' '))) m.visible = false;
    if (mode === 'clay') {
      const src = [].concat(m.material);
      const mats = src.map((x) => /outline/i.test(x.name) || x.isOutline ? new THREE.MeshBasicMaterial({ visible: false }) : new THREE.MeshStandardMaterial({ color: 0xc9cdd8, roughness: 0.75, side: THREE.DoubleSide, map: null, alphaMap: null, alphaTest: x.alphaTest, transparent: false }));
      src.forEach((x, i) => { if (x.alphaTest > 0 && x.map) { mats[i].map = null; } });
      m.material = Array.isArray(m.material) ? mats : mats[0];
    }
  }
  amb.intensity = mode === 'clay' ? 0.9 : Math.PI * 0.36;
  r.render(scene, cam);
  for (const [m, vis, mat] of old) { m.visible = vis; m.material = mat; }
  return r.domElement.toDataURL('image/png');
};
window.isReady = true;
window.arms = (deg) => { for (const [n, s] of [['leftUpperArm', -1], ['rightUpperArm', 1]]) { const b = vrm.humanoid.getNormalizedBoneNode(n); b.rotation.z = s * deg * Math.PI / 180 * (vrm.meta?.metaVersion === '0' ? -1 : 1); } vrm.update(0); scene.updateMatrixWorld(true); return bone('leftUpperArm'); };
window.where = (n) => bone(n);
