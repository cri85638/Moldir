// Shows one .vrm that lies in the page itself: turn it with a finger or the mouse, let it move.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { VRMLoaderPlugin, VRMUtils } from '@pixiv/three-vrm';
import { act, blow, hang } from '../../../extras/anime-editor/moves.js';

const $ = (id) => document.getElementById(id);
const MOVES = { quieto: 'Quieto', girar: 'Girar', caminar: 'Caminar', correr: 'Correr', saltar: 'Saltar', viento: 'Viento' };
const FACES = { neutral: 'Neutro', smile: 'Sonrisa', happy: 'Alegre', laugh: 'Risa', grin: 'Sonrisa con dientes', wink: 'Guiño', smug: 'Pícaro', relaxed: 'Sereno', angry: 'Enfado', sad: 'Triste', surprised: 'Sorpresa', shy: 'Timidez', pout: 'Mohín', aa: 'A', ee: 'E', ih: 'I', oh: 'O', ou: 'U' };

const draw = new THREE.WebGLRenderer({ canvas: $('view'), antialias: true });
const scene = new THREE.Scene();
scene.background = new THREE.Color(0xe6ebf5);
const cam = new THREE.PerspectiveCamera(22, 1, 0.05, 60), orbit = new OrbitControls(cam, draw.domElement);
orbit.enableDamping = true;
// The key light hangs on the camera, so every side is lit as in Sculta's own pictures.
const key = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62);
key.position.set(0.42, 0.52, 1);
cam.add(key, key.target);
key.target.position.set(0, 0, -1);
scene.add(cam, new THREE.AmbientLight(0xffffff, Math.PI * 0.36));

function fit() {
  const [w, h] = [innerWidth, innerHeight];
  draw.setPixelRatio(Math.min(devicePixelRatio, 2));
  draw.setSize(w, h, false);
  cam.aspect = w / h;
  cam.updateProjectionMatrix();
}
addEventListener('resize', fit);
fit();

async function start() {
  const loader = new GLTFLoader();
  loader.register((p) => new VRMLoaderPlugin(p));
  const bytes = Uint8Array.from(atob(MODEL), (c) => c.charCodeAt(0));
  const gltf = await loader.parseAsync(bytes.buffer, '');
  const vrm = gltf.userData.vrm;
  VRMUtils.rotateVRM0(vrm);
  scene.add(vrm.scene);
  vrm.scene.traverse((o) => { o.frustumCulled = false; });
  vrm.scene.updateMatrixWorld(true);
  const box = new THREE.Box3().setFromObject(vrm.scene), tall = box.max.y - box.min.y;
  const look = (near) => {
    // Room for the bar of buttons below the feet.
    const high = near ? 0.42 : (tall * 1.06) / (1 - 90 / innerHeight), far = Math.max(high, (near ? 0.36 : 0.95) / cam.aspect) / 2 / Math.tan((cam.fov * Math.PI) / 360);
    const y = near ? vrm.humanoid.getRawBoneNode('head').getWorldPosition(new THREE.Vector3()).y + 0.05 : box.max.y + 0.03 * tall - high / 2;
    orbit.target.set(0, y, 0);
    cam.position.set(Math.sin(0.35) * far, y, Math.cos(0.35) * far);
  };
  look(false);

  let move = 'quieto', face = 'neutral', t = 0, close = false;
  const arms = hang(vrm);
  const bar = $('bar');
  for (const [k, name] of Object.entries(MOVES)) {
    const b = Object.assign(document.createElement('button'), { textContent: name, type: 'button' });
    b.onclick = () => { move = k; t = 0; for (const x of bar.querySelectorAll('[data-move]')) x.setAttribute('aria-pressed', String(x === b)); };
    b.dataset.move = k;
    b.setAttribute('aria-pressed', String(k === move));
    bar.append(b);
  }
  // Poses that came along with the model: degrees about X, Y and Z for every bone they name.
  const poses = POSES.startsWith('{') ? JSON.parse(POSES) : {};
  for (const name of Object.keys(poses)) {
    const b = Object.assign(document.createElement('button'), { textContent: name, type: 'button' });
    b.onclick = () => { move = `pose:${name}`; for (const x of bar.querySelectorAll('[data-move]')) x.setAttribute('aria-pressed', String(x === b)); };
    b.dataset.move = `pose:${name}`;
    b.setAttribute('aria-pressed', 'false');
    bar.append(b);
  }
  const turn = new THREE.Euler();
  const strike = (pose) => {
    vrm.humanoid.resetNormalizedPose();
    for (const [bone, [x, y, z]] of Object.entries(pose)) vrm.humanoid.getNormalizedBoneNode(bone)?.quaternion.setFromEuler(turn.set(x * Math.PI / 180, y * Math.PI / 180, z * Math.PI / 180, 'ZYX'));
  };
  bar.querySelector('[data-move^="pose:"]')?.click();
  const zoom = Object.assign(document.createElement('button'), { textContent: 'Ver la cara', type: 'button' });
  zoom.onclick = () => { look((close = !close)); zoom.textContent = close ? 'Cuerpo entero' : 'Ver la cara'; };
  const pick = document.createElement('select');
  pick.setAttribute('aria-label', 'Expresión');
  const known = new Set(vrm.expressionManager?.expressions.map((e) => e.expressionName));
  for (const [k, name] of Object.entries(FACES)) if (k === 'neutral' || known.has(k)) pick.append(new Option(name, k));
  pick.onchange = () => { face = pick.value; };
  bar.prepend(zoom, pick);
  bar.hidden = false;
  $('say').remove();

  const clock = new THREE.Clock();
  draw.setAnimationLoop(() => {
    const dt = Math.min(clock.getDelta(), 1 / 20);
    t += dt;
    const still = move.startsWith('pose:');
    blow(vrm, act(vrm, t, still ? 'quieto' : move, arms), t);
    if (still) strike(poses[move.slice(5)]);
    const e = vrm.expressionManager;
    if (e) {
      for (const k of known) e.setValue(k, 0);
      if (face !== 'neutral') e.setValue(face, 1);
      // A blink now and then, unless the face already closes the eyes.
      const c = t % 3.7;
      e.setValue('blink', c > 3.5 ? Math.sin(((c - 3.5) / 0.2) * Math.PI) : 0);
    }
    vrm.update(dt);
    orbit.update();
    draw.render(scene, cam);
  });
}
start().catch((e) => { $('say').textContent = `No se pudo mostrar el modelo: ${e.message ?? e}`; });
