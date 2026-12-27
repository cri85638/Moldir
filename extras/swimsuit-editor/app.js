// The page of the swimsuit editor: a slider for each measure of the suit, on the finished character.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { VRMLoaderPlugin, VRMUtils } from '@pixiv/three-vrm';

const $ = (q) => document.querySelector(q);
const el = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };

// [key, label, low, high, usual] for measures, [key, label, colour], [key, label, on]. The ends are those of
// the engine (`SwimCut::ENDS`), which refuses anything beyond them.
const GROUPS = [
  ['Colores', [['color', 'Traje', '#35499a'], ['trim', 'Costura', '#35499a'], ['choker', 'Cuello', '#35499a'], ['seam', 'Ancho de la costura', 0.5, 2.5, 1]]],
  ['Escote y espalda', [['neck', 'Escote', 0, 1, 0.75], ['back', 'Espalda', 0, 1, 0.8], ['straps', 'Ancho de los tirantes', 0.6, 1.6, 1]]],
  ['Ventana', [['window', 'Con ventana', true], ['window_width', 'Ancho', 0.4, 1.15, 1], ['window_height', 'Alto', 0.4, 1.15, 1], ['window_drop', 'Bajar', 0, 1, 0]]],
  ['Piernas', [['legs', 'Altura del corte', 0, 1, 1]]],
];
const ALL = GROUPS.flatMap((g) => g[1]);
const usual = () => Object.fromEntries(ALL.map((c) => [c[0], c.at(-1)]));
const KEEP = 'sculta-swimsuit';
const valid = (c, v) => c.length === 5 ? Number.isFinite(v) && v >= c[2] && v <= c[3] : typeof c[2] === 'boolean' ? typeof v === 'boolean' : /^#[0-9a-f]{6}$/.test(v);
let state = usual();
try { const old = JSON.parse(localStorage.getItem(KEEP)) ?? {}; for (const c of ALL) if (valid(c, old[c[0]])) state[c[0]] = old[c[0]]; } catch { /* private mode */ }

/** The change as a line in Sculta's language, on top of the character of the recipe. */
function line() {
  const n = (k) => `${k}=${+state[k].toFixed(2)}`;
  const keys = [`color="${state.color}"`, `trim="${state.trim}"`, `pattern="${state.window ? 'window' : 'plain'}"`, ...['neck', 'back', 'straps', 'legs', 'window_width', 'window_height', 'window_drop', 'seam'].map(n)];
  return `caro = character(caro, [wear("swimsuit", ${keys.join(', ')}), wear("choker", kind="wide", color="${state.choker}")])`;
}

// ---- the engine ----
const worker = new Worker(URL.createObjectURL(new Blob([WORKER], { type: 'text/javascript' })));
const note = (t) => { $('#note').textContent = t; };
let busy = true, wanted = JSON.stringify(state) !== JSON.stringify(usual()), last = null;
function rebuild() {
  try { localStorage.setItem(KEEP, JSON.stringify(state)); } catch { /* private mode */ }
  wanted = true;
  next();
}
function next() {
  if (!wanted) { note(''); return; }
  note('Actualizando…');
  if (busy) return;
  [busy, wanted] = [true, false];
  worker.postMessage(line());
}
worker.onmessage = async ({ data }) => {
  busy = false;
  if (data.error) { note(data.error); return; }
  if (data.file) { last = data.file; await show(data.file); }
  next();
};
worker.onerror = (e) => { busy = false; note(`El motor no arrancó: ${e.message}`); };

// ---- the stage ----
const draw = new THREE.WebGLRenderer({ canvas: $('canvas'), antialias: true });
const scene = new THREE.Scene();
scene.background = new THREE.Color(0xe6ebf5);
const cam = new THREE.PerspectiveCamera(22, 1, 0.05, 60), orbit = new OrbitControls(cam, draw.domElement);
orbit.enableDamping = true;
const key = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62);
key.position.set(0.42, 0.52, 1);
cam.add(key, key.target);
key.target.position.set(0, 0, -1);
scene.add(cam, new THREE.AmbientLight(0xffffff, Math.PI * 0.36));
const VIEWS = { Frente: 0, Lado: Math.PI / 2, Espalda: Math.PI };
/** Look at the whole figure from one side. */
function look(way) {
  const high = 1.86, far = Math.max(high, 0.95 / cam.aspect) / 2 / Math.tan((cam.fov * Math.PI) / 360);
  orbit.target.set(0, 0.80, 0);
  cam.position.set(Math.sin(way) * far, 0.80, Math.cos(way) * far);
}
let side = 0;
new ResizeObserver(() => {
  const b = $('#stage').getBoundingClientRect();
  draw.setPixelRatio(Math.min(devicePixelRatio, 2));
  draw.setSize(b.width, b.height, false);
  cam.aspect = b.width / b.height;
  cam.updateProjectionMatrix();
  look(side);
}).observe($('#stage'));

