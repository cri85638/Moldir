// Embarrassed: she stands shyly, is startled out of her skin, waves it off, drops into a squat and hides her face for a
// moment, peeks between her fingers, sulks with full cheeks, gets up and laughs it away. shy(vrm, rig, time) sets a
// moment; it goes round and round. `rig` comes from facing(vrm, new Rig(vrm), solid). Nothing is set directly: every
// part follows what is asked of it like a weight on a spring, so that it starts and ends softly and overshoots a little.
import * as THREE from 'three';
import { FINGERS } from './solid.js';

const V = THREE.Vector3, Q = THREE.Quaternion, rad = Math.PI / 180, TAU = 2 * Math.PI, E = (x, y, z) => new Q().setFromEuler(new THREE.Euler(x * rad, y * rad, z * rad, 'YXZ')), SIDES = [['left', 1], ['right', -1]];
export const SHY = 17;
const clock = (time) => ((time % SHY) + SHY) % SHY;
/** A value through [time, value] pairs, eased, flat where it rests. */
const key = (t, k) => { if (t <= k[0][0]) return k[0][1]; for (let i = 1; i < k.length; i++) if (t < k[i][0]) { let u = (t - k[i - 1][0]) / (k[i][0] - k[i - 1][0]); u = u * u * u * (u * (6 * u - 15) + 10); return k[i - 1][1] + (k[i][1] - k[i - 1][1]) * u; } return k[k.length - 1][1]; };
/** From 0 to 1 at a, back at b. */
const span = (t, a, a1, b, b1) => key(t, [[a, 0], [a1, 1], [b, 1], [b1, 0]]);
const wave = (time, hz, off = 0) => Math.sin(TAU * hz * time + off);

/** Weights on springs. to(name, goal, f, z, r): `f` how quick in turns a second, `z` below 1 swings past the goal,
 *  `r` how eagerly it starts. */
class Flow {
  constructor() { this.s = new Map(); this.at = null; this.dt = 0; }
  tick(time) { const d = this.at === null ? -1 : time - this.at; this.at = time; if (d < 0 || d > 0.4) { this.s.clear(); this.dt = 0; } else this.dt = Math.min(d, 1 / 20); }
  to(name, x, f = 2, z = 0.8, r = 0) {
    let s = this.s.get(name); if (!s) { this.s.set(name, s = { y: x, v: 0, x }); return x; } if (!this.dt) return s.y;
    const n = Math.ceil(this.dt / (1 / 120)), h = this.dt / n, k1 = z / (Math.PI * f), k2 = Math.max(1 / (TAU * f) ** 2, h * h / 2 + h * k1 / 2, h * k1), k3 = r * z / (TAU * f), dx = (x - s.x) / this.dt; s.x = x;
    for (let i = 0; i < n; i++) { s.y += h * s.v; s.v += h * (x + k3 * dx - s.y - k1 * s.v) / k2; } return s.y;
  }
}

const MOST = [[70, 75, 40], [70, 79, 33], [75, 96, 28], [85, 98, 36]], ASIDE = [-7, 0, 6, 12];
/** A hand with its fingers along `u` and its palm towards `n`. */
function palm(f, u, n) { const x = u.clone().normalize().multiplyScalar(f), y = n.clone().negate(); y.addScaledVector(x, -y.dot(x)).normalize(); return new Q().setFromRotationMatrix(new THREE.Matrix4().makeBasis(x, y, x.clone().cross(y))); }

