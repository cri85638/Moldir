import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { VRMLoaderPlugin } from '@pixiv/three-vrm';
const V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), Qt = () => new THREE.Quaternion();
const rad = Math.PI / 180, mix = (a, b, t) => a + (b - a) * t, ss = (a, b, t) => { t = Math.min(1, Math.max(0, (t - a) / (b - a))); return t * t * (3 - 2 * t); };
let seed = 7; const rnd = (a = 0, b = 1) => { seed = (seed * 16807) % 2147483647; return a + (b - a) * (seed / 2147483647); };

// ---------- shapes, in head heights: chin y=0, crown y=1, face to +Z ----------
const ell = (a, el, off) => V((0.372 + off) * Math.sin(a) * Math.cos(el), 0.58 + (0.42 + off) * Math.sin(el), -0.345 + (0.44 + off) * Math.cos(a) * Math.cos(el));
/** A lock: from the crown over the head at azimuth a (degrees, 0 front), then down to height y1. */
function lock(o) {
  const { a, da = 0, el0 = 86, off = 0.04, w = 0.1, th = 0.03, y1 = -1, flare = 0.1, back = 0.12, wave = 0, waves = 2, curl = 0, zone, prof = 'leaf', el1 = 4, sharp = 0.35, sect = 'lens', lift = 0, rows } = o;
  const dense = [], nor = [], ph = rnd(0, 6.28);
  for (let i = 0; i <= 26; i++) { const u = i / 26, el = mix(el0, el1, u) * rad, az = (a + da * u * u) * rad; dense.push(ell(az, el, off + lift * Math.sin(Math.PI * Math.min(1, u * 1.1)))); nor.push(V(Math.sin(az) * Math.cos(el), Math.sin(el), Math.cos(az) * Math.cos(el))); }
  const az = (a + da) * rad, st = dense[26].clone(), D = st.y - y1, side = V(Math.cos(az), 0, -Math.sin(az)), out = V(Math.sin(az), 0, Math.cos(az));
  const n2 = Math.max(4, Math.round(D * 26));
  for (let i = 1; i <= n2; i++) {
    const u = i / n2, d = D * u, e = d * d / (d + 0.25);
    const p = st.clone().addScaledVector(out, flare * e + curl * ss(0.72, 1, u) * 0.12).add(V(0, -d, -back * (back > 0.15 ? 1.05 * (1 - Math.exp(-1.7 * d)) : e)));
    if (o.bell !== undefined) {
      // A shape of its own: close at the neck, full over the shoulder blades, tips turned in or out.
      const long = ss(0.5, 1.1, D), B = o.bell * (ss(-0.12, 0.66, u) - ss(-0.12, 0.66, 0)) * (1 - (o.tuckin ?? 0.7) * ss(0.62, 1, u)) - 0.006 * long * Math.sin(Math.PI * Math.min(1, u / 0.35)) + (o.flick ?? 0) * ss(0.74, 1, u) ** 1.4;
      p.copy(st).addScaledVector(out, B).add(V(0, -d, -back * 1.05 * (1 - Math.exp(-1.7 * d)))).addScaledVector(side, (o.bend ?? 0) * Math.sin(Math.PI * u * 1.25));
    }
    p.addScaledVector(side, wave * Math.sin(ph + waves * 6.28 * d) * ss(0, 0.5, d) + (o.sway ?? 0) * u * u);
    dense.push(p); nor.push(out.clone());
  }
  const len = [0]; for (let i = 1; i < dense.length; i++) len.push(len[i - 1] + dense[i].distanceTo(dense[i - 1]));
  const L = len.at(-1), at = (s) => { let i = 1; while (i < len.length - 1 && len[i] < s) i++; const f = (s - len[i - 1]) / (len[i] - len[i - 1] || 1); return [dense[i - 1].clone().lerp(dense[i], f), nor[i - 1].clone().lerp(nor[i], f).normalize()]; };
  const N = Math.max(5, Math.round(L * 7)), pts = Array.from({ length: N + 1 }, (_, i) => at(L * i / N)[0]);
  const M = rows ?? Math.max(10, Math.round(L * 15));
  const ring = sect === 'card' ? [[-1, 0], [-0.34, 0.9], [0.34, 0.9], [1, 0]] : sect === 'wedge' ? [[-1, 0], [-0.2, 1], [1, 0], [0.1, -0.8]] : [[-1, 0], [-0.62, 0.66], [0, 1], [0.62, 0.66], [1, 0], [0.5, -0.35], [-0.5, -0.35]];
  const pos = [], uv = [], ts = [], tri = [], C = ring.length, open = sect === 'card';
  for (let j = 0; j <= M; j++) {
    const t = j / M, s = L * t, [p, n] = at(s), tan = at(Math.min(L, s + 0.01))[0].sub(at(Math.max(0, s - 0.01))[0]).normalize(), b = n.clone().cross(tan).normalize(), m = tan.clone().cross(b).normalize();
    let k = prof === 'card' ? mix(0.35, 1, ss(0, 0.3, t)) : mix(0.30, 1, ss(0, 0.32, t)) * (t > 1 - sharp ? Math.pow(Math.max(0, (1 - t) / sharp), o.bell !== undefined && zone !== 'bang' ? 1.05 : prof === 'blade' ? 0.95 : 0.72) : 1);
    k = Math.max(k, 0.004);
    ring.forEach(([x, y], c) => {
      const X = x * w * k; pos.push(...p.clone().addScaledVector(b, X).addScaledVector(m, y * th * Math.pow(k, 0.8) - X * X / 0.80 * (1 - ss(0.35, 0.75, s))).toArray());
      uv.push(open ? c / (C - 1) : (x + 1) / 2, t); ts.push(t * N);
    });
    if (j) for (let c = 0; c < (open ? C - 1 : C); c++) { const d = (c + 1) % C, A = (j - 1) * C; tri.push(A + c, A + C + c, A + d, A + d, A + C + c, A + C + d); }
  }
  return { zone, pts, pos, uv, ts, tri, id: rnd(), len: L, layer: o.layer ?? 1 };
}
const range = (n, a, b, f) => Array.from({ length: n }, (_, i) => f(n > 1 ? a + (b - a) * i / (n - 1) : a, i));

