// Embarrassed: she draws circles with her toe, notices that somebody looks, waves it off with both hands, hides her
// face, peeks with one eye and is caught; she goes down and curls up behind her knees, looks over her arms, ducks, and
// comes up again with a shy smile. shy(vrm, rig, t) sets a moment; it ends in the last one. `rig` comes from
// facing(vrm, new Rig(vrm), solid).
import * as THREE from 'three';
import { FINGERS } from './solid.js';

const V = THREE.Vector3, Q = THREE.Quaternion, rad = Math.PI / 180, E = (x, y, z) => new Q().setFromEuler(new THREE.Euler(x * rad, y * rad, z * rad, 'YXZ')), SIDES = [['left', 1], ['right', -1]];
export const SHY = 20;
/** Who stays on her feet hides and peeks over and over. */
const STAND = [4.6, 8.2], clock = (time, sits) => { const t = Math.max(0, time); return sits ? Math.min(SHY, t) : t < STAND[1] ? t : STAND[0] + (t - STAND[0]) % (STAND[1] - STAND[0]); };
/** A value through [time, value] pairs, eased, flat where it rests. */
const key = (t, k) => { if (t <= k[0][0]) return k[0][1]; for (let i = 1; i < k.length; i++) if (t < k[i][0]) { let u = (t - k[i - 1][0]) / (k[i][0] - k[i - 1][0]); u = u * u * u * (u * (6 * u - 15) + 10); return k[i - 1][1] + (k[i][1] - k[i - 1][1]) * u; } return k[k.length - 1][1]; };
/** From 0 to 1 at a, back at b. */
const span = (t, a, a1, b, b1) => key(t, [[a, 0], [a1, 1], [b, 1], [b1, 0]]);
const MOST = [[70, 75, 40], [70, 79, 33], [75, 96, 28], [85, 98, 36]], ASIDE = [-7, 0, 6, 12];
/** A hand with its fingers along `u` and its palm towards `n`. */
function palm(f, u, n) { const x = u.clone().normalize().multiplyScalar(f), y = n.clone().negate(); y.addScaledVector(x, -y.dot(x)).normalize(); return new Q().setFromRotationMatrix(new THREE.Matrix4().makeBasis(x, y, x.clone().cross(y))); }