export function shy(vrm, rig, time) {
  const t = clock(time), g = rig, R = g.rest, k = (g.leg[0] + g.leg[1]) / 0.82, n = (b) => g.n(b), flow = rig.flow ??= new Flow(), to = (a, x, f, z, r) => flow.to(a, x, f, z, r); flow.tick(time);
  vrm.humanoid.resetNormalizedPose(); vrm.scene.position.set(0, 0, 0); vrm.scene.rotation.y = 0; rig.rests = false;
  // What happens when.
  const sits = rig.sits ? 1 : 0, dip = span(t, 1.72, 1.92, 1.96, 2.08), jump = to('jump', span(t, 1.98, 2.10, 2.16, 2.36), 5, 0.7), land = span(t, 2.34, 2.48, 2.52, 2.9), stretch = span(t, 3.95, 4.2, 4.25, 4.5);
  const down = sits * to('down', key(t, [[4.2, 0], [5.0, 1], [10.9, 1], [12.1, 0]]), 2.0, 0.62), hidden = span(t, 4.4, 5.2, 7.7, 8.1), fluster = to('fluster', span(t, 3.0, 3.35, 3.85, 4.25), 3, 0.9), laugh = to('laugh', span(t, 13.1, 13.4, 14.6, 15.0), 3, 0.9), low = Math.max(0, Math.min(1, down));
  const giggle = wave(time, 3.1) * laugh, wiggle = wave(time, 0.8) * to('wiggle', span(t, 5.3, 5.8, 7.4, 7.9), 1.5, 1), slow = wave(time, 0.36), breath = wave(time, 0.33 + 0), no = wave(time, 1.7) * fluster;
  // The weight wanders from one leg to the other; down is over the balls of the feet.
  const side = to('side', (0.020 * slow * (1 - fluster) - 0.018 * span(t, 12.3, 13.2, 15.6, 16.6)) * (1 - low) + 0.024 * wiggle + 0.012 * no, 1.6, 0.8) * k, stand = R.hips.y - 0.016 * k, squat = R.hips.y - R.leftUpperLeg.y + 0.325 * k;
  const y = stand + (squat - stand) * down + (0.060 * jump - 0.050 * to('dip', dip, 4, 0.8) - 0.045 * to('land', land, 3, 0.5) + 0.018 * to('stretch', stretch, 3, 0.8) + 0.004 * breath + 0.008 * giggle) * k;
  n('hips').position.set(R.hips.x + side, y, R.hips.z + (-0.030 * low - 0.095 * Math.sin(Math.PI * low)) * k);
  const lean = to('lean', key(t, [[0, 4], [1.7, 5], [2.05, -11], [2.9, -7], [3.4, 4], [4.2, 2], [5.0, 19], [7.7, 18], [8.2, 11], [10.6, 11], [11.2, 27], [12.2, 4], [13.2, -3], [14.8, 2], [17, 4]]), 1.9, 0.72) * (sits ? 1 : 0.5), turn = to('turn', key(t, [[0, 9], [1.7, 9], [2.0, 0], [8.9, 0], [9.5, -9], [10.5, -9], [11.2, 0], [12.6, 7], [15, 7], [16.6, 9]]), 1.5, 0.75) + 6 * no;
  const roll = to('roll', -2.5 * slow * (1 - low) + 4 * wiggle, 1.4, 0.8);
  n('hips').quaternion.copy(E(lean * 0.30, turn * 0.45, roll));
  // The bend runs up the back: every joint follows the one below a little later.
  const up = ['spine', 'chest', 'upperChest']; up.forEach((b, i) => n(b).quaternion.copy(E(to(b + 'x', lean * [0.20, 0.25, 0.25][i], 2.6 - 0.4 * i, 0.7) + (i === 1 ? 1.1 * breath : 0) + 0.8 * giggle, to(b + 'y', turn * 0.18, 2.2 - 0.3 * i, 0.7), to(b + 'z', -roll * 0.45, 2.2 - 0.3 * i, 0.7))));
  // The head looks where it looks, whatever the back does.
  const pitch = to('pitch', key(t, [[0, 13], [0.95, 14], [1.25, 5], [1.55, 6], [1.8, 11], [2.05, -9], [2.9, -5], [3.4, 5], [4.2, 2], [5.0, 47], [7.7, 45], [8.2, -3], [8.9, 2], [9.5, 6], [10.5, 7], [11.4, 22], [12.4, 6], [13.2, -5], [14.6, -3], [15.4, 5], [17, 13]]), 2.1, 0.62), nod = Math.max(-42, Math.min(38, pitch - lean)) + 1.8 * giggle;
  const hy = to('yaw', key(t, [[0, 24], [0.95, 24], [1.3, 6], [1.55, 6], [1.85, 15], [2.05, 0], [8.2, 0], [8.9, 0], [9.5, -30], [10.5, -30], [11.3, -4], [12.6, -9], [15.2, -8], [16.6, 24]]), 1.9, 0.66) + 15 * no, hz = to('tilt', key(t, [[0, -8], [1.7, -8], [2.05, 0], [7.8, 0], [8.3, 8], [8.9, 8], [9.5, -6], [10.5, -6], [11.4, 0], [12.8, -11], [15, -10], [16.6, -8]]), 1.6, 0.6) + 5 * wave(time, 0.8, -0.7) * Math.abs(wiggle > 0 || wiggle < 0 ? to('wig', hidden, 2, 1) : 0) + 2 * giggle;
  n('neck').quaternion.copy(E(nod * 0.45, hy * 0.4, hz * 0.4)); n('head').quaternion.copy(E(nod * 0.55, hy * 0.6, hz * 0.6));
  const high = to('high', key(t, [[0, 3], [1.75, 2], [2.05, 23], [2.8, 19], [3.4, 11], [4.3, 9], [5.0, 12], [7.8, 12], [8.3, 15], [9.4, 10], [11, 8], [12.2, 3], [12.9, 9], [15, 8], [16.6, 3]]), 2.6, 0.55) + 3 * giggle + 1.2 * breath;
  for (const [s, f] of SIDES) n(`${s}Shoulder`).quaternion.copy(E(0, -4 * f * hidden, f * high));
  g.refresh();
  // The balls of the feet stay where they are; only the heels come up.
  for (const [s, f] of SIDES) {
    const l = f > 0 ? 1 : 0, heel = to(s + 'heel', 34 * low + 26 * span(t, 1.96, 2.1, 2.18, 2.4) + 16 * stretch * sits + (l ? 20 * span(t, 0.2, 0.9, 1.3, 1.8) + 24 * span(t, 12.8, 13.4, 15.2, 15.9) : 0), 2.8, 0.75), T = R[s + 'Toes'] ?? new V(R[s + 'Foot'].x, 0.02, R[s + 'Foot'].z + 0.10), A = R[s + 'Foot'], in_ = to(s + 'in', 10 - 4 * low + 6 * fluster, 2, 0.8), q = E(heel, -f * in_, 0), x = to(s + 'x', (0.088 - 0.004 * low) * k, 2, 1);
    const at = new V(f * x, T.y + 0.055 * jump * k, T.z + 0.008 * f * k).add(new V(0, A.y - T.y, A.z - T.z).applyQuaternion(q)); g.foot(s, at, new V(f * (0.078 + 0.012 * low - 0.03 * hidden) * k + side * 0.6, 0.55 * k, 1.4), q); n(`${s}Toes`)?.quaternion.copy(E(-heel, 0, 0));
  }
  g.refresh();
  const hq = g.turn('head'), X = new V(1, 0, 0).applyQuaternion(hq), Y = new V(0, 1, 0).applyQuaternion(hq), Z = new V(0, 0, 1).applyQuaternion(hq), s0 = R.leftHand.distanceTo(R.leftMiddleProximal) / 0.0865, H = rig.face, c = g.turn('spine'), cu = g.turn('upperChest');
  for (const [s, f] of SIDES) {
    const late = f > 0 ? 0 : 0.07, u = t - late, go = (name, a, b, hz = 2.4, z = 0.74) => to(s + name, key(u, [[a, 0], [b, 1]]), hz, z), step = (name, a, b, c, d, hz = 2.4, z = 0.74) => to(s + name, span(u, a, b, c, d), hz, z);
    const shot = step('shot', 1.94, 2.16, 4.7, 4.71, 3.0, 0.58), face = step('face', 4.0, 4.65, 9.9, 9.91), cheek = step('cheek', 8.75, 9.35, 12.5, 12.51), merry = step('merry', 11.2, 12.6, 15.2, 16.4, 1.8, 0.85), off = 1 - Math.max(0, Math.min(1, key(u, [[1.96, 0], [2.0, 1], [11.3, 1], [11.31, 1], [15.2, 1], [16.4, 0]])));
    // Shy: one hand in the other before the belly.
    const rub = wave(time, 0.9) * 0.008, a = new V(f * 0.046 * k, (-0.068 + f * 0.006 + rub * f) * k, (0.232 + (f > 0 ? 0.040 : 0)) * k).applyQuaternion(c).add(g.at('spine')), qa = palm(f, new V(-f * 0.78, -0.60, 0.12).applyQuaternion(c), new V(-f * 0.20, 0.05, -1).applyQuaternion(c));
    // Startled: hands fly up beside the head; then they wave it off.
    const flap = wave(time, 1.7, f > 0 ? 0 : 0.7) * fluster, e = new V(f * (0.235 - 0.075 * fluster + 0.060 * flap) * k, (0.135 - 0.070 * fluster + 0.016 * wave(time, 3.4) * fluster) * k, (0.150 + (0.115 + (f > 0 ? 0.03 : 0)) * fluster) * k).applyQuaternion(cu).add(g.at('upperChest')), qe = palm(f, new V(f * (0.20 - 0.30 * fluster) + 0.45 * flap, 1, -0.10).applyQuaternion(cu), new V(-f * 0.15, 0.08, 1).applyQuaternion(cu));
    // Hiding: heels of the hands at the jaw, fingertips at the hairline. To peek the fingers part.
    const part = step('part', 7.75 + (f > 0 ? 0.25 : 0), 8.15 + (f > 0 ? 0.25 : 0), 9.0, 9.4, 3, 0.6), lower = 0.036 * part * k, ub = Y.clone().addScaledVector(X, -f * (0.17 - 0.12 * part)).addScaledVector(Z, -0.12).normalize(), mb = Z.clone().negate().addScaledVector(X, -f * 0.36).normalize(), b = g.at('head', f * (0.045 + 0.018 * part) * k, H.eye - 0.034 * k - lower, H.front + 0.010 * k).addScaledVector(ub, -0.058 * s0), qb = palm(f, ub, mb);
    // Sulking: the cheeks in both hands.
    const uc = Y.clone().multiplyScalar(0.92).addScaledVector(X, f * 0.20).addScaledVector(Z, -0.30).normalize(), w = g.at('head', f * 0.088 * k, H.eye - 0.066 * k, H.front - 0.052 * k).addScaledVector(uc, -0.045 * s0), qc = palm(f, uc, X.clone().multiplyScalar(-f * 0.90).addScaledVector(Z, -0.42));
    // Laughing it away: one finger scratches the cheek, the other hand lies on the chest.
    const itch = wave(time, 2.3) * 0.010 * k; let m, qm; if (f < 0) { const um = Y.clone().multiplyScalar(0.70).addScaledVector(X, 0.62).addScaledVector(Z, -0.24).normalize(); m = g.at('head', -0.050 * k, H.eye - 0.034 * k + itch, H.front - 0.006 * k).addScaledVector(um, -0.182 * s0); qm = palm(f, um, X.clone().multiplyScalar(0.55).addScaledVector(Z, -0.80)); } else { m = new V(0.062 * k, (-0.025 + 0.006 * giggle) * k, 0.205 * k).applyQuaternion(cu).add(g.at('upperChest')); qm = palm(f, new V(-0.86, 0.42, 0.02).applyQuaternion(cu), new V(-0.05, 0, -1).applyQuaternion(cu)); }
    // One pose runs into the next; on the way the hands swing out a little.
    const parts = [[shot, e, qe], [face, b, qb], [cheek, w, qc], [merry, m, qm]], goal = a.clone(), rot = qa.clone(), last = to(s + 'last', key(u, [[15.1, 0], [16.3, 1]]) * (t > 12 ? 1 : 0), 2.2, 0.8);
    for (const [q, at, tw] of parts) { goal.lerp(at, q); rot.slerp(tw, Math.max(0, Math.min(1, q))); } goal.lerp(a, last); rot.slerp(qa, Math.max(0, Math.min(1, last)));
    const arc = Math.sin(Math.PI * Math.min(1, Math.max(0, face))) * (1 - cheek) + Math.sin(Math.PI * Math.min(1, Math.max(0, merry))) * 0.8; goal.addScaledVector(new V(0, 0, 1).applyQuaternion(cu), 0.05 * k * arc); goal.x += f * 0.035 * k * arc;
    const hi = Math.max(0, Math.min(1, Math.max(shot, face, cheek, f < 0 ? merry : 0) * (1 - last))), sh = g.at(`${s}UpperArm`), pole = new V(sh.x + f * (0.34 - 0.06 * hi + 0.22 * shot * (1 - face) + 0.10 * low) * k, sh.y - (0.10 + 0.42 * hi - 0.26 * low) * k, sh.z + (-0.30 * (1 - hi) + 0.20 * hi - 0.18 * shot * (1 - face) + 0.12 * low) * k);
    g.hand(s, goal, pole, rot, 0.07);
    // Every finger by itself, one after the other.
    const mix = (x) => { let r = x[0]; [shot, face, cheek, merry, last].forEach((q, i) => { r += (x[(i + 1) % 5] - r) * Math.max(0, Math.min(1, q)); }); return r; };
    FINGERS.forEach((name, i) => {
      const twist = wave(time, 0.7, i * 0.9 + (f > 0 ? 0 : 1.7)), curl = to(s + name, mix([0.36 + 0.10 * twist + 0.05 * i, -0.06 + 0.03 * i, 0.10 + 0.035 * i, 0.14 + 0.04 * i, f < 0 ? (i ? 0.70 + 0.06 * i : 0.10 + 0.08 * wave(time, 2.3)) : 0.16 + 0.03 * i]), 3.6 - 0.45 * i, 0.62);
      const gap = part * [-15, -10, 13, 18][i], spread = to(s + name + 'a', mix([0.25, 1.75, 0.12, 0.35, f < 0 ? 0.1 : 0.45]), 3, 0.7);
      ['Proximal', 'Intermediate', 'Distal'].forEach((j, o) => n(`${s}${name}${j}`)?.quaternion.copy(E(0, o ? 0 : f * (ASIDE[i] * spread + gap), -f * MOST[i][o] * curl * (o === 2 ? 0.8 : 1))));
    });
    const th = [0, 1, 2].map((o) => to(s + 'thumb' + o, mix([[18, -18, 22], [-14, -8, 2], [-6, -10, 10], [-4, -10, 8], f < 0 ? [22, -10, 40] : [0, -10, 12]].map((x) => x[o])), 3, 0.7)); n(`${s}ThumbMetacarpal`)?.quaternion.copy(E(0, f * th[0], f * th[1])); n(`${s}ThumbProximal`)?.quaternion.copy(E(0, f * th[2], 0)); n(`${s}ThumbDistal`)?.quaternion.copy(E(0, f * (8 + th[2] * 0.6), 0));
  }
  g.refresh();
  // The head is soft: it stretches when she starts and is squashed when she lands.
  const soft = to('soft', 0.115 * span(t, 1.98, 2.06, 2.2, 2.34) - 0.07 * span(t, 1.74, 1.9, 1.96, 2.04) - 0.08 * span(t, 2.4, 2.48, 2.52, 2.66) - 0.10 * sits * span(t, 4.72, 4.86, 4.92, 5.1) + 0.06 * span(t, 8.0, 8.1, 8.2, 8.35) - 0.04 * span(t, 9.3, 9.5, 10.5, 10.8) + 0.03 * span(t, 11.7, 11.9, 12.0, 12.3) + 0.022 * giggle, 4.2, 0.26); rig.soft = soft;
  vrm.humanoid.getRawBoneNode('head').scale.set(1 - 0.5 * soft, 1 + soft, 1 - 0.5 * soft);
}