// The ones over the ears turn back, behind the shoulders.
const behind = (a) => a < 112 ? (112 - a) * 0.75 : a > 248 ? (248 - a) * 0.75 : 0;
const A = () => { seed = 11; const sides = [[58, -0.42, 0.058, 0.052], [69, -0.28, 0.062, 0.066], [50, 0.10, 0.050, 0.068], [78, -0.46, 0.060, 0.050], [62, -0.12, 0.024, 0.082], [73, -0.50, 0.022, 0.080]]; return [
  ...range(13, 80, 280, (a) => lock({ zone: 'back', a, da: behind(a), off: 0.018, w: 0.125, th: 0.030, y1: rnd(-1.12, -0.95), flare: 0.10, back: 0.20, sharp: 0.30, curl: -0.3 })),
  ...range(17, 76, 284, (a, i) => lock({ zone: 'back', a: a + rnd(-3, 3), da: behind(a), off: 0.046 + 0.008 * (i % 2), w: rnd(0.085, 0.115), th: 0.036, y1: rnd(-1.24, -0.82), flare: 0.12, back: 0.21, wave: 0.020, waves: 1.3, sharp: rnd(0.34, 0.5), curl: rnd(-0.5, 0.5) })),
  ...range(9, 96, 264, (a) => lock({ zone: 'back', a: a + rnd(-6, 6), da: behind(a), off: 0.068, w: rnd(0.030, 0.045), th: 0.016, y1: rnd(-1.05, -0.35), flare: 0.15, back: 0.20, wave: 0.03, waves: 1.2, sharp: 0.6, curl: rnd(-0.6, 0.8) })),
  ...[1, -1].flatMap((s) => sides.map(([a, y1, w, off]) => lock({ zone: 'side', a: s * a, da: s * 5, off, w, th: 0.028, y1: y1 + rnd(-0.05, 0.05), flare: -0.05, back: -0.30, wave: 0.016, waves: 1.2, sharp: 0.45, curl: rnd(-0.9, 0.1), el1: 6 }))),
  // The fringe: a lower row that closes it, then five shaped locks parted a little to one side.
  ...[[-44, -8, 0.40, 0.074], [-31, -6, 0.47, 0.078], [-17, -3, 0.50, 0.078], [-3, 0, 0.51, 0.078], [11, 3, 0.50, 0.078], [25, 6, 0.48, 0.078], [40, 9, 0.41, 0.076]].map(([a, da, y1, w]) => lock({ zone: 'bang', a, da, off: 0.040, w, th: 0.024, y1, flare: -0.02, back: 0.10, sharp: 0.26, el1: 12, lift: 0.010 })),
  ...[[-39, -15, 0.35, 0.080], [-21, -13, 0.42, 0.086], [-5, -9, 0.45, 0.070], [10, 10, 0.43, 0.084], [27, 14, 0.41, 0.088], [43, 13, 0.34, 0.076]].map(([a, da, y1, w], i) => lock({ zone: 'bang', a, da, off: 0.060 + 0.008 * (i % 2), w, th: 0.032, y1, flare: -0.02, back: 0.10, sharp: 0.34, el1: 12, sway: Math.sign(da) * 0.020, lift: 0.016 })),
  ...[[-13, -13, 0.40, 0.020], [2, 6, 0.39, 0.018], [35, 16, 0.37, 0.020]].map(([a, da, y1, w]) => lock({ zone: 'bang', a, da, off: 0.078, w, th: 0.014, y1, flare: 0, back: 0.08, sharp: 0.6, el1: 12, lift: 0.014 })),
  lock({ zone: 'stray', a: 25, da: 40, el0: 80, el1: 64, off: 0.10, lift: 0.07, w: 0.014, th: 0.010, y1: 0.93, sharp: 0.7 }),
]; };
const Cc = () => { seed = 5; const base = { sect: 'wedge', prof: 'blade' }; return [
  ...range(7, 84, 276, (a, i) => lock({ ...base, zone: 'back', a, da: behind(a), off: 0.030 + 0.03 * (i % 2), w: 0.225, th: 0.075, y1: [-0.95, -1.12, -0.90, -1.22, -0.92, -1.10, -0.98][i], flare: 0.13, back: 0.20, sharp: 0.42, curl: [0.9, -0.5, 0.9, 0.2, 0.9, -0.5, 0.9][i] })),
  ...[1, -1].flatMap((s) => [[58, -0.42, 0.105, 0.060], [74, -0.12, 0.095, 0.088]].map(([a, y1, w, off]) => lock({ ...base, zone: 'side', a: s * a, da: s * 6, off, w, th: 0.052, y1, flare: -0.03, back: -0.30, sharp: 0.45, curl: 0.55, el1: 6 }))),
  ...[[-42, -12, 0.35, 0.125], [-20, -10, 0.43, 0.135], [2, 3, 0.39, 0.125], [23, 11, 0.44, 0.135], [44, 12, 0.34, 0.120]].map(([a, da, y1, w], i) => lock({ ...base, zone: 'bang', a, da, off: 0.050 + 0.022 * (i % 2), w, th: 0.055, y1, flare: 0.02, back: 0.04, sharp: 0.40, el1: 12, curl: 0.12, lift: 0.02 })),
  lock({ ...base, zone: 'stray', a: 20, da: 40, el0: 80, el1: 60, off: 0.11, lift: 0.09, w: 0.034, th: 0.024, y1: 0.92, sharp: 0.7 }),
]; };
const Dd = () => { seed = 23; const card = { sect: 'card', prof: 'card' }; return [
  ...[0.014, 0.034, 0.054, 0.070].flatMap((off, l) => range(15 - l, 74 + 3 * l, 286 - 3 * l, (a) => lock({ ...card, zone: 'back', a: a + rnd(-4, 4), da: behind(a), off: off + rnd(0, 0.01), w: 0.135 - 0.012 * l, th: 0.014, y1: rnd(-1.24, -0.98) + 0.07 * l, flare: 0.10 + 0.015 * l, back: 0.20, wave: 0.02, waves: 1.1, curl: rnd(-0.5, 0.3) }))),
  ...[1, -1].flatMap((s) => range(8, 50, 84, (a, i) => lock({ ...card, zone: 'side', a: s * a, da: s * 6, off: 0.048 + 0.006 * (i % 4), w: 0.060, th: 0.010, y1: rnd(-0.62, -0.30), flare: -0.05, back: -0.30, wave: 0.018, waves: 1.2, curl: rnd(-0.6, 0.2), el1: 6 }))),
  ...[0, 1, 2].flatMap((l) => range(9, -47, 47, (a) => lock({ ...card, zone: 'bang', a: a + rnd(-3, 3), da: a * 0.30 + rnd(-4, 4), off: 0.044 + 0.012 * l, w: 0.078, th: 0.010, y1: 0.37 - 0.08 * Math.abs(a / 47) + rnd(-0.02, 0.05), flare: 0, back: 0.08, el1: 12, lift: 0.010 }))),
]; };
/** A lock with company: a wide one and slimmer ones on it that part from it towards the tips. */
const clump = (o, n = 2, spread = 1) => [lock(o), ...Array.from({ length: n }, (_, i) => { const s = (i % 2 ? 1 : -1) * spread; return lock({ ...o, a: o.a + s * rnd(2.5, 5), da: (o.da ?? 0) + s * rnd(0, 3), off: o.off + rnd(0.010, 0.018), w: o.w * rnd(0.34, 0.52), th: o.th * 0.75, y1: mix(o.y1, o.y0 ?? 0.5, rnd(0.05, 0.20)), sharp: Math.min(0.62, (o.sharp ?? 0.35) + 0.14), bend: (o.bend ?? 0) + s * rnd(0.008, 0.026), flick: (o.flick ?? 0) + rnd(-0.02, 0.05), layer: (o.layer ?? 1) + 0.12 }); })];
const FRINGE = () => [
  ...[[-46, -9, 0.38, 0.080], [-31, -7, 0.46, 0.084], [-15, -4, 0.495, 0.086], [1, 1, 0.505, 0.086], [17, 5, 0.49, 0.086], [33, 8, 0.45, 0.084], [47, 10, 0.37, 0.078]].map(([a, da, y1, w]) => lock({ zone: 'bang', a, da, off: 0.040, w, th: 0.026, y1, bell: 0.012, back: 0.08, sharp: 0.24, el1: 12, lift: 0.014, layer: 0.55 })),
  ...[[-38, -17, 0.345, 0.094, -1], [-17, -15, 0.415, 0.098, -1], [3, -6, 0.455, 0.066, -1], [16, 13, 0.42, 0.094, 1], [36, 16, 0.35, 0.094, 1]].flatMap(([a, da, y1, w, s], i) => clump({ zone: 'bang', a, da, off: 0.062 + 0.007 * (i % 2), w, th: 0.036, y1, y0: 0.62, bell: 0.020, tuckin: 1.2, back: 0.06, sharp: 0.36, el1: 12, sway: s * 0.022, lift: 0.026, layer: 1 }, i === 2 ? 0 : 1, -s)),
];
const E = () => { seed = 31; return [
  // Three steps, each shorter, fuller and lighter than the one below it.
  ...range(12, 82, 278, (a) => lock({ zone: 'back', a, da: behind(a), off: 0.016, w: 0.140, th: 0.030, y1: rnd(-1.26, -1.08), bell: 0.12, back: 0.17, tuckin: 0.75, sharp: 0.42, layer: 0.25 })),
  ...range(10, 84, 276, (a) => clump({ zone: 'back', a: a + rnd(-3, 3), da: behind(a), off: 0.040, w: rnd(0.125, 0.145), th: 0.044, y1: rnd(-1.14, -0.84), y0: 0, bell: rnd(0.19, 0.23), back: 0.17, tuckin: rnd(0.45, 0.80), sharp: rnd(0.46, 0.56), bend: rnd(-0.025, 0.025), layer: 0.65 }, 2)).flat(),
  ...range(8, 90, 270, (a, i) => clump({ zone: 'back', a: a + rnd(-4, 4), da: behind(a) * 0.9, off: 0.062, w: rnd(0.100, 0.120), th: 0.044, y1: rnd(-0.66, -0.26), y0: 0.3, bell: rnd(0.16, 0.19), back: 0.17, tuckin: rnd(-0.05, 0.20), flick: rnd(0, 0.03), sharp: rnd(0.52, 0.62), bend: rnd(-0.03, 0.03), layer: 1 }, 1, i % 2 ? 1 : -1)).flat(),
  // In front of the ears: round the cheek, in at the chin, out again on the collar.
  ...[1, -1].flatMap((s) => [...[[57, -0.40, 0.084, 0.050, 0.8], [71, -0.22, 0.086, 0.064, 0.9]].flatMap(([a, y1, w, off, l]) => clump({ zone: 'side', a: s * a, da: s * 5, off, w, th: 0.036, y1: y1 + rnd(-0.04, 0.04), y0: 0.3, bell: 0.060, back: -0.13, tuckin: 1.3, sharp: 0.50, bend: s * 0.014, el1: 6, layer: l }, 1, s)), lock({ zone: 'side', a: s * 50, da: s * 5, off: 0.070, w: 0.052, th: 0.030, y1: 0.12 + rnd(-0.04, 0.04), bell: 0.035, tuckin: 1.5, back: -0.07, sharp: 0.50, el1: 8, layer: 1.05 })]),
  ...FRINGE(),
  lock({ zone: 'stray', a: 25, da: 40, el0: 80, el1: 64, off: 0.11, lift: 0.07, w: 0.016, th: 0.011, y1: 0.93, sharp: 0.7 }),
]; };
/** The same hand, cut to the chin: to show that it is not one hairstyle only. */
const F = () => { seed = 47; return [
  ...range(13, 78, 282, (a) => lock({ zone: 'back', a, off: 0.016, w: 0.120, th: 0.030, y1: rnd(-0.06, 0.02), bell: 0.05, back: 0.03, tuckin: 1.6, sharp: 0.28, layer: 0.25 })),
  ...range(12, 80, 280, (a) => clump({ zone: 'back', a: a + rnd(-3, 3), off: 0.044, w: rnd(0.105, 0.125), th: 0.044, y1: rnd(0.00, 0.10), y0: 0.4, bell: rnd(0.09, 0.12), back: 0.03, tuckin: rnd(1.5, 1.9), sharp: rnd(0.28, 0.36), bend: rnd(-0.012, 0.012), layer: 0.7 }, 1, rnd() > 0.5 ? 1 : -1)).flat(),
  ...range(8, 92, 268, (a, i) => lock({ zone: 'back', a: a + rnd(-5, 5), off: 0.072, w: rnd(0.095, 0.115), th: 0.044, y1: rnd(0.16, 0.30), bell: 0.06, back: 0.02, tuckin: rnd(0.2, 0.7), flick: rnd(0, 0.03), sharp: rnd(0.46, 0.54), layer: 1 })),
  ...[1, -1].flatMap((s) => [[57, -0.10, 0.072, 0.052, 0.8], [70, -0.06, 0.080, 0.066, 0.9]].flatMap(([a, y1, w, off, l]) => clump({ zone: 'side', a: s * a, da: s * 4, off, w, th: 0.036, y1, y0: 0.3, bell: 0.055, back: -0.06, tuckin: 2.2, sharp: 0.36, el1: 6, layer: l }, 1, s))),
  ...FRINGE(),
  lock({ zone: 'stray', a: 25, da: 40, el0: 80, el1: 64, off: 0.11, lift: 0.07, w: 0.016, th: 0.011, y1: 0.93, sharp: 0.7 }),
]; };
/** Shino's own locks (CC0): the length along each comes from its picture coordinates. */
const Bb = () => SHINO.filter((m) => /Hair_00_HAIR_01/.test(m.mat)).map((m) => {
  seed = Math.round(1 + m.pos[0][0] * 1e4 + 5e4) || 1;
  const n = m.pos.length, t = m.uv.map((u) => 1 - Math.min(1, Math.max(0, (u[1] - 0.01) / 0.99)));
  // Some are stored from tip to root: the root is the end nearer the crown.
  const end = (f) => { const l = t.map((x, i) => [f(x), m.pos[i]]).filter((x) => x[0] < 0.08).map((x) => V(...x[1]).distanceTo(V(0, 1.05, -0.28))); return l.reduce((a, b) => a + b, 0) / Math.max(1, l.length); };
  if (end((x) => x) > end((x) => 1 - x)) t.forEach((x, i) => { t[i] = 1 - x; });
  const lo = m.pos.reduce((a, p) => Math.min(a, p[1]), 9), z = m.pos.reduce((a, p) => Math.max(a, p[2]), -9), wide = m.pos.reduce((a, p) => Math.max(a, Math.abs(p[0])), 0);
  const zone = lo > 0.2 ? 'bang' : z > -0.09 && lo > -0.6 ? 'side' : 'back', N = zone === 'bang' ? 6 : 13;
  const sum = Array.from({ length: N + 1 }, () => [V(), 0]);
  t.forEach((s, i) => { const k = s * N; for (let j = 0; j <= N; j++) { const w = Math.max(0, 1 - Math.abs(k - j)) + 1e-6 * Math.exp(-Math.abs(k - j) * 3); sum[j][0].addScaledVector(V(...m.pos[i]), w); sum[j][1] += w; } });
  return { zone, pts: sum.map(([p, w]) => p.multiplyScalar(1 / w)), pos: m.pos.flat(), uv: m.uv.flatMap((u, i) => [u[0], t[i]]), ts: t.map((s) => s * N), tri: m.tri.flat(), id: rnd(), len: 1 };
});
const CAP = SHINO.find((m) => /HairBack/.test(m.mat));

