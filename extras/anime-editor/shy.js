// Embarrassed: she fidgets, is startled, hides her face in her hands and peeks between her fingers, goes down and curls
// up behind her knees; in the end her eyes come up over them. shy(vrm, rig, t) sets a moment; it ends in the last one.
// `rig` comes from facing(vrm, new Rig(vrm), solid).
import * as THREE from 'three';
import { FINGERS } from './solid.js';

const V = THREE.Vector3, Q = THREE.Quaternion, rad = Math.PI / 180, E = (x, y, z) => new Q().setFromEuler(new THREE.Euler(x * rad, y * rad, z * rad, 'YXZ'));
export const SHY = 15;
/** A value through [time, value] pairs, eased, flat where it rests. */
const key = (t, k) => { if (t <= k[0][0]) return k[0][1]; for (let i = 1; i < k.length; i++) if (t < k[i][0]) { let u = (t - k[i - 1][0]) / (k[i][0] - k[i - 1][0]); u = u * u * u * (u * (6 * u - 15) + 10); return k[i - 1][1] + (k[i][1] - k[i - 1][1]) * u; } return k[k.length - 1][1]; };
const MOST = [[70, 75, 40], [70, 79, 33], [75, 96, 28], [85, 98, 36]], ASIDE = [-7, 0, 6, 12];
/** A hand with its fingers along `u` and its palm towards `n`. */
function palm(f, u, n) { const x = u.clone().normalize().multiplyScalar(f), y = n.clone().negate(); y.addScaledVector(x, -y.dot(x)).normalize(); return new Q().setFromRotationMatrix(new THREE.Matrix4().makeBasis(x, y, x.clone().cross(y))); }