export function shy(vrm, rig, time) {
  const t = clock(time, rig.sits), g = rig, R = g.rest, k = (g.leg[0] + g.leg[1]) / 0.82, n = (b) => g.n(b);
  vrm.humanoid.resetNormalizedPose(); vrm.scene.position.set(0, 0, 0); vrm.scene.rotation.y = 0; rig.rests = t > 9.2;
  // What happens when.
  const idle = 1 - key(t, [[1.9, 0], [2.1, 1]]), jump = span(t, 1.95, 2.08, 2.12, 2.36), up = key(t, [[1.95, 0], [2.25, 1]]), wave = span(t, 2.55, 2.75, 3.75, 4.05), hide = (f) => key(t - (f > 0 ? 0 : 0.07), [[3.9, 0], [4.4, 1], [8.5, 1], [9.4, 0]]), hug1 = (f) => key(t - (f > 0 ? 0.28 : 0), [[8.55, 0], [9.75, 1]]);
  const down = key(t, [[8.2, 0], [9.3, 0.62], [10.2, 1]]), ball = key(t, [[9.2, 0], [10.6, 1]]), one = span(t, 6.0, 6.3, 7.35, 7.5), both = span(t, 6.7, 7.0, 7.35, 7.5), caught = span(t, 7.35, 7.48, 7.6, 8.1);
  const look1 = span(t, 12.3, 12.75, 13.55, 13.72), look2 = key(t, [[14.7, 0], [15.6, 0.75], [16.6, 0.8], [17.5, 1]]), rise = Math.max(look1 * 0.8, look2), smile = key(t, [[16.9, 0], [17.7, 1]]), giggle = Math.sin(time * 21) * span(t, 17.9, 18.05, 18.7, 19.0);
  const quick = span(t, 2.1, 2.5, 11.5, 13), breath = Math.sin(time * 2.1) * (1 - quick) + Math.sin(time * 5.2) * 0.9 * quick, shake = Math.sin(time * 33) * (span(t, 10.4, 10.9, 12, 12.4) + 0.7 * caught + 0.35 * span(t, 4.4, 4.7, 5.9, 6.1));
  const no = Math.sin((t - 2.6) * 11) * wave + 0.75 * Math.sin((t - 4.5) * 7.4) * span(t, 4.5, 4.75, 5.6, 5.95) + 0.35 * Math.sin((t - 11) * 9) * span(t, 11.0, 11.2, 11.9, 12.2), rock = Math.sin((time - 10.4) * 3.3) * ball * (1 - look2);
  // Weight on one leg, a small hop when she notices, then down: over the feet first, back onto the floor.
  const sway = (Math.sin(time * 1.3) * 0.010 - 0.022 * idle + 0.010 * no) * (1 - down) * k, stand = R.hips.y - 0.012 * k, seat = 0.040 * k, crouch = 0.030 * (span(t, 4.1, 4.6, 8.2, 8.6)) * (1 - 0.5 * one) + 0.022 * caught + 0.018 * key(t, [[1.75, 0], [1.95, 1], [2.05, 0]]) + 0.014 * key(t, [[2.3, 0], [2.4, 1], [2.6, 0]]);
  n('hips').position.set(R.hips.x + sway, stand + (seat - stand) * down + (0.030 * jump - crouch * (1 - down) + 0.002 * breath) * k, R.hips.z + (-0.10 * Math.sin(Math.PI * Math.min(1, down)) - 0.475 * down ** 3 + 0.007 * rock) * k);
  const lean = key(t, [[0, 4], [1.8, 4], [2.1, -7], [2.6, 2], [3.9, 5], [4.5, 17], [5.9, 17], [6.4, 11], [7.3, 11], [7.5, 21], [8.2, 18], [9.1, 31], [10.4, 6]]), turn = key(t, [[0, 9], [1.8, 9], [2.1, 0], [6.0, 0], [6.4, -7], [7.3, -7], [7.5, 5], [8.2, 0]]) + 5 * no * (1 - ball);
  n('hips').quaternion.copy(E(lean * 0.45 - 20 * ball + 1.4 * rock, turn * 0.5, -2.5 * idle)); const bend = lean * 0.18 + 15 * ball + 0.3 * shake + 2 * rise * ball + 0.7 * giggle + 0.8 * rock; for (const b of ['spine', 'chest', 'upperChest']) n(b).quaternion.copy(E(bend + (b === 'chest' ? 0.9 * breath : 0), turn * 0.17, 1.4 * idle + sway * 40 + 1.2 * no * (1 - ball)));
  const nod = key(t, [[0, 13], [0.7, 14], [1.0, 5], [1.35, 6], [1.6, 14], [1.8, 14], [2.05, -9], [2.5, -2], [3.8, 6], [4.4, 25], [5.9, 24], [6.4, -7], [7.3, -8], [7.48, 28], [9.2, 14], [10.6, 38], [12.2, 38], [12.75, 13], [13.5, 11], [13.72, 40], [14.6, 38], [15.6, 7], [16.6, 6], [17.6, -13], [20, -11]]);
  const hy = key(t, [[0, 26], [0.75, 26], [1.0, 9], [1.35, 9], [1.6, 28], [1.85, 28], [2.05, 0], [6.0, 0], [6.4, 7], [7.3, 7], [7.5, -8], [8.4, 0], [15.0, 0], [15.6, -15], [16.3, -15], [16.8, 3], [20, 0]]) + 13 * no, hz = key(t, [[0, -8], [1.8, -8], [2.05, 0], [6.0, 0], [6.4, 9], [7.3, 9], [7.5, 0], [14.7, 0], [15.6, -6], [16.4, -6], [17.5, 12], [20, 11]]) + 1.5 * giggle;
  n('neck').quaternion.copy(E(nod * 0.45, hy * 0.4, hz * 0.4)); n('head').quaternion.copy(E(nod * 0.55 + shake * 0.4, hy * 0.6, hz * 0.6));
  const high = key(t, [[0, 3], [1.8, 3], [2.05, 17], [2.6, 9], [3.9, 9], [4.4, 14], [7.3, 12], [7.5, 19], [8.4, 9], [10.5, 5], [12.3, 5], [12.7, 10], [13.7, 13], [15, 6], [17.6, 8]]) + 2.2 * Math.abs(giggle) + 0.8 * breath * quick;
  for (const [s, f] of SIDES) n(`${s}Shoulder`).quaternion.copy(E(0, -4 * f * (hide(f) + hug1(f)), f * high));
  g.refresh();
  // One toe draws circles; later the knees knock and the toes wriggle.
  for (const [s, f] of SIDES) {
    const l = f > 0 ? 1 : 0, ring = l * span(t, 0, 0.35, 1.5, 1.85), a = time * 4.6, tip = 14 * Math.sin(Math.PI * Math.min(1, down)) * (1 - ball), tap = ball * Math.max(0, Math.sin(time * 5.2 + (l ? 0 : Math.PI))) * span(t, 14.9, 15.3, 16.6, 17.0), curl = ball * span(t, 10.6, 11, 12.1, 12.4) * Math.max(0, Math.sin(time * 9 + l * 2));
    const pitch = 30 * ring + tip + 24 * jump, y = R.leftFoot.y + (0.052 * ring + 0.030 * Math.sin(Math.PI * Math.min(1, down)) * (1 - ball) + 0.062 * jump) * k;
    g.foot(s, new V((0.090 - 0.016 * ball) * f * k + 0.018 * Math.cos(a) * ring, y, R.leftFoot.z + (0.012 * f * (1 - ball) + 0.02 * ball + 0.045 * ring + 0.016 * Math.sin(a) * ring) * k), new V(f * (0.07 - 0.045 * span(t, 4.1, 4.6, 8.2, 8.7)) * k, 0.55 * k + y, 1.2), E(pitch, f * (-9 * (1 - ball) - 9 * span(t, 4.1, 4.6, 8.2, 8.7)), 0));
    n(`${s}Toes`)?.quaternion.copy(E(-pitch * 0.8 - 20 * tap - 16 * curl, 0, 0));
  }
  g.refresh();
  const hq = g.turn('head'), X = new V(1, 0, 0).applyQuaternion(hq), Y = new V(0, 1, 0).applyQuaternion(hq), Z = new V(0, 0, 1).applyQuaternion(hq), s0 = R.leftHand.distanceTo(R.leftMiddleProximal) / 0.0865, H = rig.face, c = g.turn('spine'), cu = g.turn('upperChest');
  const mid = g.at('leftLowerLeg').add(g.at('rightLowerLeg')).multiplyScalar(0.5);
  for (const [s, f] of SIDES) {
    const hug = hug1(f);
    // Idle: one hand holds the other before the belly.
    const rub = Math.sin(time * 5.2) * 0.008, a = new V(f * 0.052 * k, (0.012 + f * 0.010 + rub * f) * k, (0.212 + (f > 0 ? 0.034 : 0)) * k).applyQuaternion(c).add(g.at('spine')), qa = palm(f, new V(-f * 0.80, -0.52, 0.18).applyQuaternion(c), new V(-f * 0.25, -0.1, -1).applyQuaternion(c));
    // Hands up with open fingers, palms out; they wave it off, one before the other.
    const w0 = Math.sin(time * 19 + (f > 0 ? 0 : 0.9)), flap = wave * w0, e = new V(f * (0.150 + 0.045 * flap) * k, (0.060 + 0.012 * wave * Math.cos(time * 19)) * k, (0.255 + (f > 0 ? 0.03 : 0) * wave) * k).applyQuaternion(cu).add(g.at('upperChest')), qe = palm(f, new V(-f * (0.10 - 0.42 * flap * f * f), 1, -0.05).applyQuaternion(cu), new V(-f * 0.10, 0.10, 1).applyQuaternion(cu));
    // The face in both hands: heels at the jaw, fingertips at the hairline.
    const own = f < 0 ? one : both, h0 = hide(f), lower = (0.016 * own + (f < 0 ? 0.004 : 0)) * k, u = Y.clone().addScaledVector(X, -f * (0.17 - 0.08 * own)).addScaledVector(Z, -0.12).normalize(), m = Z.clone().negate().addScaledVector(X, -f * 0.36).normalize(), b = g.at('head', f * (0.045 + 0.006 * own) * k, H.eye - 0.034 * k - lower, H.front + 0.010 * k).addScaledVector(u, -0.058 * s0), qb = palm(f, u, m);
    // Arms folded before the knees, the left one outside, each hand on the other sleeve.
    const w = mid.clone().add(new V(-f * 0.055 * k, (f > 0 ? -0.045 : -0.030) * k, (0.112 + (f > 0 ? 0.050 : 0)) * k)), qc = palm(f, new V(-f, f > 0 ? -0.10 : 0.06, -0.12), new V(0, -0.35, -1));
    const goal = a.clone().lerp(e, up).lerp(b, h0).lerp(w, hug), arc = Math.sin(Math.PI * hug) * 0.16 * k; goal.z += arc + 0.05 * k * Math.sin(Math.PI * h0) * (1 - hug); goal.x += f * arc * 0.7;
    const rot = qa.clone().slerp(qe, up).slerp(qb, h0).slerp(qc, hug), side = g.at(`${s}UpperArm`), hi = Math.max(up * 0.85, h0) * (1 - hug), pole = new V(side.x + f * (0.36 - 0.14 * hi + 0.24 * hug) * k, side.y - (0.10 + 0.40 * hi + 0.12 * hug) * k, side.z + (-0.34 * (1 - hi) * (1 - hug) + 0.24 * hi + 0.12 * hug) * k);
    g.hand(s, goal, pole, rot, 0.07);
    // Every finger by itself.
    FINGERS.forEach((name, i) => {
      const twist = Math.sin(time * 4.4 + i * 0.9 + (f > 0 ? 0 : 1.7)), tap = Math.max(0, Math.sin((time - i * 0.11) * 6.2)) * span(t, 15.0, 15.4, 16.5, 16.9) * (f > 0 ? 1 : 0), grip = 0.16 * span(t, 10.5, 11, 12.1, 12.5) + 0.18 * span(t, 13.55, 13.7, 14.4, 14.9);
      const rest = 0.36 + 0.14 * twist + 0.05 * i, open = 0.05 + 0.03 * i + 0.04 * Math.sin(time * 31 + i) * (1 - wave), face = 0.10 + 0.035 * i + 0.02 * twist - 0.04 * own + 0.10 * caught, knee = 0.24 + 0.05 * i - 0.20 * tap + grip + 0.015 * twist, z = ((rest * (1 - up) + open * up) * (1 - h0) + face * h0) * (1 - hug) + knee * hug;
      // To peek, first and second finger part from third and fourth.
      const gap = own * (f < 0 ? [-11, -7, 9, 12] : [-9, -5, 8, 11])[i], spread = ((0.25 * (1 - up) + 1.15 * up) * (1 - h0) + 0.12 * h0) * (1 - hug) + 0.25 * hug;
      ['Proximal', 'Intermediate', 'Distal'].forEach((j, o) => n(`${s}${name}${j}`)?.quaternion.copy(E(0, o ? 0 : f * (ASIDE[i] * spread + gap), -f * MOST[i][o] * z * (o === 2 ? 0.8 : 1))));
    });
    const free = (1 - h0) * (1 - up * (1 - hug)), th = [8 + 10 * free - 14 * h0 * (1 - hug) - 12 * up * (1 - h0), -10 - 8 * free, 10 + 12 * free + 6 * Math.sin(time * 4.4) * idle]; n(`${s}ThumbMetacarpal`)?.quaternion.copy(E(0, f * th[0], f * th[1])); n(`${s}ThumbProximal`)?.quaternion.copy(E(0, f * th[2], 0)); n(`${s}ThumbDistal`)?.quaternion.copy(E(0, f * (8 + th[2] * 0.6), 0));
  }
  g.refresh();
}