const loader = new GLTFLoader();
loader.register((p) => new VRMLoaderPlugin(p));
let vrm = null, pose = Object.keys(POSES)[0];
async function show(bytes) {
  const g = await loader.parseAsync(bytes.slice(0), ''), old = vrm;
  vrm = g.userData.vrm;
  vrm.scene.traverse((o) => { o.frustumCulled = false; });
  strike();
  vrm.update(0);
  vrm.springBoneManager?.reset();
  scene.add(vrm.scene);
  if (old) { scene.remove(old.scene); VRMUtils.deepDispose(old.scene); }
}
const turn = new THREE.Euler();
function strike() {
  vrm.humanoid.resetNormalizedPose();
  for (const [bone, d] of Object.entries(POSES[pose] ?? {})) vrm.humanoid.getNormalizedBoneNode(bone)?.quaternion.setFromEuler(turn.set(...d.map((a) => a * Math.PI / 180), 'ZYX'));
}
const clock = new THREE.Clock();
draw.setAnimationLoop(() => {
  const dt = Math.min(clock.getDelta(), 1 / 20);
  vrm?.update(dt);
  orbit.update();
  draw.render(scene, cam);
});

// ---- the controls ----
for (const [name, way] of Object.entries(VIEWS)) $('#views').append(el('button', { type: 'button', textContent: name, onclick: () => { side = way; look(way); } }));
for (const name of Object.keys(POSES)) {
  const b = el('button', { type: 'button', textContent: name, onclick: () => { pose = name; if (vrm) strike(); for (const x of document.querySelectorAll('[data-pose]')) x.setAttribute('aria-pressed', String(x === b)); } });
  b.dataset.pose = name;
  b.setAttribute('aria-pressed', String(name === pose));
  $('#views').append(b);
}
function controls() {
  const box = $('#controls');
  box.replaceChildren();
  for (const [title, items] of GROUPS) {
    box.append(el('h2', { textContent: title }));
    for (const c of items) {
      const [k, name] = c, row = el('label', {}, name);
      if (c.length === 5) {
        const [, , low, high] = c, percent = (v) => `${Math.round(100 * (v - low) / (high - low))} %`, out = el('output', { textContent: percent(state[k]) });
        const input = el('input', { type: 'range', min: low, max: high, step: 0.01, value: state[k] });
        input.oninput = () => { state[k] = +input.value; out.textContent = percent(state[k]); };
        input.onchange = rebuild;
        row.append(out, input);
      } else if (typeof c[2] === 'boolean') {
        const input = el('input', { type: 'checkbox', checked: state[k] });
        input.onchange = () => { state[k] = input.checked; dim(); rebuild(); };
        row.append(input);
      } else {
        const input = el('input', { type: 'color', value: state[k] });
        input.onchange = () => { state[k] = input.value; rebuild(); };
        row.append(input);
      }
      row.dataset.key = k;
      box.append(row);
    }
  }
  dim();
}
/** The measures of a window count only while there is one. */
const dim = () => document.querySelectorAll('[data-key^=window_]').forEach((r) => { r.classList.toggle('off', !state.window); r.querySelector('input').disabled = !state.window; });
controls();
$('#reset').onclick = () => { state = usual(); controls(); rebuild(); };
$('#save').onclick = () => { if (!last) return; const a = el('a', { href: URL.createObjectURL(new Blob([last], { type: 'model/gltf-binary' })), download: 'caro.vrm' }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 5000); };
$('#copy').onclick = async () => {
  try { await navigator.clipboard.writeText(line()); note('Receta copiada'); setTimeout(next, 1500); } catch { prompt('Copia la receta:', line()); }
};

(async () => {
  last = Uint8Array.from(atob(MODEL), (c) => c.charCodeAt(0)).buffer;
  await show(last);
  note(wanted ? 'Actualizando…' : 'Preparando el motor…');
  worker.postMessage('');
})().catch((e) => note(`No se pudo mostrar el modelo: ${e.message ?? e}`));