// ---------- drawing ----------
const raw = (c, h) => c.setStyle(h, THREE.LinearSRGBColorSpace);
const U = { light: { value: V(0.4, 0.5, 1).normalize() }, col: { value: raw(new THREE.Color(), '#c0704f') }, tip: { value: raw(new THREE.Color(), '#e8b08a') }, line: { value: 0.0011 }, res: { value: 1 } };
const VS = `attribute vec3 rest; attribute float id, layer; varying vec3 vN, vR, vP; varying vec2 vU; varying float vI, vL; uniform float line;
void main(){ vN = normalize(normalMatrix*normal); vR = rest; vU = uv; vI = id; vL = layer; vec3 p = position; if(line>0.){ p += normal*line; } vec4 q = modelViewMatrix*vec4(p,1.); vP = q.xyz; gl_Position = projectionMatrix*q; }`;
const FS = (kind) => `uniform vec3 light, col, tip; varying vec3 vN, vR, vP; varying vec2 vU; varying float vI, vL;
float h(float n){ return fract(sin(n*91.7+vI*47.3)*4375.5); }
float streak(float u, float n){ float k=u*n, i=floor(k), f=fract(k); return mix(h(i),h(i+1.),f*f*(3.-2.*f)); }
void main(){
  vec3 N = normalize(vN); ${kind === 'C' ? 'N = normalize(mix(N, normalize(cross(dFdx(vP),dFdy(vP))), .8));' : ''} ${kind === 'D' ? 'if(!gl_FrontFacing) N=-N;' : ''}
  ${kind === 'D' ? `float k=vU.x*7., c=floor(k), f=abs(fract(k)-.5)*2.; float L=mix(.74,1.0,h(c+3.)); float edge = 1.05-pow(vU.y/L,5.)*1.05 - .16*smoothstep(.30,.9,vU.y)*h(c+9.);
  edge *= 1. - .55*smoothstep(.75,1.,abs(vU.x*2.-1.))*h(c+1.); float aa=fwidth(f)*.7+.01; float al=smoothstep(-aa,aa,edge-f); if(al<.06) discard;` : ''}
  float s = ${kind === 'C' ? '.5' : kind === 'D' ? 'streak(vU.x,30.)*.6+streak(vU.x,75.)*.4' : 'streak(vU.x,9.)*.65+streak(vU.x,26.)*.35'};
  vec3 b = mix(col, tip, smoothstep(.45,1.,vU.y)*.75);
  b *= ${kind === 'C' ? '1.' : kind === 'D' ? '.70+.50*s' : '.86+.26*s'};
  b *= mix(.80,1.,smoothstep(.0,.16,vU.y)); b *= .94+.12*fract(vI*7.);
  float lit = smoothstep(-.02,.05,dot(N,light) - .30 + ${kind === 'C' ? '0.' : '.30*(s-.5)'});
  ${kind === 'D' ? 'lit = smoothstep(-.25,.75,dot(N,light));' : ''}
  ${kind === 'E' ? `// Lower steps lie in the shade of the ones over them; every lock has a dark edge and a lit back.
  b *= mix(vec3(.76,.68,.76), vec3(1.05), smoothstep(.1,1.,vL)); float e = abs(vU.x*2.-1.); b *= 1. - .16*smoothstep(.55,1.,e); b *= 1. + .10*(1.-smoothstep(0.,.45,e))*smoothstep(.25,.6,vU.y);
  float fine = streak(vU.x,60.); b *= 1. - .12*smoothstep(.80,.95,fine)*smoothstep(.12,.4,vU.y); b = mix(b, min(vec3(1.),b*1.22+.03), .38*smoothstep(.80,.96,streak(vU.x+3.1,34.))*smoothstep(.2,.5,vU.y));` : ''}
  vec3 c0 = mix(b*vec3(.70,.60,.74), b, lit);
  // The ring of light round the crown.
  float y = vR.y + ${kind === 'C' ? '.03*abs(vU.x-.5)' : '.07*(s-.5)'}; float r = smoothstep(.835,.855,y)*smoothstep(.915,.895,y)*smoothstep(.2,.55,dot(N,light));
  ${kind === 'D' ? 'r = exp(-pow((vR.y+.10*(s-.5)-.86)/.07,2.))*.55 + .16*pow(s,3.)*lit;' : kind === 'C' ? 'r*=.8;' : 'r *= .28+.6*step(.45,s);'}
  c0 = mix(c0, min(vec3(1.), col*1.25+vec3(.30,.26,.24)), r);
  gl_FragColor = vec4(c0,${kind === 'D' ? 'al' : '1.'}); }`;