/** What the face does: expressions, where the eyes look (degrees), and what is drawn on it. Call it after shy(). */
export function shyFace(time, rig) {
  const t = clock(time), flow = rig.flow ??= new Flow(), to = (a, x, f, z) => flow.to('f' + a, x, f, z), blink = [0.75, 1.62, 8.62, 10.05, 12.15, 15.35, 16.4].reduce((w, x) => Math.max(w, t > x && t < x + 0.20 ? Math.min(1, 1.6 * Math.sin(Math.PI * (t - x) / 0.20)) : 0), 0);
  const babble = Math.abs(wave(time, 1.7, 0.6)), wince = to('wince', span(t, 3.75, 4.15, 7.55, 7.9), 5, 0.95), glee = to('glee', span(t, 13.05, 13.3, 14.7, 15.0), 5, 0.95), shut = Math.min(1, wince + glee), open = 1 - shut;
  const shock = Math.max(0, to('shock', span(t, 1.98, 2.06, 2.95, 3.3), 5.5, 0.38)), bashful = to('shy', Math.max(0.30 * span(t, 0.95, 1.25, 1.6, 1.85), span(t, 3.05, 3.35, 3.8, 4.1), 0.75 * span(t, 8.45, 8.7, 8.95, 9.2), 0.8 * span(t, 10.75, 11.1, 12.0, 12.6)), 4, 0.6), peek = Math.max(0, to('peek', 0.85 * span(t, 7.85, 7.98, 8.35, 8.65), 5, 0.45)), pout = Math.max(0, to('pout', span(t, 9.0, 9.3, 10.6, 10.95), 4.5, 0.36)), smile = to('smile', span(t, 12.2, 12.7, 15.6, 16.6), 3, 0.7), w = 1 - 0.92 * blink;
  const set = { shock: Math.min(1, shock) * open, startled: Math.min(1, peek) * open * w, wince: Math.min(1, wince), shy: Math.max(0, bashful) * open * w * (1 - Math.min(1, shock)), pout: Math.min(1, pout) * open * w, relaxed: 0.72 * smile * open * w, happy: glee, aa: 0.42 * babble * to('babble', span(t, 3.15, 3.4, 3.8, 4.0), 5, 0.9), blink: blink * open, sad: 0, blinkLeft: 0, blinkRight: 0 };
  return {
    set, more: { shock: Math.max(0, shock - 1) * open, pout: Math.max(0, pout - 1) * open * w, startled: Math.max(0, peek - 1) * open * w }, worry: 0.7 * Math.max(0, Math.max(smile, glee)), brows: to('brows', 1 - span(t, 4.15, 4.4, 7.9, 8.2), 5, 1),
    yaw: to('yaw', key(t, [[0, 20], [0.9, 20], [1.1, -4], [1.6, -4], [1.75, 18], [1.95, 0], [3.1, 0], [3.4, 0], [8.5, 0], [8.62, 13], [8.8, -13], [9.0, 0], [9.5, 24], [10.5, 24], [11.2, 0], [15.6, 0], [16.6, 20]]), 7, 0.9) - 9 * wave(time, 1.7) * to('sweep', span(t, 3.1, 3.4, 3.8, 4.1), 4, 0.9), pitch: to('pitch', key(t, [[0, 12], [0.9, 12], [1.1, 0], [1.6, 0], [1.75, 10], [1.95, 0], [8, -3], [9.4, -5], [11.4, 8], [12.4, 0], [16, 0], [17, 12]]), 6, 0.9),
    red: to('red', key(t, [[0, 0.25], [2.1, 0.25], [3.3, 1], [12, 1], [14.5, 0.8], [17, 0.25]]), 2, 1), wide: to('wide', key(t, [[2.3, 0], [3.4, 1], [11.5, 1], [15, 0.35], [17, 0]]), 2, 1), steam: Math.max(1.0 * span(t, 3.15, 3.3, 3.8, 4.1), 0.45 * span(t, 5.4, 5.9, 7.2, 7.6)), lines: Math.max(0, to('lines', span(t, 1.99, 2.05, 2.5, 2.7), 5, 0.4)), dt: flow.dt,
  };
}