/** What the face does: expressions, where the eyes look (degrees), and what is drawn on it. */
export function shyFace(time, sits = true) {
  const t = clock(time, sits), wink = [0.55, 1.45, 6.95, 13.05, 15.45, 16.45, 17.3, 19.5].reduce((w, x) => Math.max(w, t > x && t < x + 0.18 ? Math.min(1, 1.6 * Math.sin(Math.PI * (t - x) / 0.18)) : 0), 0);
  const wince = Math.max(span(t, 4.0, 4.3, 5.9, 6.1), span(t, 7.36, 7.46, 8.6, 9.2), span(t, 13.52, 13.62, 14.3, 14.9)), left = span(t, 5.9, 6.05, 6.6, 6.85), shut = span(t, 8.8, 9.3, 12.3, 12.6), glee = span(t, 17.85, 18.05, 18.75, 19.05), fright = Math.max(span(t, 1.93, 2.02, 2.5, 2.9), 0.8 * span(t, 7.2, 7.28, 7.36, 7.44), 0.7 * span(t, 13.35, 13.42, 13.5, 13.6)), flutter = 1 + 0.25 * Math.sin(time * 17), closed = Math.max(wince, shut, glee);
  const soft = key(t, [[16.9, 0], [17.7, 1]]) * (1 - glee), bashful = Math.max(0.35 * span(t, 0.8, 1.0, 1.4, 1.6), span(t, 2.5, 2.9, 3.9, 4.1), span(t, 6.0, 6.3, 7.2, 7.3), key(t, [[12.3, 0], [12.7, 1], [16.9, 1], [17.6, 0.25]])) * (1 - closed) * (1 - fright) * (1 - 0.9 * wink);
  const jitter = (fright + 0.5 * span(t, 6.3, 6.5, 7.3, 7.4)) * Math.sin(time * 47) * 1.2;
  return {
    set: { startled: fright, wince, shy: bashful * (0.85 + 0.15 * flutter), blinkLeft: left * (1 - wince), blink: Math.min(1, Math.max(shut, wink * (1 - Math.max(closed, left)))), relaxed: 0.62 * soft * (1 - 0.9 * wink), happy: 0.9 * glee, sad: 0 },
    // Worried brows stay while she smiles.
    worry: 0.75 * Math.max(soft, glee), brows: 1 - span(t, 3.95, 4.15, 9.0, 9.6),
    yaw: key(t, [[0, 22], [0.8, 22], [0.95, -8], [1.35, -8], [1.55, 24], [1.85, 24], [2.0, 0], [2.7, 0], [2.9, 16], [3.3, 16], [3.45, -14], [3.9, -14], [4.2, 0], [6.3, 0], [6.5, 6], [6.9, -7], [7.2, -7], [12.6, 0], [13.2, 0], [15.3, 0], [15.6, 20], [16.3, 20], [16.6, -3], [20, 0]]) + jitter, pitch: key(t, [[0, 13], [0.8, 13], [0.95, 0], [1.35, 0], [1.55, 14], [1.85, 14], [2.0, 0], [12.6, -6], [15.3, -2], [15.6, 9], [16.3, 9], [16.6, -2], [17.6, 5], [20, 5]]) + jitter * 0.4,
    red: key(t, [[0, 0.22], [2.0, 0.25], [2.9, 0.8], [4.2, 1], [15, 1], [20, 0.85]]), wide: key(t, [[2.3, 0], [4.2, 1], [16, 1], [20, 0.6]]),
    tears: Math.max(0.7 * span(t, 6.0, 6.4, 8.5, 9), key(t, [[11.8, 0], [12.6, 1], [17.5, 1], [18.6, 0.75]])), sweat: key(t, [[2.4, 0], [2.7, 1], [4.2, 1], [4.5, 0]]), slide: key(t, [[2.7, 0], [4.4, 1]]), steam: Math.max(span(t, 4.4, 4.7, 5.8, 6.2), span(t, 10.8, 11.1, 12.0, 12.3)),
  };
}