const LS = `uniform vec3 col; void main(){ gl_FragColor = vec4(col*vec3(.34,.24,.30),1.); }`;
function mesh(locks, kind, W) {
  const n = locks.reduce((a, l) => a + l.ts.length, 0), g = new THREE.BufferGeometry(), rest = new Float32Array(n * 3), uv = new Float32Array(n * 2), id = new Float32Array(n), lay = new Float32Array(n), idx = [];
  let o = 0; for (const l of locks) { l.o = o; rest.set(l.pos, o * 3); uv.set(l.uv, o * 2); id.fill(l.id, o, o + l.ts.length); lay.fill(l.layer ?? 1, o, o + l.ts.length); for (const i of l.tri) idx.push(i + o); o += l.ts.length; }
  const pos = new Float32Array(n * 3); for (let i = 0; i < n; i++) { const p = V(rest[i * 3], rest[i * 3 + 1], rest[i * 3 + 2]).multiplyScalar(W.h).add(W.o); pos.set(p.toArray(), i * 3); }
  g.setAttribute('position', new THREE.BufferAttribute(pos, 3)); g.setAttribute('rest', new THREE.BufferAttribute(rest, 3)); g.setAttribute('uv', new THREE.BufferAttribute(uv, 2)); g.setAttribute('id', new THREE.BufferAttribute(id, 1)); g.setAttribute('layer', new THREE.BufferAttribute(lay, 1)); g.setIndex(idx); g.computeVertexNormals();
  // Calm light: partly the normals of a ball round the head.
  const N = g.attributes.normal; for (let i = 0; i < n; i++) { const b = V(rest[i * 3], Math.max(0.1, (rest[i * 3 + 1] - 0.5) * 0.8), rest[i * 3 + 2] + 0.345).normalize(), m = V().fromBufferAttribute(N, i).normalize().lerp(b, kind === 'C' ? 0.15 : 0.5).normalize(); N.setXYZ(i, m.x, m.y, m.z); }
  const grp = new THREE.Group(), side = THREE.DoubleSide;
  const m = new THREE.Mesh(g, new THREE.ShaderMaterial({ uniforms: { ...U, line: { value: 0 } }, vertexShader: VS, fragmentShader: FS(kind), side, alphaToCoverage: kind === 'D' })); m.frustumCulled = false; grp.add(m);
  if (kind !== 'D') { const l = new THREE.Mesh(g, new THREE.ShaderMaterial({ uniforms: { ...U, line: { value: kind === 'C' ? 0.0017 : 0.0009 } }, vertexShader: VS, fragmentShader: LS, side: THREE.BackSide })); l.frustumCulled = false; grp.add(l); }
  return { grp, g, pos0: pos.slice(), nor0: N.array.slice(), tris: idx.length / 3 };
}