/** What is drawn on and round the face: blood in the cheeks, brows over the fringe, steam, strokes of fright. */
const NONE = { red: 0, wide: 0, steam: 0, lines: 0, worry: 0, brows: 0 };
export class Details {
  constructor(vrm, rig) {
    this.vrm = vrm; this.k = [-1, -1]; this.last = 1; const mats = []; let mesh; this.brow = []; this.moving = []; vrm.scene.traverse((o) => { if (!o.isSkinnedMesh) return; if (o.morphTargetDictionary && o.morphTargetInfluences?.length) this.moving.push(o); const n = [o.material].flat()[0].name; if (/^face/.test(n)) { mesh ??= o; for (const m of [o.material].flat()) if (!m.isOutline) mats.push(m); } if (/^brow/.test(n)) this.brow.push(o); });
    const g = mesh.geometry, v = new V(), inv = vrm.scene.matrixWorld.clone().invert(), P = [], tri = g.index.array, F = rig.face, near = 0.09 * F.k; this.size = F.k; vrm.scene.updateMatrixWorld(true);
    // Measured at rest, whatever the face does at the moment.
    const was = mesh.morphTargetInfluences?.slice(); mesh.morphTargetInfluences?.fill(0); const raw = vrm.humanoid.getRawBoneNode('head'), toHead = raw.matrixWorld.clone().invert(), base = rig.rest.head;
    for (let i = 0; i < g.attributes.position.count; i++) { v.fromBufferAttribute(g.attributes.position, i); P.push(v.clone().sub(base)); } was?.forEach((x, i) => { mesh.morphTargetInfluences[i] = x; });
    const at = (x, y) => { let best = null; for (let i = 0; i < tri.length; i += 3) { const [a, b, c] = [P[tri[i]], P[tri[i + 1]], P[tri[i + 2]]]; const d = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y); if (Math.abs(d) < 1e-12) continue; const w1 = ((x - a.x) * (c.y - a.y) - (c.x - a.x) * (y - a.y)) / d, w2 = ((b.x - a.x) * (y - a.y) - (x - a.x) * (b.y - a.y)) / d, w0 = 1 - w1 - w2; if (Math.min(w0, w1, w2) < -1e-4) continue; const z = w0 * a.z + w1 * b.z + w2 * c.z; if (!best || z > best.z) { const U = g.attributes.uv, f = (n) => w0 * U[n](tri[i]) + w1 * U[n](tri[i + 1]) + w2 * U[n](tri[i + 2]); best = { z, u: f('getX'), v: f('getY') }; } } return best; };
    const cx = 0.050 * F.k, cy = F.eye - 0.033 * F.k, spot = (x, y, wx, wy) => { const c = at(x, y), r = at(x + 0.012 * F.k, y), u = at(x, y + 0.006 * F.k); return c && r && u ? { c, rx: [(r.u - c.u) * wx / 12, (r.v - c.v) * wx / 12], ry: [(u.u - c.u) * wy / 6, (u.v - c.v) * wy / 6] } : null; };
    this.cheeks = [1, -1].map((s) => spot(s * cx, cy, 27, 15)).filter(Boolean); this.bridge = [spot(0, F.eye - 0.026 * F.k, 60, 17)].filter(Boolean);
    this.mats = mats; this.take();
    // Puffs of steam, as drawn as the rest of her.
    const c = Object.assign(document.createElement('canvas'), { width: 128, height: 128 }), q = c.getContext('2d'); for (const [col, grow] of [['#9fb0cc', 5], ['#ffffff', 0]]) { q.fillStyle = col; for (const [x, y, r] of [[44, 72, 24], [70, 54, 28], [90, 76, 21], [64, 82, 24]]) { q.beginPath(); q.arc(x, y, r + grow, 0, 7); q.fill(); } }
    const puff = new THREE.CanvasTexture(c); puff.colorSpace = THREE.SRGBColorSpace; this.puffs = Array.from({ length: 14 }, () => { const o = new THREE.Sprite(new THREE.SpriteMaterial({ map: puff, transparent: true, depthWrite: false })); o.visible = false; o.userData = { v: new V(), age: 9, life: 1 }; vrm.scene.add(o); return o; }); this.due = 0; this.top = F.eye + 0.13 * F.k;
    // Strokes that fly off a head that starts.
    const lc = Object.assign(document.createElement('canvas'), { width: 32, height: 128 }), lq = lc.getContext('2d'); lq.fillStyle = '#3a3f58'; lq.beginPath(); lq.moveTo(16, 4); lq.quadraticCurveTo(27, 70, 16, 124); lq.quadraticCurveTo(5, 70, 16, 4); lq.fill(); const lt = new THREE.CanvasTexture(lc); lt.colorSpace = THREE.SRGBColorSpace;
    this.strokes = [-62, -38, -14, 14, 38, 62].map((d) => { const o = new THREE.Sprite(new THREE.SpriteMaterial({ map: lt, transparent: true, depthWrite: false, rotation: -d * rad })); o.visible = false; o.userData.d = d * rad; vrm.scene.add(o); return o; }); this.draw(NONE, 0);
  }
  /** Takes over the picture the face wears now, and puts one in its place that can be drawn on. */
  take() {
    const m = this.mats[0].map, i = m?.image; if (!i || m === this.tex) return; const sheet = () => Object.assign(document.createElement('canvas'), { width: i.width, height: i.height });
    // The page's own pictures are bare numbers.
    if (i.data) { this.img = sheet(); this.img.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(i.data.buffer, i.data.byteOffset, i.data.length), i.width, i.height), 0, 0); } else this.img = i;
    this.tex?.dispose(); this.cv = sheet(); this.k = [-1, -1]; const t = this.tex = new THREE.CanvasTexture(this.cv); t.flipY = m.flipY; t.colorSpace = m.colorSpace; t.wrapS = m.wrapS; t.wrapT = m.wrapT;
    for (const x of this.mats) { for (const k of Object.keys(x)) if (x[k] === m) x[k] = t; for (const u of Object.values(x.uniforms ?? {})) if (u?.value === m) u.value = t; }
  }
  /** After vrm.update; `far` is the way from the camera to the head. */
  draw(f, time, far = 5) {
    this.blood(f.red, f.wide); const u = this.size;
    // Brows are seen through a fringe, dark enough to be read there, unless a hand lies on it.
    for (const o of this.brow) { for (const m of [o.material].flat()) { m.polygonOffset = f.brows > 0.02; m.polygonOffsetFactor = 0; m.polygonOffsetUnits = -f.brows * 0.10 * 0.05 / (far * far) * 2 ** 24; if (m.color?.isColor) { m.userData.own ??= m.color.clone(); m.color.copy(m.userData.own).multiplyScalar(1 - 0.72 * f.brows); } if (m.shadeColorFactor) { m.userData.shade ??= m.shadeColorFactor.clone(); m.shadeColorFactor.copy(m.userData.shade).multiplyScalar(1 - 0.72 * f.brows); } } const i = o.morphTargetDictionary?.shy; if (i !== undefined && f.worry) o.morphTargetInfluences[i] = Math.max(o.morphTargetInfluences[i], f.worry); }
    // Faces that swing past their goal.
    for (const [n, k] of Object.entries(f.more ?? {})) if (k > 0) for (const o of this.moving) { const i = o.morphTargetDictionary[n]; if (i !== undefined) o.morphTargetInfluences[i] += k; }
    const head = this.vrm.scene.worldToLocal(this.vrm.humanoid.getRawBoneNode('head').getWorldPosition(new V())), dt = f.dt ?? 0;
    // Steam: puffs shoot out at the ears, are braked by the air and rise.
    this.due -= dt * f.steam * 13; if (f.steam > 0.05 && this.due < 0 && dt) { this.due += 1; const o = this.puffs.find((p) => p.userData.age >= p.userData.life); if (o) { const s = this.last = -(this.last ?? 1), r = (n) => { const x = Math.sin((time + n) * 91.7) * 43758.5; return x - Math.floor(x); }; o.position.set(head.x + s * 0.085 * u, head.y + (this.top * 0.62 + 0.02 * r(1)) * u, head.z + 0.01 * u); o.userData = { v: new V(s * (0.35 + 0.5 * r(2)) * (0.4 + 0.6 * f.steam), 0.30 + 0.35 * r(3), 0.10 * (r(4) - 0.5)).multiplyScalar(u), age: 0, life: 0.8 + 0.5 * r(5), big: 0.7 + 0.6 * r(6) }; } }
    for (const o of this.puffs) { const p = o.userData; if (p.age >= p.life) { o.visible = false; continue; } p.age += dt; p.v.multiplyScalar(Math.exp(-3.2 * dt)); p.v.y += 0.55 * u * dt; o.position.addScaledVector(p.v, dt); const q = p.age / p.life; o.visible = q < 1; o.scale.setScalar((0.030 + 0.062 * Math.sqrt(q)) * p.big * u); o.material.opacity = Math.min(1, q * 9) * (1 - q) ** 0.8; }
    for (const o of this.strokes) { const d = o.userData.d, r = (0.175 + 0.055 * f.lines) * u; o.visible = f.lines > 0.04; o.position.set(head.x + Math.sin(d) * r, head.y + this.top * 0.45 * u + Math.cos(d) * r * 1.08, head.z); o.scale.set(0.013 * u, 0.062 * u * f.lines, 1); o.material.opacity = Math.min(1, f.lines * 1.4); }
  }
  blood(k, wide) {
    if (!this.cv || Math.abs(k - this.k[0]) + Math.abs(wide - this.k[1]) < 0.03) return; this.k = [k, wide]; const c = this.cv.getContext('2d'), W = this.cv.width, H = this.cv.height; c.setTransform(1, 0, 0, 1, 0, 0); c.globalAlpha = 1; c.drawImage(this.img, 0, 0);
    const cloud = (s, a) => { c.setTransform(s.rx[0] * W, s.rx[1] * H, s.ry[0] * W, s.ry[1] * H, s.c.u * W, s.c.v * H); const g = c.createRadialGradient(0, 0, 0, 0, 0, 1); g.addColorStop(0, `rgba(238,88,96,${0.50 * a})`); g.addColorStop(0.55, `rgba(240,100,104,${0.28 * a})`); g.addColorStop(1, 'rgba(242,114,114,0)'); c.fillStyle = g; c.beginPath(); c.arc(0, 0, 1, 0, 7); c.fill(); };
    // First the cheeks, then right across the nose and up the whole face.
    for (const s of this.bridge) { cloud(s, 0.55 * k * wide); cloud({ c: s.c, rx: s.rx.map((x) => x * 1.7), ry: s.ry.map((x) => x * 3.4) }, 0.42 * k * wide * wide); } for (const s of this.cheeks) { cloud(s, k); c.globalAlpha = 0.55 * k; c.strokeStyle = 'rgb(214,70,80)'; c.lineWidth = 0.055; c.lineCap = 'round'; for (const x of [-0.34, 0, 0.34]) { c.beginPath(); c.moveTo(x - 0.09, -0.32); c.lineTo(x + 0.09, 0.32); c.stroke(); } c.globalAlpha = 1; }
    this.tex.needsUpdate = true;
  }
  /** Nothing of it is seen. */
  clear() { for (const o of this.puffs) o.userData.age = 9; this.draw(NONE, 0); this.vrm.humanoid.getRawBoneNode('head').scale.setScalar(1); }
}
/** Where eyes and front of the face lie, from the bone of the head. */
export function facing(vrm, rig, solid) {
  const k = (rig.leg[0] + rig.leg[1]) / 0.82, e = rig.rest.leftEye ?? rig.rest.head.clone().add(new V(0.03, 0.06, 0.06)); rig.face = { eye: e.y - rig.rest.head.y, front: solid.head.c.z + solid.head.map[Math.round(solid.head.HU / 2)][0], k };
  // Who wears a skirt, or nothing over the legs, stays on her feet with her face hidden.
  const worn = []; vrm.scene.traverse((o) => { if (o.isMesh) worn.push([o.material].flat()[0].name); }); rig.sits = worn.some((n) => n.startsWith('trousers')) && !worn.some((n) => /skirt/.test(n)); return rig;
}
