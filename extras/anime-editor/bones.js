// The skeleton on the page: every bone drawn over the figure, picked with a tap, turned with sliders or a gizmo.
// Angles are degrees about X, then Y, then Z, as the engine counts them, and are kept as those of the left side;
// the right side mirrors them.
import * as THREE from 'three';
import { TransformControls } from 'three/examples/jsm/controls/TransformControls.js';

const FINGER = [['Thumb', 'Pulgar'], ['Index', 'Índice'], ['Middle', 'Medio'], ['Ring', 'Anular'], ['Little', 'Meñique']];
const TOE = [['Big', 'Gordo'], ['Second', 'Segundo'], ['Middle', 'Medio'], ['Fourth', 'Cuarto'], ['Little', 'Pequeño']];
export { FINGER, TOE };
// [label, axis, sign, low, high]: what a slider says and which way it turns the bone. Joints end where people's do.
const bend = (low, high) => ['Doblar', 2, -1, low, high];
const LIMB = {
  Shoulder: ['Hombro', [['Subir', 2, 1, -15, 30], ['Adelante', 1, -1, -25, 25]]],
  UpperArm: ['Brazo', [['Subir', 2, 1, -85, 90], ['Adelante', 1, -1, -50, 115], ['Girar', 0, 1, -80, 80]]],
  LowerArm: ['Antebrazo', [['Doblar', 1, -1, -5, 145], ['Arriba', 2, 1, -130, 130], ['Girar', 0, 1, -80, 80]]],
  Hand: ['Mano', [bend(-70, 80), ['De lado', 1, 1, -25, 30], ['Girar', 0, 1, -75, 75]]],
  ...Object.fromEntries(FINGER.slice(1).flatMap(([f, t]) => [[`${f}Proximal`, [`${t} 1`, [bend(-25, 90), ['Abrir', 1, -1, -20, 20]]]], [`${f}Intermediate`, [`${t} 2`, [bend(-5, 105)]]], [`${f}Distal`, [`${t} 3`, [bend(-10, 75)]]]])),
  ThumbMetacarpal: ['Pulgar 1', [['Cerrar', 1, 1, -35, 50], ['Bajar', 2, -1, -30, 50], ['Girar', 0, 1, -30, 45]]],
  ThumbProximal: ['Pulgar 2', [['Doblar', 1, 1, -45, 65], ['Bajar', 2, -1, -15, 20]]],
  ThumbDistal: ['Pulgar 3', [['Doblar', 1, 1, -20, 75]]],
  UpperLeg: ['Muslo', [['Levantar', 0, -1, -45, 120], ['Abrir', 2, 1, -20, 60], ['Girar', 1, 1, -40, 40]]],
  LowerLeg: ['Pierna', [['Doblar', 0, 1, 0, 140], ['Girar', 1, 1, -15, 15]]],
  Foot: ['Pie', [['Estirar', 0, 1, -30, 50], ['Girar', 1, 1, -25, 35], ['Ladear', 2, 1, -20, 20]]],
  Toes: ['Punta del pie', [['Levantar', 0, -1, -30, 50]]],
  ...Object.fromEntries(TOE.map(([n, t]) => [`${n}Toe`, [`Dedo ${t.toLowerCase()}`, [['Levantar', 0, -1, -25, 35], ['Abrir', 1, 1, -8, 8]]]])),
};
const TRUNK = {
  hips: ['Cadera', [['Inclinar', 0, 1, -40, 40], ['Girar', 1, 1, -60, 60], ['Ladear', 2, 1, -25, 25]]],
  spine: ['Columna', [['Inclinar', 0, 1, -30, 45], ['Girar', 1, 1, -35, 35], ['Ladear', 2, 1, -25, 25]]],
  chest: ['Tórax', [['Inclinar', 0, 1, -20, 30], ['Girar', 1, 1, -30, 30], ['Ladear', 2, 1, -20, 20]]],
  upperChest: ['Pecho', [['Inclinar', 0, 1, -15, 25], ['Girar', 1, 1, -25, 25], ['Ladear', 2, 1, -15, 15]]],
  neck: ['Cuello', [['Inclinar', 0, 1, -30, 35], ['Girar', 1, 1, -45, 45], ['Ladear', 2, 1, -30, 30]]],
  head: ['Cabeza', [['Inclinar', 0, 1, -30, 35], ['Girar', 1, 1, -50, 50], ['Ladear', 2, 1, -30, 30]]],
};
/** Fingers bend as far as a closed hand does, where their tips lie on the palm: no further, or they would go into it. */
export function ends(fist) { for (const [n, t] of Object.entries(fist)) { const [, own] = parts(n); if (!own.startsWith('Thumb')) LIMB[own][1][0][4] = Math.ceil(-t[2]); } }
/** Zones of the panel with their bones, without the side. */
export const ZONES = { Tronco: Object.keys(TRUNK), Brazo: ['Shoulder', 'UpperArm', 'LowerArm', 'Hand'], Dedos: Object.keys(LIMB).filter((n) => /Proximal|Intermediate|Distal|Metacarpal/.test(n)), Pierna: ['UpperLeg', 'LowerLeg', 'Foot', 'Toes'], 'Dedos del pie': TOE.map(([n]) => `${n}Toe`) };
/** Side ('left', 'right' or '') and the rest of a bone's name. */
export const parts = (n) => { const m = /^(left|right)([A-Z]\w*)$/.exec(n); return m ? [m[1], m[2]] : ['', n]; };
export const about = (n) => { const [side, own] = parts(n); return (side ? LIMB : TRUNK)[own]; };
export const label = (n) => { const [side] = parts(n); const t = about(n)[0], end = /^(Mano|Pierna|Punta)/.test(t) ? 'a' : 'o'; return side ? `${t} ${side === 'left' ? 'izquierd' : 'derech'}${end}` : t; };
export const NAMES = [...Object.keys(TRUNK), ...['left', 'right'].flatMap((s) => Object.keys(LIMB).map((n) => s + n))];
const small = (n) => /Proximal|Intermediate|Distal|Metacarpal|\wToe$/.test(n);