// ---------- movement ----------
const FEEL = { bang: { k: 0.22, drag: 0.20, pin: 0.74, carry: 0.80, bend: [6, 16] }, side: { k: 0.050, drag: 0.10, pin: 0.62, carry: 0.72, bend: [10, 38] }, back: { k: 0.036, drag: 0.085, pin: 0.60, carry: 0.66, bend: [14, 46] }, stray: { k: 0.12, drag: 0.07, pin: 9, carry: 0.6, bend: [15, 40] } };
class Hair {
  constructor(locks, kind, W, balls) {
    this.locks = locks; this.balls = balls; this.keep = kind === 'E' ? 0.70 : 0; Object.assign(this, mesh(locks, kind, W));
    for (const l of locks) {
      l.rest = l.pts.map((p) => p.clone().multiplyScalar(W.h).add(W.o)); l.cur = l.rest.map((p) => p.clone()); l.prev = l.rest.map((p) => p.clone()); l.q = l.rest.map(() => Qt());
      l.seg = l.rest.map((p, i) => i ? p.distanceTo(l.rest[i - 1]) : 0); l.dir = l.rest.map((p, i) => i ? p.clone().sub(l.rest[i - 1]).normalize() : V(0, -1, 0)); l.high = l.pts.map((p) => p.y);
      const f = FEEL[l.zone]; l.first = l.zone === 'stray' ? 2 : Math.max(1, l.high.findIndex((y, i) => i > 1 && y < f.pin)); if (l.first < 1) l.first = l.pts.length;
      // Hair may lie as deep on the body as it does at rest, no deeper.
      l.room = l.rest.map((p) => balls.map((b) => Math.min(b.r, b.dist(p, b.a0, b.b0) - 1e-4)));
      // Offsets of the vertices from the spine.
      l.off = l.ts.map((s, i) => { const k = Math.min(Math.floor(s), l.rest.length - 2), c = l.rest[k].clone().lerp(l.rest[k + 1], s - k), j = (l.o + i) * 3; return V(this.pos0[j], this.pos0[j + 1], this.pos0[j + 2]).sub(c); });
    }
  }
  reset(T) { this.last = T.m.clone(); for (const l of this.locks) l.rest.forEach((p, i) => { l.cur[i].copy(p).applyMatrix4(T.m); l.prev[i].copy(l.cur[i]); }); }
  step(T, level, wind, time) {
    const d = V(), t = V(), v = V(), yaw = T.yaw, a = V(), b = V(), base = V(), q = Qt();
    // Hair has weight: most of what the head does it does as well, only the rest swings.
    const go = T.m.clone().multiply(this.last.clone().invert()); this.last.copy(T.m);
    for (const l of this.locks) {
      const f = FEEL[l.zone], n = l.rest.length, own = level === 2 ? mix(0.6, 1.5, l.id) : 1;
      let first = l.first; if (level === 0) first = l.zone === 'bang' ? n : l.zone === 'stray' ? 2 : Math.max(l.first, Math.round(n * 0.62));
      const k0 = f.k * [1.3, 1, 0.5][level] * own, drag = f.drag * [1.5, 1, 0.75][level];
      for (let i = 0; i < n; i++) {
        const c = l.cur[i];
        if (i < first) { l.prev[i].copy(c); c.copy(l.rest[i]).applyMatrix4(T.m); continue; }
        const u = (i - first + 1) / (n - first), par = l.cur[i - 1];
        // The shape it wants: that of the head near the root, hanging down towards the tip.
        d.copy(l.dir[i]).applyQuaternion(T.q); t.copy(l.dir[i]).applyQuaternion(yaw); d.lerp(t, 0.75 * u * (l.zone === 'bang' ? 0.4 : 1)).normalize(); base.copy(d);
        // It swings as the curve it is: each stretch keeps its angle to the one before it.
        if (this.keep && i > first) { a.copy(l.dir[i - 1]).applyQuaternion(T.q); b.copy(par).sub(l.cur[i - 2]).normalize(); q.setFromUnitVectors(a, b); a.copy(l.dir[i]).applyQuaternion(T.q).applyQuaternion(q); d.lerp(a, this.keep).normalize(); }
        const carry = f.carry * [1.12, 1, 0.82][level] * mix(1, 0.86, u); a.copy(c).applyMatrix4(go); c.lerp(a, carry); a.copy(l.prev[i]).applyMatrix4(go); l.prev[i].lerp(a, carry);
        const most = mix(f.bend[0], f.bend[1], u) * [0.6, 1, 1.45][level] * rad * (this.keep ? 0.66 : 1);
        t.copy(par).addScaledVector(d, l.seg[i]); v.copy(c).sub(l.prev[i]); l.prev[i].copy(c); if (v.length() > 0.05) v.setLength(0.05);
        c.addScaledVector(v, 1 - drag).lerp(t, k0 * mix(1.2, 0.7, u));
        if (wind) { const g = 1.5 * wind * (0.55 + 0.45 * Math.sin(time * 2.3 + l.id * 5 + i * 0.35)) * (0.6 + 0.4 * Math.sin(time * 5.1 + l.id * 9)); c.x += g * 0.0016 * (0.4 + u); c.z -= g * 0.0004 * u; }
        for (let r = 0; r < 2; r++) {
          c.sub(par).normalize(); const cs = c.dot(base); if (cs < Math.cos(most)) { c.addScaledVector(base, -cs); if (c.lengthSq() < 1e-8) c.set(0, 0, 1); c.setLength(Math.sin(most)).addScaledVector(base, Math.cos(most)); }
          c.setLength(l.seg[i]).add(par);
          this.balls.forEach((B, k) => { B.near(c, a); b.copy(c).sub(a); const q = b.length(), R = l.room[i][k]; if (R > 0 && q < R) c.copy(a).addScaledVector(b.divideScalar(q || 1), R); });
        }
      }
    }
    this.draw(T);
  }
  draw(T) {
    const P = this.g.attributes.position.array, N = this.g.attributes.normal.array, d = V(), e = V(), q = Qt(), n1 = V();
    for (const l of this.locks) {
      const m = l.rest.length;
      for (let i = 0; i < m; i++) { const j = Math.min(i + 1, m - 1); d.copy(l.rest[j]).sub(l.rest[Math.max(0, i - (j === i ? 1 : 0) - (i > 0 && j !== i ? 1 : 0))]).normalize().applyQuaternion(T.q); e.copy(l.cur[j]).sub(l.cur[Math.max(0, i - (j === i ? 1 : 0) - (i > 0 && j !== i ? 1 : 0))]).normalize(); l.q[i].setFromUnitVectors(d, e).multiply(T.q); }
      for (let i = 0; i < l.ts.length; i++) {
        const s = l.ts[i], k = Math.min(Math.floor(s), m - 2), f = s - k, j = (l.o + i) * 3;
        q.copy(l.q[k]).slerp(l.q[k + 1], f); d.copy(l.off[i]).applyQuaternion(q); e.copy(l.cur[k]).lerp(l.cur[k + 1], f).add(d); P[j] = e.x; P[j + 1] = e.y; P[j + 2] = e.z;
        n1.set(this.nor0[j], this.nor0[j + 1], this.nor0[j + 2]).applyQuaternion(q); N[j] = n1.x; N[j + 1] = n1.y; N[j + 2] = n1.z;
      }
    }
    this.g.attributes.position.needsUpdate = this.g.attributes.normal.needsUpdate = true;
  }
}
/** A capsule on a bone. */
class Ball {
  constructor(bone, a, b, r) { this.bone = bone; this.r = r; bone.updateWorldMatrix(true, false); const inv = bone.matrixWorld.clone().invert(); this.a0 = a; this.b0 = b; this.la = a.clone().applyMatrix4(inv); this.lb = b.clone().applyMatrix4(inv); this.a = a.clone(); this.b = b.clone(); }
  move() { this.a.copy(this.la).applyMatrix4(this.bone.matrixWorld); this.b.copy(this.lb).applyMatrix4(this.bone.matrixWorld); }
  near(p, out) { return this.point(p, this.a, this.b, out); }
  point(p, a, b, out) { const d = this.tmp ??= V(); d.copy(b).sub(a); const L = d.lengthSq(); const t = L > 1e-9 ? Math.min(1, Math.max(0, out.copy(p).sub(a).dot(d) / L)) : 0; return out.copy(a).addScaledVector(d, t); }
  dist(p, a, b) { return this.point(p, a, b, V()).distanceTo(p); }
}

