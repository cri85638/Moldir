// La página de caras.mjs: dibuja un .vrm con la misma cámara y la misma luz que los demás.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { VRMLoaderPlugin } from '@pixiv/three-vrm';

// Solo se dibuja lo que está en esta lista. El cuerpo no está: sin ropa no se enseña nunca.
const HEAD = /^(skin_head|features|face|neck|eye_white|iris|eye_shine|lash|brow|lid_line|mouth|hair|hair_.*|glasses)$/;
const W = 480, H = 520, draw = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true }), loaded = new Map();
draw.setSize(W, H);
const name = (m) => [m.material].flat()[0].name.replace(/ \(Outline\)$/, '');

async function open(url) {
  if (loaded.has(url)) return loaded.get(url);
  const loader = new GLTFLoader(); loader.register((p) => new VRMLoaderPlugin(p));
  const vrm = (await loader.loadAsync(url)).userData.vrm, meshes = [];
  vrm.scene.traverse((o) => { if (o.isMesh) { meshes.push(o); o.frustumCulled = false; } });
  for (const m of meshes) m.visible = HEAD.test(name(m));
  vrm.update(0);
  const box = new THREE.Box3(), v = new THREE.Vector3();
  for (const m of meshes) if (/^(skin_head|face)$/.test(name(m))) { const at = m.geometry.attributes.position; for (const i of new Set(m.geometry.index.array)) box.expandByPoint(v.fromBufferAttribute(at, i)); }
  loaded.set(url, { vrm, middle: (box.min.y + box.max.y) / 2, seen: [...new Set(meshes.filter((m) => m.visible).map(name))] });
  return loaded.get(url);
}
window.shot = async (url, degrees, gesture) => {
  const { vrm, middle, seen } = await open(url), scene = new THREE.Scene(); scene.background = new THREE.Color('#e9ebf0'); scene.add(vrm.scene);
  const e = vrm.expressionManager, known = !gesture || !!e.getExpression(gesture);
  for (const x of e.expressions) e.setValue(x.expressionName, x.expressionName === gesture ? 1 : 0);
  vrm.update(0);
  const key = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62); key.position.set(0.5, 1, 1.4); scene.add(key, new THREE.AmbientLight(0xffffff, Math.PI * 0.36));
  const a = degrees * Math.PI / 180, far = 0.2 / Math.tan(8 * Math.PI / 180), cam = new THREE.PerspectiveCamera(16, W / H, 0.05, 20); cam.position.set(Math.sin(a) * far, middle, Math.cos(a) * far); cam.lookAt(0, middle, 0);
  draw.render(scene, cam);
  return { picture: draw.domElement.toDataURL(), known, seen };
};
/** Una hoja con una fila por archivo. rows: [{title, cells: [{label, picture}]}] */
window.sheet = async (rows, foot) => {
  const c = document.createElement('canvas'), top = 46; c.width = W * Math.max(...rows.map((r) => r.cells.length)); c.height = rows.length * (H + top) + 40;
  const g = c.getContext('2d'); g.fillStyle = '#fff'; g.fillRect(0, 0, c.width, c.height);
  for (const [r, row] of rows.entries()) for (const [k, cell] of row.cells.entries()) {
    const i = new Image(); i.src = cell.picture; await i.decode(); g.drawImage(i, k * W, r * (H + top) + top);
    g.fillStyle = '#222'; g.font = 'bold 24px sans-serif'; if (!k) g.fillText(row.title, 14, r * (H + top) + 32); g.fillStyle = '#666'; g.font = '20px sans-serif'; g.fillText(cell.label, k * W + 14, (r + 1) * (H + top) - 14);
  }
  g.fillStyle = '#666'; g.font = '18px sans-serif'; g.fillText(foot, 14, c.height - 13); return c.toDataURL();
};
window.ready = true;