/** The next joint after each bone: where it is drawn to. */
const NEXT = { hips: 'spine', spine: 'chest', chest: 'upperChest', upperChest: 'neck', neck: 'head', Shoulder: 'UpperArm', UpperArm: 'LowerArm', LowerArm: 'Hand', Hand: 'MiddleProximal', UpperLeg: 'LowerLeg', LowerLeg: 'Foot', Foot: 'Toes', Toes: 'MiddleToe', ThumbMetacarpal: 'ThumbProximal', ThumbProximal: 'ThumbDistal', ...Object.fromEntries(FINGER.slice(1).flatMap(([f]) => [[`${f}Proximal`, `${f}Intermediate`], [`${f}Intermediate`, `${f}Distal`]])) };
const COLOUR = { '': 0xf2b33d, left: 0x3f8fe0, right: 0xe2604f }, PICKED = 0x35d07f;
const v = (n = 3) => Array.from({ length: n }, () => new THREE.Vector3());

/** `rig.turns` holds what was changed: bone -> [x, y, z]. `changed` is told when a bone is picked or turned by hand. */
export function skeleton(scene, camera, canvas, orbit, changed) {
  const rig = { turns: {}, on: false, picked: '', mirror: true };
  let vrm = null, nodes = new Map(), rest = new Map(), dragging = false;
  // A bone as animators know it: thin at both ends, thickest near its root.
  const shape = new THREE.OctahedronGeometry(1, 0); { const p = shape.attributes.position; for (let i = 0; i < p.count; i++) p.setY(i, p.getY(i) > 0.5 ? 1 : p.getY(i) < -0.5 ? 0 : 0.17); shape.computeVertexNormals(); }
  const paint = { transparent: true, opacity: 0.92, flatShading: true };
  const bones = new THREE.InstancedMesh(shape, new THREE.MeshLambertMaterial(paint), NAMES.length), knots = new THREE.InstancedMesh(new THREE.SphereGeometry(1, 12, 8), new THREE.MeshLambertMaterial({ ...paint, flatShading: false }), NAMES.length);
  const group = new THREE.Group(); group.add(bones, knots); group.visible = false; scene.add(group);
  for (const [i, m] of [bones, knots].entries()) { m.frustumCulled = false; m.renderOrder = 900 + i; }
  // Drawn over everything else, and right among themselves.
  bones.onBeforeRender = (r) => r.clearDepth();
  const gizmo = new TransformControls(camera, canvas); gizmo.setMode('rotate'); gizmo.setSpace('local'); gizmo.setSize(0.55);
  const helper = gizmo.getHelper(); helper.renderOrder = 950; scene.add(helper);
  const euler = new THREE.Euler(), quat = new THREE.Quaternion(), deg = THREE.MathUtils.radToDeg, rad = THREE.MathUtils.degToRad;
  const flip = (n, t) => parts(n)[0] === 'right' ? [t[0], -t[1], -t[2]] : t;
  gizmo.addEventListener('dragging-changed', (e) => { dragging = e.value; orbit.enabled = !e.value; if (!e.value) changed('turned'); });
  gizmo.addEventListener('objectChange', () => {
    const n = rig.picked, node = nodes.get(n); if (!n || !node || !dragging) return;
    euler.setFromQuaternion(node.quaternion, 'ZYX'); const t = flip(n, [euler.x, euler.y, euler.z].map(deg)), room = about(n)[1];
    // It stops where the sliders do.
    rig.turn(n, t.map((a, i) => { const r = room.find((r) => r[1] === i); return r ? Math.min(Math.max(a * r[2], r[3]), r[4]) * r[2] : 0; })); changed('turning');
  });
  rig.turn = (n, t) => { rig.turns[n] = t.map((a) => +a.toFixed(1)); const [side, own] = parts(n); if (side && rig.mirror) rig.turns[(side === 'left' ? 'right' : 'left') + own] = [...rig.turns[n]]; };
  /** Brings turns from elsewhere within what each joint does. */
  rig.settle = () => { for (const [n, t] of Object.entries(rig.turns)) if (/(Index|Middle|Ring|Little)(Proximal|Intermediate|Distal)$/.test(n)) t[2] = -Math.min(-t[2], about(n)[1][0][4]); };
  rig.at = (n) => rig.turns[n] ?? [0, 0, 0];
  rig.pick = (n) => { rig.picked = n; hook(); };
  const hook = () => { const n = nodes.get(rig.picked); if (n && rig.on) gizmo.attach(n); else gizmo.detach(); const r = rig.picked ? about(rig.picked)[1].map((r) => r[1]) : []; [gizmo.showX, gizmo.showY, gizmo.showZ] = [0, 1, 2].map((i) => r.includes(i)); };
  rig.show = (on) => { rig.on = on; group.visible = on; hook(); };
  /** A new figure takes the place of the old one. */
  rig.wear = (figure) => {
    vrm = figure; gizmo.detach(); nodes = new Map(); rest = new Map();
    for (const n of NAMES) { const raw = vrm.humanoid.getRawBoneNode(n) ?? vrm.scene.getObjectByName(n); if (!raw) continue; nodes.set(n, vrm.humanoid.getNormalizedBoneNode(n) ?? raw); rest.set(n, { raw, y: raw.getWorldPosition(new THREE.Vector3()).y - vrm.scene.position.y }); }
    hook();
  };
  /** Turns the bones. While the figure moves, only fingers and toes stay as they were set. */
  rig.apply = (moving, hands) => {
    helper.visible = gizmo.enabled = rig.on && !moving;
    for (const [n, node] of nodes) {
      const [side, own] = parts(n), set = moving && !small(n) ? undefined : rig.turns[n];
      const t = set ?? (side && hands[`left${own}`]); if (!t && !(own.endsWith('Toe') || !moving)) continue;
      const [x, y, z] = flip(n, t || [0, 0, 0]).map(rad); if (t || own.endsWith('Toe')) node.quaternion.setFromEuler(euler.set(x, y, z, 'ZYX'));
    }
  };
  /** Stands the figure on the floor whatever its legs do. */
  rig.ground = () => {
    if (!Object.keys(rig.turns).some((n) => /hips|Leg|Foot|Toes$/.test(n))) return; const [p] = v(1); let low = Infinity; vrm.scene.updateMatrixWorld(true);
    for (const n of ['leftFoot', 'rightFoot', 'leftToes', 'rightToes']) { const r = rest.get(n); if (r) low = Math.min(low, r.raw.getWorldPosition(p).y - r.y); }
    if (Number.isFinite(low)) vrm.scene.position.y -= low;
  };
  const [a, b, d] = v(3), up = new THREE.Vector3(0, 1, 0), m = new THREE.Matrix4(), size = new THREE.Vector3(), hue = new THREE.Color();
  /** Both ends of a bone in the world. */
  const span = (n) => {
    const [side, own] = parts(n), r = rest.get(n), to = rest.get(side + (NEXT[own] ?? '')); r.raw.getWorldPosition(a);
    if (to && to !== r) return to.raw.getWorldPosition(b);
    // The last bone of a chain goes on the way it points.
    if (own === 'head') return b.set(0, 0.16, 0).applyQuaternion(r.raw.getWorldQuaternion(quat)).add(a);
    if (own.endsWith('Toe')) return b.set(0, -0.004, 0.026).applyQuaternion(r.raw.getWorldQuaternion(quat)).add(a);
    return b.copy(r.raw.position).multiplyScalar(0.85).applyQuaternion(r.raw.getWorldQuaternion(quat)).add(a);
  };
  rig.draw = () => {
    if (!group.visible || !vrm) return;
    NAMES.forEach((n, i) => {
      if (!rest.has(n)) { m.makeScale(0, 0, 0); bones.setMatrixAt(i, m); knots.setMatrixAt(i, m); return; }
      span(n); d.subVectors(b, a); const long = d.length(), wide = small(n) ? 0.0032 : Math.min(Math.max(long * 0.085, 0.007), 0.017);
      quat.setFromUnitVectors(up, d.divideScalar(long || 1)); bones.setMatrixAt(i, m.compose(a, quat, size.set(wide, long, wide))); knots.setMatrixAt(i, m.compose(a, quat, size.setScalar(wide * 0.72)));
      hue.set(n === rig.picked ? PICKED : COLOUR[parts(n)[0]]); bones.setColorAt(i, hue); knots.setColorAt(i, n === rig.picked ? hue : hue.lerp(new THREE.Color(0xffffff), 0.55));
    });
    for (const x of [bones, knots]) { x.instanceMatrix.needsUpdate = true; x.instanceColor.needsUpdate = true; }
  };
  /** The bone nearest to a place on the canvas, or none within a finger's width. */
  rig.near = (x, y) => {
    let best = '', least = 18; const w = canvas.clientWidth, h = canvas.clientHeight, s = (p) => { p.project(camera); return [(p.x + 1) / 2 * w, (1 - p.y) / 2 * h]; };
    for (const n of rest.keys()) { span(n); const p = s(a), q = s(b), e = [q[0] - p[0], q[1] - p[1]], l = e[0] ** 2 + e[1] ** 2, t = l ? Math.min(1, Math.max(0, ((x - p[0]) * e[0] + (y - p[1]) * e[1]) / l)) : 0, far = Math.hypot(x - p[0] - t * e[0], y - p[1] - t * e[1]) + 4 * Math.abs(t - 0.45); if (far < least) { least = far; best = n; } }
    return best;
  };
  let down = null;
  canvas.addEventListener('pointerdown', (e) => { down = e.isPrimary ? [e.clientX, e.clientY] : null; });
  canvas.addEventListener('pointerup', (e) => {
    if (!rig.on || !down || dragging || (gizmo.enabled && gizmo.axis) || Math.hypot(e.clientX - down[0], e.clientY - down[1]) > 6) return;
    const r = canvas.getBoundingClientRect(), n = rig.near(e.clientX - r.left, e.clientY - r.top); if (n) { rig.pick(n); changed('picked'); }
  });
  rig.place = (n) => rest.get(n)?.raw.getWorldPosition(new THREE.Vector3());
  return rig;
}