export function shy(vrm, rig, time) {
  const t = Math.min(rig.sits ? SHY : 6.2, Math.max(0, time)), g = rig, R = g.rest, L = g.leg[0] + g.leg[1], k = L / 0.82, n = (b) => g.n(b), breath = Math.sin(time * 2.1), shake = Math.sin(time * 34) * key(t, [[8.6, 0], [9.4, 1], [10.6, 1], [11.2, 0]]);
  vrm.humanoid.resetNormalizedPose(); vrm.scene.position.set(0, 0, 0); vrm.scene.rotation.y = 0;
  const down = key(t, [[6.3, 0], [7.4, 0.62], [8.3, 1]]), ball = key(t, [[7.3, 0], [8.7, 1]]), hide = key(t, [[2.0, 0], [2.55, 1], [6.35, 1], [7.4, 0]]), hug = key(t, [[6.35, 0], [7.7, 1]]), fidget = 1 - key(t, [[1.6, 0], [2.0, 1]]), start = key(t, [[1.45, 0], [1.65, 1], [2.3, 0.4], [6, 0.5], [8, 0.25]]), peek = key(t, [[4.0, 0], [4.45, 1], [5.3, 1], [5.6, 0]]), rise = key(t, [[11.0, 0], [12.0, 1], [15, 1]]);
  // Down: over the feet first, then back onto the floor.
  const sway = Math.sin(time * 1.3) * 0.012 * (1 - down) * k, stand = R.hips.y - 0.009 * k, seat = 0.040 * k, y = stand + (seat - stand) * down - 0.012 * key(t, [[1.45, 0], [1.6, 1], [2.0, 0]]), z = R.hips.z + (-0.10 * Math.sin(Math.PI * Math.min(1, down)) - 0.475 * down * down * down) * k;
  n('hips').position.set(R.hips.x + sway, y + 0.002 * breath, z);
  const lean = key(t, [[1.6, 4], [2.6, 12], [6.3, 16], [7.2, 44], [8.4, 6]]), turnY = key(t, [[0, 10], [1.4, 10], [1.8, 0], [2.6, 0], [3.2, -8], [4.0, -8], [4.6, 0], [6, 0]]);
  n('hips').quaternion.copy(E(lean * 0.45 - 20 * ball, turnY * 0.5, 0)); const bend = lean * 0.18 + 15 * ball + shake * 0.35 + 2 * rise; for (const b of ['spine', 'chest', 'upperChest']) n(b).quaternion.copy(E(bend + (b === 'chest' ? 0.7 * breath : 0), turnY * 0.17, sway * 60));
  const no = Math.sin((t - 2.8) * 8.5) * 9 * key(t, [[2.7, 0], [2.95, 1], [3.6, 1], [3.95, 0]]), look = key(t, [[11.8, 0], [12.4, -14], [13.1, -14], [13.6, 10], [14.3, 10], [14.8, 0]]);
  const nod = key(t, [[0, 12], [1.35, 13], [1.6, -5], [2.0, 4], [2.7, 24], [4.0, 22], [4.5, 8], [5.3, 8], [5.8, 24], [7.2, 24], [8.7, 44], [11.0, 44], [12.0, 9], [15, 7]]), hy = key(t, [[0, 24], [1.35, 24], [1.65, 0]]) + no + look, hz = key(t, [[0, -7], [1.4, -7], [1.7, 0], [4.0, 0], [4.5, 6], [5.3, 6], [5.8, 0], [11.4, 0], [12.2, 6], [15, 6]]);
  n('neck').quaternion.copy(E(nod * 0.45, hy * 0.4, hz * 0.4)); n('head').quaternion.copy(E(nod * 0.55 + shake * 0.4, hy * 0.6, hz * 0.6));
  for (const [s, f] of [['left', 1], ['right', -1]]) n(`${s}Shoulder`).quaternion.copy(E(0, -6 * f * (hide + hug) * 0.7, f * (11 * start + 5 * hide - 2)));
  g.refresh();
  // Feet a little pigeon-toed; the knees come together.
  for (const [s, f] of [['left', 1], ['right', -1]]) {
    const curl = key(t, [[0, 0], [0.6, 1], [1.0, 0], [1.3, 0]]) * (f > 0 ? 1 : 0), x = (0.090 - 0.016 * ball) * f * k, lift = 0.020 * curl, at = new V(x, R.leftFoot.y + lift, R.leftFoot.z + (0.012 * f * (1 - ball) + 0.02 * ball) * k), pitch = 16 * curl + 14 * Math.sin(Math.PI * Math.min(1, down)) * (1 - ball);
    at.y += 0.030 * Math.sin(Math.PI * Math.min(1, down)) * (1 - ball); g.foot(s, at, new V(f * 0.07 * k, 0.55 * k + at.y, 1.2), E(pitch, f * -9 * (1 - ball), 0));
  }
  const X = new V(1, 0, 0).applyQuaternion(g.turn('head')), Y = new V(0, 1, 0).applyQuaternion(g.turn('head')), Z = new V(0, 0, 1).applyQuaternion(g.turn('head')), s0 = R.leftHand.distanceTo(R.leftMiddleProximal) / 0.0865, H = rig.face;
  const mid = g.at('leftLowerLeg').add(g.at('rightLowerLeg')).multiplyScalar(0.5), ank = g.at('leftFoot').add(g.at('rightFoot')).multiplyScalar(0.5);
  const down1 = ank.clone().sub(mid).normalize(), front = new V(0, 0, 1).addScaledVector(down1, -down1.z).normalize(); // out of the shins
  for (const [s, f] of [['left', 1], ['right', -1]]) {
    // Idle: one hand holds the other before the belly.
    const c = g.turn('spine'), rub = Math.sin(time * 5.2) * 0.006, a = new V(f * 0.052 * k, (0.012 + f * 0.010 + rub * f) * k, (0.212 + (f > 0 ? 0.034 : 0)) * k).applyQuaternion(c).add(g.at('spine')), qa = palm(f, new V(-f * 0.80, -0.52, 0.18).applyQuaternion(c), new V(-f * 0.25, -0.1, -1).applyQuaternion(c));
    // The face in both hands: heels at the jaw, fingertips at the hairline.
    const lower = (0.020 * peek + (f < 0 ? 0.004 : 0)) * k, u = Y.clone().addScaledVector(X, -f * (0.17 - 0.08 * peek)).addScaledVector(Z, -0.12).normalize(), m = Z.clone().negate().addScaledVector(X, -f * 0.36).normalize(), cheek = g.at('head', f * (0.045 + 0.006 * peek) * k, H.eye - 0.034 * k - lower, H.front + 0.010 * k), b = cheek.addScaledVector(u, -0.058 * s0), qb = palm(f, u, m);
    // Round the shins, the left hand over the right one.
    const shin = mid.clone().lerp(ank, 0.22 + (f > 0 ? 0 : 0.12)), w = shin.add(new V(-f * 0.008 * k, 0, 0)).addScaledVector(front, (0.088 + (f > 0 ? 0.036 : 0)) * k), qc = palm(f, new V(-f, 0, 0).addScaledVector(front, -0.30).addScaledVector(down1, 0.08 - 0.04 * f), front.clone().negate());
    const goal = a.clone().lerp(b, hide * (1 - hug)).lerp(w, hug), arc = Math.sin(Math.PI * hug) * 0.16 * k; goal.z += arc; goal.x += f * arc * 0.7; const quick = Math.sin(Math.PI * Math.min(1, hide)) * (1 - hug) * (t < 3 ? 1 : 0); goal.z += quick * 0.07 * k;
    const turn = qa.clone().slerp(qb, hide).slerp(qc, hug), side = g.at(`${s}UpperArm`), up = hide * (1 - hug), pole = new V(side.x + f * (0.36 - 0.14 * up + 0.20 * hug) * k, side.y - (0.10 + 0.40 * up) * k, side.z + (-0.34 * (1 - up) * (1 - hug) + 0.24 * up + 0.12 * hug) * k);
    g.hand(s, goal, pole, turn, 0.07);
    // Every finger by itself.
    FINGERS.forEach((name, i) => {
      const twist = Math.sin(time * 4.4 + i * 0.9 + (f > 0 ? 0 : 1.7)), tap = Math.max(0, Math.sin((time - i * 0.11) * 6.2)) * key(t, [[12.2, 0], [12.5, 1], [14.2, 1], [14.5, 0]]) * (f > 0 ? 1 : 0), clench = key(t, [[1.5, 0], [1.7, 1], [2.1, 0]]);
      const idle = 0.36 + 0.12 * twist + 0.05 * i + 0.25 * clench, face = 0.10 + 0.035 * i + 0.02 * twist - 0.04 * peek, knee = 0.24 + 0.05 * i - 0.20 * tap + 0.05 * Math.abs(shake) + 0.015 * twist, c = idle * (1 - hide) + face * hide, z = c * (1 - hug) + knee * hug;
      // To peek, first and second finger part from third and fourth.
      const gap = peek * (f < 0 ? [-11, -7, 9, 12] : [-3, -1, 2, 4])[i], spread = (0.25 * (1 - hide) + 0.12 * hide) * (1 - hug) + 0.25 * hug;
      ['Proximal', 'Intermediate', 'Distal'].forEach((j, o) => n(`${s}${name}${j}`)?.quaternion.copy(E(0, o ? 0 : f * (ASIDE[i] * spread + gap), -f * MOST[i][o] * z * (o === 2 ? 0.8 : 1))));
    });
    const th = [8 + 10 * (1 - hide) - 14 * hide * (1 - hug), -10 - 8 * (1 - hide), 10 + 12 * (1 - hide) + 6 * Math.sin(time * 4.4) * fidget]; n(`${s}ThumbMetacarpal`)?.quaternion.copy(E(0, f * th[0], f * th[1])); n(`${s}ThumbProximal`)?.quaternion.copy(E(0, f * th[2], 0)); n(`${s}ThumbDistal`)?.quaternion.copy(E(0, f * (8 + th[2] * 0.6), 0));
  }
  g.refresh();
}
/** What the face does: expressions, where the eyes look (degrees), and how red the cheeks are. */
export function shyFace(time, sits = true) {
  const t = Math.min(sits ? SHY : 6.2, Math.max(0, time)), shut = key(t, [[2.3, 0], [2.6, 1], [4.05, 1], [4.3, 0], [5.35, 0], [5.6, 1], [11.0, 1], [11.6, 0]]), wink = [0.9, 4.75, 12.55, 13.4, 14.1].some((x) => t > x && t < x + 0.13) ? 1 : 0;
  return { surprised: key(t, [[1.4, 0], [1.6, 0.75], [2.2, 0.3], [2.6, 0]]), sad: key(t, [[2.0, 0], [2.6, 0.35], [11.2, 0.35], [12.0, 0.25], [15, 0.2]]), blink: Math.max(shut, wink), yaw: key(t, [[0, 20], [1.35, 20], [1.6, 0], [4.3, 0], [4.7, 8], [5.1, -6], [11.6, 0], [12.4, -22], [13.1, -22], [13.6, 16], [14.3, 16], [14.8, 0]]), pitch: key(t, [[0, 12], [1.35, 12], [1.6, 0], [12, -4], [15, -5]]), red: key(t, [[0, 0.15], [1.5, 0.2], [2.3, 1], [15, 0.9]]) };
}
/** Blood in the cheeks, painted into a copy of the picture of the face. */
export class Blush {
  constructor(vrm, rig) {
    this.k = -1; const mats = []; let mesh; vrm.scene.traverse((o) => { if (o.isSkinnedMesh && /^face/.test([o.material].flat()[0].name)) { mesh ??= o; for (const m of [o.material].flat()) if (!m.isOutline) mats.push(m); } });
    const g = mesh.geometry, v = new V(), img = mats[0].map?.image; if (!img) return; const inv = vrm.scene.matrixWorld.clone().invert(); this.img = img; let top = 0; const P = [], tri = g.index.array;
    for (let i = 0; i < g.attributes.position.count; i++) { mesh.getVertexPosition(i, v); P.push(v.clone().applyMatrix4(mesh.matrixWorld).applyMatrix4(inv).sub(rig.rest.head)); }
    const at = (x, y) => { let best = null; for (let i = 0; i < tri.length; i += 3) { const [a, b, c] = [P[tri[i]], P[tri[i + 1]], P[tri[i + 2]]]; const d = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y); if (Math.abs(d) < 1e-12) continue; const w1 = ((x - a.x) * (c.y - a.y) - (c.x - a.x) * (y - a.y)) / d, w2 = ((b.x - a.x) * (y - a.y) - (x - a.x) * (b.y - a.y)) / d, w0 = 1 - w1 - w2; if (Math.min(w0, w1, w2) < -1e-4) continue; const z = w0 * a.z + w1 * b.z + w2 * c.z; if (!best || z > best.z) { const U = g.attributes.uv, f = (n) => w0 * U[n](tri[i]) + w1 * U[n](tri[i + 1]) + w2 * U[n](tri[i + 2]); best = { z, u: f('getX'), v: f('getY') }; } } return best; };
    const F = rig.face, cx = 0.050 * F.k, cy = F.eye - 0.033 * F.k; this.spots = [1, -1].map((s) => { const c = at(s * cx, cy), r = at(s * (cx + 0.016 * F.k), cy), u = at(s * cx, cy + 0.008 * F.k); return c && r && u ? { c, rx: [(r.u - c.u) * 1.7, (r.v - c.v) * 1.7], ry: [(u.u - c.u) * 1.9, (u.v - c.v) * 1.9] } : null; }).filter(Boolean);
    this.cv = Object.assign(document.createElement('canvas'), { width: img.width, height: img.height }); this.tex = new THREE.CanvasTexture(this.cv); const m = mats[0].map; this.tex.flipY = m.flipY; this.tex.colorSpace = m.colorSpace; this.tex.wrapS = m.wrapS; this.tex.wrapT = m.wrapT;
    const old = m; for (const x of mats) for (const k of Object.keys(x)) if (x[k] === old) x[k] = this.tex; for (const x of mats) for (const u of Object.values(x.uniforms ?? {})) if (u?.value === old) u.value = this.tex; this.set(0);
  }
  set(k) {
    if (!this.cv || Math.abs(k - this.k) < 0.03) return; this.k = k; const c = this.cv.getContext('2d'), W = this.cv.width, H = this.cv.height; c.setTransform(1, 0, 0, 1, 0, 0); c.globalAlpha = 1; c.drawImage(this.img, 0, 0);
    for (const s of this.spots) { c.setTransform(s.rx[0] * W, s.rx[1] * H, s.ry[0] * W, s.ry[1] * H, s.c.u * W, s.c.v * H); const g = c.createRadialGradient(0, 0, 0, 0, 0, 1); g.addColorStop(0, `rgba(236,84,92,${0.50 * k})`); g.addColorStop(0.55, `rgba(238,96,100,${0.30 * k})`); g.addColorStop(1, 'rgba(240,110,110,0)'); c.fillStyle = g; c.beginPath(); c.arc(0, 0, 1, 0, 7); c.fill(); c.globalAlpha = 0.55 * k; c.strokeStyle = 'rgb(214,70,80)'; c.lineWidth = 0.055; c.lineCap = 'round'; for (const x of [-0.34, 0, 0.34]) { c.beginPath(); c.moveTo(x - 0.09, -0.32); c.lineTo(x + 0.09, 0.32); c.stroke(); } c.globalAlpha = 1; }
    this.tex.needsUpdate = true;
  }
}
/** Where eyes and front of the face lie, from the bone of the head. */
export function facing(vrm, rig, solid) { const k = (rig.leg[0] + rig.leg[1]) / 0.82, e = rig.rest.leftEye ?? rig.rest.head.clone().add(new V(0.03, 0.06, 0.06)); rig.face = { eye: e.y - rig.rest.head.y, front: solid.head.c.z + solid.head.map[Math.round(solid.head.HU / 2)][0], k };
  // Who wears a skirt, or nothing over the legs, stays on her feet with her face hidden.
  rig.sits = false; vrm.scene.traverse((o) => { if (o.isMesh && [o.material].flat()[0].name.startsWith('trousers')) rig.sits = true; }); vrm.scene.traverse((o) => { if (o.isMesh && /skirt/.test([o.material].flat()[0].name)) rig.sits = false; }); return rig; }