// ---------- stage ----------
const canvas = document.querySelector('canvas'), r = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true, canvas });
const s = new THREE.Scene(); s.background = new THREE.Color(0xe6ebf5);
const cam = new THREE.PerspectiveCamera(20, 1, 0.05, 40), orbit = new OrbitControls(cam, canvas); orbit.enableDamping = true;
const key = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62); s.add(key, key.target, new THREE.AmbientLight(0xffffff, Math.PI * 0.36));
const loader = new GLTFLoader(); loader.register((p) => new VRMLoaderPlugin(p));
const st = window.st = { kind: 'A', level: 1, act: 'girar', time: 0 };
let vrm, hairs = {}, balls, cap, headBone, inv0, T = { m: new THREE.Matrix4(), q: Qt(), yaw: Qt() };
const bytes = Uint8Array.from(atob(NINA), (c) => c.charCodeAt(0));
const bn = (n, x, y, z) => vrm.humanoid.getNormalizedBoneNode(n)?.rotation.set(x, y, z);
/** The body at a moment of each action. */
function act(t) {
  const g = vrm.scene; g.position.set(0, 0, 0); let yaw = 0, hy = 0, hx = 0, hz = 0, w = 0; const br = Math.sin(t * 1.7);
  let la = [0.05, 0, -1.2], ra = [0.05, 0, 1.2], le = -0.18, re = 0.18, ul = 0, ur = 0, kl = 0, kr = 0;
  if (st.act === 'quieto') { hy = 0.10 * Math.sin(t * 0.7); hz = 0.04 * Math.sin(t * 0.9); }
  if (st.act === 'girar') { const c = t % 3.2, k = ss(0, 0.65, c) - ss(1.6, 2.25, c); yaw = mix(-0.75, 0.75, k); hy = 0.25 * Math.sin(Math.PI * k) * (c < 1.6 ? 1 : -1); }
  if (st.act === 'saltar') { const c = t % 1.5; const j = c < 0.35 ? -0.05 * Math.sin(Math.PI * c / 0.35) : c < 0.95 ? 0.15 * Math.sin(Math.PI * (c - 0.35) / 0.6) : -0.045 * Math.sin(Math.PI * Math.min(1, (c - 0.95) / 0.3)); g.position.y = j; const b = Math.max(0, -j) * 9; ul = ur = -b; kl = kr = 2 * b; la[2] += Math.max(0, j) * 1.6; ra[2] -= Math.max(0, j) * 1.6; }
  if (st.act === 'caminar') { const p = t * 5.6; ul = 0.42 * Math.sin(p); ur = -ul; kl = 0.55 * Math.max(0, Math.cos(p)); kr = 0.55 * Math.max(0, -Math.cos(p)); la[1] = 0.42 * Math.sin(p); ra[1] = 0.42 * Math.sin(p); g.position.y = 0.018 * Math.abs(Math.cos(p)); g.position.x = 0.012 * Math.cos(p); hz = 0.03 * Math.cos(p); yaw = 0.05 * Math.sin(p); }
  if (st.act === 'cabeza') { hy = 0.50 * Math.sin(t * 4.2) * ss(0, 0.5, t % 4) * (1 - ss(2.2, 3, t % 4)); hx = 0.25 * Math.sin(t * 1.6); }
  if (st.act === 'viento') { w = 1; hy = -0.15; hz = -0.03; }
  g.rotation.y = yaw; bn('hips', 0, 0, 0); bn('spine', 0.01 * br, 0, 0); bn('neck', hx * 0.4, hy * 0.35, hz * 0.4); bn('head', hx * 0.6, hy * 0.65, hz * 0.6);
  bn('leftUpperArm', ...la); bn('rightUpperArm', ...ra); bn('leftLowerArm', 0, le, 0); bn('rightLowerArm', 0, re, 0); bn('leftUpperLeg', ul, 0, 0); bn('rightUpperLeg', ur, 0, 0); bn('leftLowerLeg', kl, 0, 0); bn('rightLowerLeg', kr, 0, 0);
  for (const f of ['Index', 'Middle', 'Ring', 'Little']) for (const j of ['Proximal', 'Intermediate', 'Distal']) { bn(`left${f}${j}`, 0, 0, -0.24); bn(`right${f}${j}`, 0, 0, 0.24); }
  vrm.expressionManager.setValue('blink', t % 4.1 < 0.12 ? 1 : 0); vrm.update(1 / 60); g.updateMatrixWorld(true);
  T.m.multiplyMatrices(headBone.matrixWorld, inv0); T.q.setFromRotationMatrix(T.m); T.yaw.setFromAxisAngle(V(0, 1, 0), yaw); balls.forEach((b) => b.move()); return w;
}
window.step = (dt) => { const n = Math.max(1, Math.round(dt * 60)); for (let i = 0; i < n; i++) { st.time += 1 / 60; const w = act(st.time); hairs[st.kind].step(T, st.level, w, st.time); } cap.matrix.copy(T.m); };
window.choose = (o) => { Object.assign(st, o); if ('act' in o || 'kind' in o) { if ('act' in o) st.time = 0; for (const k in hairs) hairs[k].grp.visible = k === st.kind; act(st.time); hairs[st.kind].reset(T); hairs[st.kind].draw(T); cap.matrix.copy(T.m); } ui(); };
window.look = (around, up, at, tall) => { const d = tall / 2 / Math.tan(10 * rad), a = around * rad, e = up * rad; orbit.target.set(...at); cam.position.set(at[0] + d * Math.sin(a) * Math.cos(e), at[1] + d * Math.sin(e), at[2] + d * Math.cos(a) * Math.cos(e)); orbit.update(); };
window.draw = () => { const right = V().setFromMatrixColumn(cam.matrixWorld, 0), up = V().setFromMatrixColumn(cam.matrixWorld, 1), dir = cam.position.clone().sub(orbit.target).normalize(); key.position.copy(orbit.target).addScaledVector(right, 0.42).addScaledVector(up, 0.52).addScaledVector(dir, 1); key.target.position.copy(orbit.target); U.light.value.set(0.35, 0.5, 0.8).normalize(); r.render(s, cam); };
window.size = (w, h, p = 1) => { r.setPixelRatio(p); r.setSize(w, h, false); cam.aspect = w / h; cam.updateProjectionMatrix(); };
const el = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };
const KINDS = { E: ['A+B · Largo', 'Forma propia que se conserva al moverse, en tres capas y con la textura de A.'], F: ['A+B · Corto', 'La misma técnica con otro corte.'], A: ['A · Mechones guiados', 'Hechos por nuestro generador siguiendo cómo están construidos los de Shino. Todo ajustable.'], B: ['B · Pelo de Shino', 'Sus mechones originales (licencia libre CC0) puestos en nuestra cabeza.'], C: ['C · Piezas grandes', 'Pocos mechones, gruesos y con aristas, como una figura.'], D: ['D · Tiras con textura', 'Láminas finas con el pelo pintado, como en videojuegos.'] };
const LEVELS = ['Suave', 'Medio', 'Completo'], ACTS = { quieto: 'Quieta', girar: 'Girar', cabeza: 'Cabeza', caminar: 'Caminar', saltar: 'Saltar', viento: 'Viento' };
const COLORS = [['#c0704f', '#e8b08a'], ['#2f3558', '#6a78c0'], ['#e6bf62', '#f6dfa0'], ['#d9d6e4', '#9fb0ee'], ['#3a2a30', '#8a4a5a'], ['#e58fa8', '#f8cdd6']];
function ui() {
  const row = (id, list, now, f) => document.querySelector(id).replaceChildren(...Object.entries(list).map(([k, t]) => el('button', { textContent: t, className: String(k) === String(now) ? 'on' : '', onclick: () => f(k) })));
  row('#kind', Object.fromEntries(Object.entries(KINDS).map(([k, t]) => [k, t[0]])), st.kind, (k) => window.choose({ kind: k }));
  row('#level', { ...LEVELS }, st.level, (k) => window.choose({ level: +k })); row('#act', ACTS, st.act, (k) => window.choose({ act: k }));
  document.querySelector('#color').replaceChildren(...COLORS.map(([a, b]) => el('button', { className: 'dot', style: `background:linear-gradient(${a},${b})`, onclick: () => { raw(U.col.value, a); raw(U.tip.value, b); } })));
  document.querySelector('#say').textContent = `${KINDS[st.kind][1]} ${hairs[st.kind].locks.length} mechones, ${Math.round(hairs[st.kind].tris / 100) / 10} mil triángulos.`;
}
window.ready = (async () => {
  const g = await loader.parseAsync(bytes.buffer, ''); vrm = g.userData.vrm; vrm.scene.traverse((o) => { if (o.isMesh) o.frustumCulled = false; }); s.add(vrm.scene); vrm.scene.updateMatrixWorld(true);
  const raw = (n) => vrm.humanoid.getRawBoneNode(n), at = (n) => raw(n).getWorldPosition(V()); headBone = raw('head'); inv0 = headBone.matrixWorld.clone().invert();
  const W = { o: V(...FRAME.o), h: FRAME.h }, P = (x, y, z) => V(x, y, z).multiplyScalar(W.h).add(W.o), h = W.h, up = raw('upperChest'), uc = at('upperChest'), sl = at('leftUpperArm'), sr = at('rightUpperArm'), nk = at('neck'), ch = at('chest');
  balls = [new Ball(headBone, P(0, 0.60, -0.30), P(0, 0.60, -0.40), 0.372 * h), new Ball(headBone, P(0, 0.34, -0.10), P(0, 0.40, -0.40), 0.30 * h), new Ball(raw('neck'), nk.clone(), P(0, 0.05, -0.33), 0.20 * h),
    new Ball(up, uc.clone().add(V(0.05, 0.02, 0.01)), uc.clone().add(V(-0.05, 0.02, 0.01)), 0.42 * h), new Ball(up, ch.clone().add(V(0.06, 0, 0.02)), ch.clone().add(V(-0.06, 0, 0.02)), 0.42 * h), new Ball(up, nk.clone().add(V(0.03, -0.02, 0)), sl.clone().add(V(0, -0.005, 0)), 0.23 * h), new Ball(up, nk.clone().add(V(-0.03, -0.02, 0)), sr.clone().add(V(0, -0.005, 0)), 0.23 * h)];
  for (const [k, f] of Object.entries({ E, F, A, B: Bb, C: Cc, D: Dd })) { hairs[k] = new Hair(f(), k === 'F' ? 'E' : k, W, balls); s.add(hairs[k].grp); }
  const c = mesh([{ pos: CAP.pos.flatMap((p) => [p[0] * 0.985, 0.5 + (p[1] - 0.5) * 0.985, -0.345 + (p[2] + 0.345) * 0.985]), uv: CAP.uv.flatMap((u) => [u[0], 0.3]), ts: CAP.pos.map(() => 0), tri: CAP.tri.filter((t) => t.every((i) => CAP.pos[i][1] > 0.36)).flat(), id: 0.3 }], 'B', W); cap = c.grp; cap.children[1].visible = false; cap.matrixAutoUpdate = false; s.add(cap);
  window.info = Object.fromEntries(Object.entries(hairs).map(([k, x]) => [k, [x.locks.length, x.tris]]));
  window.choose({ kind: 'E', act: 'girar' }); window.look(20, 2, [0, 1.36, 0.0], 0.95); document.querySelector('#wait').remove();
})();
if (!window.MANUAL) window.ready.then(() => {
  const fit = () => { const b = canvas.parentElement.getBoundingClientRect(); window.size(b.width, b.height, Math.min(devicePixelRatio, 2)); }; new ResizeObserver(fit).observe(canvas.parentElement); fit();
  let last = performance.now(), left = 0; r.setAnimationLoop(() => { const n = performance.now(); left += Math.min(0.06, (n - last) / 1000); last = n; const k = Math.floor(left * 60); if (k > 0) { window.step(k / 60); left -= k / 60; } orbit.update(); window.draw(); });
});