/** What is drawn on and round the face: blood in the cheeks, brows over the fringe, tears, a drop of sweat, steam. */
export class Details {
  constructor(vrm, rig) {
    this.vrm = vrm; this.k = [-1, -1]; const mats = []; let mesh; this.brow = []; vrm.scene.traverse((o) => { if (!o.isSkinnedMesh) return; const n = [o.material].flat()[0].name; if (/^face/.test(n)) { mesh ??= o; for (const m of [o.material].flat()) if (!m.isOutline) mats.push(m); } if (/^brow/.test(n)) this.brow.push(o); });
    const g = mesh.geometry, v = new V(), inv = vrm.scene.matrixWorld.clone().invert(), P = [], tri = g.index.array, F = rig.face, near = 0.09 * F.k; this.size = F.k; vrm.scene.updateMatrixWorld(true);
    // Measured at rest, whatever the face does at the moment.
    const was = mesh.morphTargetInfluences?.slice(); mesh.morphTargetInfluences?.fill(0); const raw = vrm.humanoid.getRawBoneNode('head'), toHead = raw.matrixWorld.clone().invert(), base = rig.rest.head;
    for (let i = 0; i < g.attributes.position.count; i++) { v.fromBufferAttribute(g.attributes.position, i); P.push(v.clone().sub(base)); } was?.forEach((x, i) => { mesh.morphTargetInfluences[i] = x; });
    const at = (x, y) => { let best = null; for (let i = 0; i < tri.length; i += 3) { const [a, b, c] = [P[tri[i]], P[tri[i + 1]], P[tri[i + 2]]]; const d = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y); if (Math.abs(d) < 1e-12) continue; const w1 = ((x - a.x) * (c.y - a.y) - (c.x - a.x) * (y - a.y)) / d, w2 = ((b.x - a.x) * (y - a.y) - (x - a.x) * (b.y - a.y)) / d, w0 = 1 - w1 - w2; if (Math.min(w0, w1, w2) < -1e-4) continue; const z = w0 * a.z + w1 * b.z + w2 * c.z; if (!best || z > best.z) { const U = g.attributes.uv, f = (n) => w0 * U[n](tri[i]) + w1 * U[n](tri[i + 1]) + w2 * U[n](tri[i + 2]); best = { z, u: f('getX'), v: f('getY') }; } } return best; };
    const cx = 0.050 * F.k, cy = F.eye - 0.033 * F.k, spot = (x, y, wx, wy) => { const c = at(x, y), r = at(x + 0.012 * F.k, y), u = at(x, y + 0.006 * F.k); return c && r && u ? { c, rx: [(r.u - c.u) * wx / 12, (r.v - c.v) * wx / 12], ry: [(u.u - c.u) * wy / 6, (u.v - c.v) * wy / 6] } : null; };
    this.cheeks = [1, -1].map((s) => spot(s * cx, cy, 27, 15)).filter(Boolean); this.bridge = [spot(0, F.eye - 0.026 * F.k, 60, 17)].filter(Boolean);
    const m = mats[0].map; this.img = m?.image;
    if (this.img) {
      this.cv = Object.assign(document.createElement('canvas'), { width: this.img.width, height: this.img.height }); this.tex = new THREE.CanvasTexture(this.cv); this.tex.flipY = m.flipY; this.tex.colorSpace = m.colorSpace; this.tex.wrapS = m.wrapS; this.tex.wrapT = m.wrapT;
      for (const x of mats) { for (const k of Object.keys(x)) if (x[k] === m) x[k] = this.tex; for (const u of Object.values(x.uniforms ?? {})) if (u?.value === m) u.value = this.tex; }
    }
    // Drops lie on the face and go with the head.
    this.group = new THREE.Group(); raw.add(this.group); const face = new Q(); raw.getWorldQuaternion(face).invert().multiply(vrm.scene.getWorldQuaternion(new Q())); this.group.quaternion.copy(face);
    const drop = (r) => { const pts = []; for (let i = 0; i <= 14; i++) { const a = Math.PI * i / 14; pts.push(new THREE.Vector2(r * Math.sin(a) * (1 - 0.55 * (i / 14) ** 2), -r * Math.cos(a) * (i > 7 ? 1.7 : 1))); } const o = new THREE.Group(), geo = new THREE.LatheGeometry(pts, 16), rim = new THREE.Mesh(geo, new THREE.MeshBasicMaterial({ color: 0x6fa9d8, side: THREE.BackSide })), body = new THREE.Mesh(geo, new THREE.MeshBasicMaterial({ color: 0xd6efff })), light = new THREE.Mesh(new THREE.SphereGeometry(r * 0.32, 10, 8), new THREE.MeshBasicMaterial({ color: 0xffffff })); rim.scale.setScalar(1.17); light.position.set(-r * 0.28, r * 0.15, r * 0.82); o.add(rim, body, light); o.visible = false; this.group.add(o); return o; };
    this.spots = [1, -1].map((s) => { const x = s * 0.052 * F.k, y = F.eye - 0.019 * F.k; return [x, y, at(x, y)?.z ?? near]; }); this.tears = this.spots.map(() => drop(0.0044 * F.k));
    this.path = [0, 1].map((i) => { const x = (0.066 + 0.002 * i) * F.k, y = F.eye + (0.030 - 0.052 * i) * F.k; return [x, y, at(x, y)?.z ?? near * 0.6]; }); this.sweat = drop(0.0060 * F.k);
    // Puffs of steam, as drawn as the rest of her.
    const c = Object.assign(document.createElement('canvas'), { width: 128, height: 128 }), q = c.getContext('2d'); for (const [col, grow] of [['#9fb0cc', 5], ['#ffffff', 0]]) { q.fillStyle = col; for (const [x, y, r] of [[44, 72, 24], [70, 54, 28], [90, 76, 21], [64, 82, 24]]) { q.beginPath(); q.arc(x, y, r + grow, 0, 7); q.fill(); } }
    const puff = new THREE.CanvasTexture(c); puff.colorSpace = THREE.SRGBColorSpace; this.puffs = Array.from({ length: 6 }, () => { const o = new THREE.Sprite(new THREE.SpriteMaterial({ map: puff, transparent: true, depthWrite: false })); o.visible = false; vrm.scene.add(o); return o; }); this.top = F.eye + 0.13 * F.k; this.draw({ red: 0, wide: 0, tears: 0, sweat: 0, slide: 0, steam: 0, worry: 0, brows: 0 }, 0);
  }
  /** After vrm.update; `far` is the way from the camera to the head. */
  draw(f, time, far = 5) {
    this.blood(f.red, f.wide);
    // Brows are seen through a fringe, dark enough to be read there, unless a hand lies on it.
    for (const o of this.brow) { for (const m of [o.material].flat()) { m.polygonOffset = f.brows > 0; m.polygonOffsetFactor = 0; m.polygonOffsetUnits = -f.brows * 0.10 * 0.05 / (far * far) * 2 ** 24; if (m.color?.isColor) { m.userData.own ??= m.color.clone(); m.color.copy(m.userData.own).multiplyScalar(1 - 0.72 * f.brows); } if (m.shadeColorFactor) { m.userData.shade ??= m.shadeColorFactor.clone(); m.shadeColorFactor.copy(m.userData.shade).multiplyScalar(1 - 0.72 * f.brows); } } const i = o.morphTargetDictionary?.shy; if (i !== undefined && f.worry) o.morphTargetInfluences[i] = Math.max(o.morphTargetInfluences[i], f.worry); }
    this.tears.forEach((o, i) => { const [x, y, z] = this.spots[i], s = f.tears * (1 + 0.10 * Math.sin(time * 9 + i * 2)); o.visible = s > 0.05; o.scale.set(s, s, s * 0.6); o.position.set(x, y, z + 0.0015 * this.size); });
    const [a, b] = this.path; this.sweat.visible = f.sweat > 0.05; this.sweat.scale.set(f.sweat, f.sweat, f.sweat * 0.6); this.sweat.position.set(...a.map((x, i) => x + (b[i] - x) * f.slide)); this.sweat.position.z += 0.002 * this.size;
    const head = f.steam > 0.02 && this.vrm.humanoid.getRawBoneNode('head').getWorldPosition(new V()); this.puffs.forEach((o, i) => { const u = (time * 0.85 + i / 6) % 1, k = this.size; o.visible = Boolean(head) && u > 0.03; if (!o.visible) return; const s = i % 2 ? 1 : -1; this.vrm.scene.worldToLocal(o.position.set(head.x + s * (0.055 + 0.075 * u + 0.012 * i) * k, head.y + (this.top * 0.85 + 0.16 * u) * k, head.z + 0.02 * k)); o.scale.setScalar((0.028 + 0.050 * u) * k); o.material.opacity = f.steam * Math.min(1, u * 6) * (1 - u) ** 0.7; });
  }
  blood(k, wide) {
    if (!this.cv || Math.abs(k - this.k[0]) + Math.abs(wide - this.k[1]) < 0.03) return; this.k = [k, wide]; const c = this.cv.getContext('2d'), W = this.cv.width, H = this.cv.height; c.setTransform(1, 0, 0, 1, 0, 0); c.globalAlpha = 1; c.drawImage(this.img, 0, 0);
    const cloud = (s, a) => { c.setTransform(s.rx[0] * W, s.rx[1] * H, s.ry[0] * W, s.ry[1] * H, s.c.u * W, s.c.v * H); const g = c.createRadialGradient(0, 0, 0, 0, 0, 1); g.addColorStop(0, `rgba(238,88,96,${0.50 * a})`); g.addColorStop(0.55, `rgba(240,100,104,${0.28 * a})`); g.addColorStop(1, 'rgba(242,114,114,0)'); c.fillStyle = g; c.beginPath(); c.arc(0, 0, 1, 0, 7); c.fill(); };
    // First the cheeks, then right across the nose.
    for (const s of this.bridge) cloud(s, 0.62 * k * wide); for (const s of this.cheeks) { cloud(s, k); c.globalAlpha = 0.55 * k; c.strokeStyle = 'rgb(214,70,80)'; c.lineWidth = 0.055; c.lineCap = 'round'; for (const x of [-0.34, 0, 0.34]) { c.beginPath(); c.moveTo(x - 0.09, -0.32); c.lineTo(x + 0.09, 0.32); c.stroke(); } c.globalAlpha = 1; }
    this.tex.needsUpdate = true;
  }
  /** Nothing of it is seen. */
  clear() { this.draw({ red: 0, wide: 0, tears: 0, sweat: 0, slide: 0, steam: 0, worry: 0, brows: 0 }, 0); }
}
/** Where eyes and front of the face lie, from the bone of the head. */
export function facing(vrm, rig, solid) {
  const k = (rig.leg[0] + rig.leg[1]) / 0.82, e = rig.rest.leftEye ?? rig.rest.head.clone().add(new V(0.03, 0.06, 0.06)); rig.face = { eye: e.y - rig.rest.head.y, front: solid.head.c.z + solid.head.map[Math.round(solid.head.HU / 2)][0], k };
  // Who wears a skirt, or nothing over the legs, stays on her feet with her face hidden.
  const worn = []; vrm.scene.traverse((o) => { if (o.isMesh) worn.push([o.material].flat()[0].name); }); rig.sits = worn.some((n) => n.startsWith('trousers')) && !worn.some((n) => /skirt/.test(n)); return rig;
}
