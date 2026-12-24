// Pelo fino con tarjetas: cada mechón modelado es una guía; sobre una base oscura van tres capas de
// cintas con textura de mechoncitos, cada vez más ralas, que se cruzan y acaban en punta.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { VRMLoaderPlugin } from '@pixiv/three-vrm';
import { act, blow } from '../tools/actos.js';
const V = THREE.Vector3, loader = new GLTFLoader(); loader.register((p) => new VRMLoaderPlugin(p));
const rng = (s) => () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), mix = (a, b, t) => a + (b - a) * t, ss = (a, b, x) => { x = clamp((x - a) / (b - a)); return x * x * (3 - 2 * x); };
export const COLS = 8;

/** Atlas de 8 mechoncitos, de tupido a hebras sueltas. R altura (hueco 0, arriba 1), G tono de la hebra,
 *  B hacia qué lado mira, A dónde hay pelo. Con sus versiones pequeñas hechas a mano para que no se pierda. */
export function atlas(W = 2048, H = 2048) {
  const cw = W / COLS, R = rng(11), n = W * H, A = new Float32Array(n), Z = new Float32Array(n), G = new Float32Array(n), B = new Float32Array(n).fill(0.5);
  // hebras, haces, separación, ancho en píxeles, cuánto se juntan
  const KIND = [[230, 6, 0.40, 2.7], [210, 5, 0.40, 2.7], [220, 7, 0.40, 2.5], [110, 4, 0.36, 2.5], [96, 3, 0.34, 2.6], [40, 2, 0.26, 2.3], [30, 3, 0.36, 2.2], [11, 11, 0.42, 1.9]];
  KIND.forEach(([count, clumps, reach, px], col) => {
    const mid = (col + 0.5) * cw, C = Array.from({ length: clumps }, (_, i) => ({ x: (clumps === 1 ? 0 : ((i + 0.5) / clumps * 2 - 1)) * reach * (0.75 + 0.3 * R()), r: reach / Math.sqrt(clumps) * (0.75 + 0.6 * R()), a: (R() - 0.5) * 0.16, f: 1 + 1.6 * R(), p: 6.28 * R(), end: col < 3 ? 0.80 + 0.20 * R() : 0.72 + 0.28 * R(), z: 0.25 + 0.6 * R(), pull: (R() - 0.5) * 0.22 }));
    const L = Array.from({ length: count }, (_, i) => { const c = C[i % clumps], o = Math.sqrt(R()), stray = R() < 0.09; return { c, o, ph: 6.28 * R(), w: (R() < 0.5 ? -1 : 1) * (0.6 + 1.6 * R()), id: R(), start: 0.05 * R() * R(), end: stray ? 0.35 + 0.6 * R() : c.end * (1 - 0.16 * R() * R() - 0.05 * o), px: px * (0.75 + 0.55 * R()) * W / 2048, stray: stray ? (R() - 0.5) * 0.36 : 0, z: c.z + 0.30 * (R() - 0.5) }; }).sort((a, b) => a.z - b.z);
    for (const s of L) for (let y = Math.floor(s.start * H); y < Math.min(H, s.end * H); y++) {
      const t = y / H, c = s.c, k = t / c.end; // el haz se cierra hacia la punta
      const r = c.r * mix(1.15, 0.62, ss(0.05, 0.55, k)) * Math.pow(Math.max(0, 1 - Math.pow(k, 3.2)), 0.75), ang = s.ph + s.w * t * 3.0, off = s.o * Math.cos(ang);
      const x = mid + cw * (c.x * mix(1, 0.86, t) + c.pull * t * t + c.a * Math.sin(c.p + c.f * 3.1 * t) * t + r * off + s.stray * t * t);
      const deep = s.o * Math.sin(ang), z = clamp(0.5 * s.z + 0.32 + 0.26 * deep), w = s.px * 0.5 * (1 - 0.7 * Math.pow(clamp((t - s.start) / (s.end - s.start)), 6)) * Math.min(1, (t - s.start) * 40 + 0.3);
      const lo = x - w, hi = x + w, i0 = Math.max(Math.floor(lo), col * cw + 1), i1 = Math.min(Math.ceil(hi), (col + 1) * cw - 1);
      for (let i = i0; i < i1; i++) { const q = Math.min(i + 1, hi) - Math.max(i, lo); if (q <= 0) continue; const j = y * W + i, a = Math.min(1, q); A[j] += a * (1 - A[j]); Z[j] = mix(Z[j], z, a); G[j] = mix(G[j], s.id, a); B[j] = mix(B[j], 0.5 + 0.5 * clamp(off * 1.05, -1, 1), a); }
    }
  });
  // Donde no hay pelo se copia el color del vecino, para que los bordes no se oscurezcan.
  const levels = []; let w = W, h = H, a = A, z = Z, g = G, b = B;
  for (;;) {
    const d = new Uint8Array(w * h * 4); for (let i = 0; i < w * h; i++) { d[i * 4] = 255 * z[i]; d[i * 4 + 1] = 255 * g[i]; d[i * 4 + 2] = 255 * b[i]; d[i * 4 + 3] = 255 * clamp(a[i]); } levels.push({ data: d, width: w, height: h });
    if (w === 1 || h === 1) break; const w2 = w / 2, h2 = h / 2, a2 = new Float32Array(w2 * h2), z2 = new Float32Array(w2 * h2), g2 = new Float32Array(w2 * h2), b2 = new Float32Array(w2 * h2);
    for (let y = 0; y < h2; y++) for (let x = 0; x < w2; x++) { let sa = 0, sz = 0, sg = 0, sb = 0; for (const [i, j] of [[0, 0], [1, 0], [0, 1], [1, 1]]) { const k = (2 * y + j) * w + 2 * x + i, q = a[k] + 1e-4; sa += q; sz += z[k] * q; sg += g[k] * q; sb += b[k] * q; } const k = y * w2 + x; a2[k] = sa / 4; z2[k] = sz / sa; g2[k] = sg / sa; b2[k] = sb / sa; }
    w = w2; h = h2; a = a2; z = z2; g = g2; b = b2;
  }
  const t = new THREE.DataTexture(levels[0].data, W, H, THREE.RGBAFormat); t.mipmaps = levels; t.generateMipmaps = false; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.wrapS = t.wrapT = THREE.ClampToEdgeWrapping; t.needsUpdate = true; return t;
}

/** Los mechones del modelo como guías: por filas, el centro, el ancho, hacia fuera, y a qué huesos va. */
function guides(geo) {
  const P = geo.attributes.position, N = geo.attributes.normal, uv = geo.attributes.uv, ix = geo.index.array, n = P.count, par = new Int32Array(n).map((_, i) => i);
  const find = (i) => { while (par[i] !== i) i = par[i] = par[par[i]]; return i; }; for (let i = 0; i < ix.length; i += 3) { const a = find(ix[i]); par[find(ix[i + 1])] = a; par[find(ix[i + 2])] = find(a); }
  const parts = new Map(), first = new Map(); for (let i = 0; i < n; i++) { const r = find(i); parts.has(r) ? parts.get(r).push(i) : parts.set(r, [i]); } for (let i = 0; i < ix.length; i += 3) { const r = find(ix[i]); if (!first.has(r)) first.set(r, [ix[i], ix[i + 1], ix[i + 2]]); }
  const base = new Float32Array(n * 4), way = new Float32Array(n * 3), out = [], p = new V(), q = new V(), at = (i, o) => o.fromBufferAttribute(P, i), kinds = {}; let id = 0;
  for (const [r, list] of parts) {
    const f = first.get(r); if (!f) continue; list.sort((a, b) => a - b); const b0 = list[0], per = Math.max(...f) - Math.min(...f) - 1, rows = Math.floor(list.length / per); id++; if (rows < 2) continue;
    const kind = per <= 13 ? 'lock' : per === 41 ? (rows >= 17 ? 'bun' : 'cap') : per === 29 ? 'bun' : 'comb'; kinds[kind] = (kinds[kind] ?? 0) + 1;
    const loop = kind === 'lock' && at(b0, p).distanceTo(at(b0 + (rows - 1) * per, q)) < 1e-4;
    const strip = Math.floor(uv.getX(b0) * 8 + 1e-3);
    for (const v of list) { const k = v - b0, j = Math.min(rows - 1, Math.floor(k / per)), i = k % per, x = kind === 'cap' || kind === 'bun' ? (i / (per - 1) * 12) % 1 : (uv.getX(v) * 8) % 1, t = j / (rows - 1); base.set([x, t, kind === 'lock' ? 0 : kind === 'cap' ? 1 : kind === 'comb' ? 2 : 3, uv.getY(v)], v * 4); if (k < rows * per) { at(b0 + Math.min(rows - 1, j + 1) * per + i, p).sub(at(b0 + Math.max(0, j - 1) * per + i, q)); if (kind === 'cap') p.negate(); p.normalize().toArray(way, v * 3); } }
    if (kind === 'cap' || kind === 'bun') continue;
    const groups = kind === 'lock' ? [null] : Array.from({ length: Math.floor(per / 6) }, (_, i) => i * 6);
    for (const g0 of groups) {
      const G = { id: out.length, kind, strip, loop, rows: [], tight: kind === 'comb' || ((per === 9 || per === 7) && rows > 24 && (() => { let w = 0; for (let i = 0; i < per; i++) w = Math.max(w, at(b0 + (rows - 1) * per + i, p).distanceTo(at(b0 + (rows - 1) * per, q))); return w > 0.003; })()) || loop || per === 13 };
      for (let j = 0; j < rows; j++) { const b = b0 + j * per, c = new V(), nn = new V(), l = new V(), rr = new V();
        if (g0 === null) { let lo = 0, hi = 0; for (let i = 0; i < per - 1; i++) { c.add(at(b + i, p)); const u = (uv.getX(b + i) * 8) % 1; if (u < (uv.getX(b + lo) * 8) % 1) lo = i; if (u > (uv.getX(b + hi) * 8) % 1) hi = i; } c.divideScalar(per - 1); at(b + lo, l); at(b + hi, rr); const top = per <= 7 ? [1, 2] : [1, 2, 3, 4]; for (const i of top) nn.add(q.fromBufferAttribute(N, b + i)); }
        else { for (let i = 0; i < 6; i++) { c.add(at(b + g0 + i, p)); nn.add(q.fromBufferAttribute(N, b + g0 + i)); } c.divideScalar(6); at(b + g0, l); at(b + g0 + 5, rr); }
        const s = g0 === null ? b : b + g0 + 2, m = l.clone().lerp(rr, 0.5); G.rows.push({ c: m, across: rr.clone().sub(l).multiplyScalar(0.5), nn: nn.normalize(), high: g0 === null ? at(b + (per <= 7 ? 1 : 2), p).distanceTo(m) : Math.max(0, at(b + g0 + 2, p).add(at(b + g0 + 3, q)).multiplyScalar(0.5).sub(m).dot(nn)), s, v: uv.getY(s) }); }
      out.push(G); if (G.tight) for (const v of list) base[v * 4 + 2] = kind === 'comb' ? 2 : 4;
    }
  }
  geo.setAttribute('aBase', new THREE.BufferAttribute(base, 4)); geo.setAttribute('aWay', new THREE.BufferAttribute(way, 3)); return { out, kinds };
}

/** Las cintas. */
function cards(geo, G) {
  const SI = geo.attributes.skinIndex, SW = geo.attributes.skinWeight, pos = [], nrm = [], uv = [], card = [], way = [], si = [], sw = [], idx = [], R = rng(5);
  const at = (g, t) => { const m = g.rows.length - 1, x = clamp(t) * m, i = Math.min(m - 1, Math.floor(x)), f = x - i, a = g.rows[i], b = g.rows[i + 1]; const p = g.rows[Math.max(0, i - 1)].c, q = g.rows[Math.min(m, i + 2)].c, sp = (k) => { const P0 = p[k], P1 = a.c[k], P2 = b.c[k], P3 = q[k]; return P1 + 0.5 * f * (P2 - P0 + f * (2 * P0 - 5 * P1 + 4 * P2 - P3 + f * (3 * (P1 - P2) + P3 - P0))); };
    return { c: new V(sp('x'), sp('y'), sp('z')), across: a.across.clone().lerp(b.across, f), nn: a.nn.clone().lerp(b.nn, f).normalize(), high: mix(a.high, b.high, f), s: f < 0.5 ? a.s : b.s, v: mix(a.v, b.v, f), i, f }; };
  for (const g of G) {
    let long = 0; for (let i = 1; i < g.rows.length; i++) long += g.rows[i].c.distanceTo(g.rows[i - 1].c); const half = Math.max(...g.rows.map((r) => r.across.length())); if (long < 0.012 || half < 0.0012) continue; g.long = long;
    const slim = half < 0.007, n0 = slim ? 1 : Math.round(clamp(half / 0.0060, 2, 6)), under = g.strip === 0;
    // capa: cuántas, qué dibujos, ancho, alza, cuánto se apartan
    const plan = g.tight ? [[n0, [0, 1, 2], 1.5, 0.0003, 0.05], [Math.max(1, n0 - 1), [3, 4], 1.1, 0.0008, 0.12], [R() < 0.4 ? 1 : 0, [6, 7], 1.2, 0.0015, 0.5]] : [[n0, [0, 1, 2], 1.45, 0.0003, 0.22], [under ? 1 : n0, [3, 4, 0], 1.15, 0.0011, 0.50], [under ? 0 : Math.max(1, Math.round(n0 * 0.8)), [5, 6, 5], 1.0, 0.0020, 0.90], [under || half < 0.012 || long < 0.16 ? 0 : R() < 0.6 ? 1 : 0, [7], 1.5, 0.0022, 1.5]];
    plan.forEach(([count, kinds, wide, lift, loose], layer) => {
      for (let k = 0; k < count; k++) {
        const col = kinds[Math.floor(R() * kinds.length)], side = count === 1 ? (R() - 0.5) * 0.5 : ((k + 0.5) / count * 2 - 1) * 0.80 + (R() - 0.5) * 0.25, drift = (R() - 0.5) * loose, wave = (R() - 0.5) * 0.35 * loose, wp = 6.28 * R(), rnd = R(), flip = R() < 0.5;
        const t0 = g.loop || g.tight ? (layer ? 0.5 * R() * (g.loop ? 1 : 0.6) : 0) : layer === 0 ? 0 : layer === 3 ? 0.30 + 0.35 * R() : (layer === 1 ? 0.12 : 0.40) * R(), t1 = g.loop ? 1 : g.tight ? (layer === 2 ? t0 + 0.4 : 1) : layer === 0 ? 0.94 + 0.08 * R() : 0.80 + 0.26 * R();
        const w0 = Math.max(0.0032, half * wide / Math.max(1, count) * (layer === 3 ? count : 1)) * (0.8 + 0.4 * R()), rows = g.tight ? Math.max(6, Math.min(120, Math.round(g.rows.length * (t1 - t0)))) : Math.max(layer === 3 ? 12 : 6, Math.min(22, Math.round(long * (t1 - t0) / 0.018) + 3)), start = pos.length / 3; let prev = null; const line = [];
        for (let j = 0; j < rows; j++) line.push(at(g, mix(t0, t1, j / (rows - 1))));
        for (let j = 0; j < rows; j++) {
          const u = j / (rows - 1), t = mix(t0, t1, u), a = line[j], b = line[Math.min(rows - 1, j + 1)], z = line[Math.max(0, j - 1)], along = b.c.clone().sub(z.c); if (along.lengthSq() < 1e-14) along.set(0, -1, 0); along.normalize();
          const hw = a.across.length(), dir = hw > 1e-5 ? a.across.clone().divideScalar(hw) : (prev ?? new V(1, 0, 0)).clone(); dir.addScaledVector(along, -dir.dot(along)).normalize(); if (prev && prev.dot(dir) < 0 && hw < 2e-4) dir.negate(); prev = dir;
          const out = along.clone().cross(dir); if (out.dot(a.nn) < 0) out.negate(); out.normalize();
          // De lado a lado del mechón: sigue su bóveda, se aparta un poco y vuelve.
          const s = clamp(side + drift * u * u + wave * Math.sin(wp + 5 * u), layer === 3 ? -1.7 : -1.15, layer === 3 ? 1.7 : 1.15), dome = Math.sqrt(Math.max(0, 1 - Math.min(1, s * s))), reach = Math.max(hw, half * (g.tight ? 0 : 0.10) * ss(0.4, 1, t));
          const c = a.c.clone().addScaledVector(dir, s * reach).addScaledVector(out, a.high * dome * 0.96 + lift * (0.35 + 0.65 * Math.sin(Math.PI * Math.min(1, u * 1.15 + 0.08))) * (layer === 3 ? 0.4 + 2.4 * u * rnd : 1));
          if (t > 1) c.addScaledVector(along, (t - 1) * long);
          const w = w0 * mix(1, 0.78, u) * (g.tight ? 1 : mix(1, 0.62, ss(0.55, 1, t))) * Math.min(1, 0.55 + 3 * u + (g.tight ? 1 : 0)), nn = out.clone().multiplyScalar(0.55 + 0.45 * dome).addScaledVector(dir, 0.75 * s).normalize(), across = nn.clone().cross(along).normalize(); if (across.dot(dir) < 0) across.negate();
          for (let e = 0; e < 3; e++) { const x = e - 1, q = c.clone().addScaledVector(across, x * w).addScaledVector(nn, -x * x * w * 0.16); pos.push(q.x, q.y, q.z); const m = nn.clone().addScaledVector(across, 0.45 * x).normalize(); nrm.push(m.x, m.y, m.z); uv.push((col + 0.02 + 0.96 * (flip ? 1 - e / 2 : e / 2)) / COLS, g.tight ? mix(g.kind === 'comb' ? 0.0 : 0.04, 0.62, u) : mix(0.01, 0.995, u)); card.push(layer, rnd, a.v, flip ? 1 : 0); way.push(along.x, along.y, along.z); for (let i = 0; i < 4; i++) { si.push(SI.getComponent(a.s, i)); sw.push(SW.getComponent(a.s, i)); } }
          if (j) for (let e = 0; e < 2; e++) { const o = start + j * 3 + e; idx.push(o - 3, o - 2, o + 1, o - 3, o + 1, o); }
        }
      }
    });
  }
  const o = new THREE.BufferGeometry(), f = (n, a, k) => o.setAttribute(n, new THREE.BufferAttribute(new Float32Array(a), k)); f('position', pos, 3); f('normal', nrm, 3); f('uv', uv, 2); f('aCard', card, 4); f('aWay', way, 3); f('skinWeight', sw, 4); o.setAttribute('skinIndex', new THREE.BufferAttribute(new Uint16Array(si), 4)); o.setIndex(idx); return o;
}

const HEAD = `
#include <common>
#include <skinning_pars_vertex>
attribute vec3 aWay; uniform mat4 sun; varying vec3 vN, vT, vP; varying vec4 vSun; varying vec2 vUv;
#ifdef CARD
attribute vec4 aCard; varying vec4 vCard;
#else
attribute vec4 aBase; varying vec4 vCard; uniform float sink;
#endif
void main() {
  #include <skinbase_vertex>
  #include <beginnormal_vertex>
  #include <skinnormal_vertex>
  mat4 sm = bindMatrixInverse * (skinWeight.x * boneMatX + skinWeight.y * boneMatY + skinWeight.z * boneMatZ + skinWeight.w * boneMatW) * bindMatrix; vec4 way = sm * vec4(aWay, 0.0);
  #include <begin_vertex>
  #ifdef CARD
  vCard = aCard; vUv = uv;
  #else
  vCard = aBase; vUv = uv; transformed -= normalize(normal) * sink * (aBase.z > 1.5 ? 1.7 : 1.0);
  #endif
  #include <skinning_vertex>
  vec4 w = modelMatrix * vec4(transformed, 1.0); vN = normalize(mat3(modelMatrix) * objectNormal); vT = mat3(modelMatrix) * way.xyz; vP = w.xyz; vSun = sun * w; gl_Position = projectionMatrix * viewMatrix * w;
}`;
const COVER = `
#include <common>
uniform sampler2D atlas; uniform float frame, airy, live; varying vec4 vCard; varying vec3 vN, vT, vP; varying vec4 vSun; varying vec2 vUv; vec4 tx;
float h21(vec2 p) { vec3 a = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); a += dot(a, a.yzx + 33.33); return fract((a.x + a.y) * a.z); }
float cover() {
#ifdef CARD
  tx = texture2D(atlas, vUv, -0.7); if (vCard.x > 0.5) tx.a *= smoothstep(0.0, 0.09, vUv.y + 0.03 * (tx.g - 0.5)); return clamp(tx.a * 1.25, 0.0, 1.0) * mix(1.0, mix(1.0, 0.35, vCard.x / 3.0), clamp(airy - 1.0, 0.0, 1.0));
#else
  // La base: el mismo mechón, tupido y en sombra; clarea en las puntas y en el nacimiento.
  float x = vCard.x, t = vCard.y, k = vCard.z;
  // Rapado: pelo muy corto que deja ver la piel.
  if (k > 0.5 && k < 1.5 && vUv.x < 0.124) { tx = vec4(0.75, 0.35, 0.5, 1.0); return smoothstep(0.0, 0.22, t) * (0.34 + 0.34 * h21(floor(vP.xy * 1500.0) + floor(vP.z * 1500.0))); }
  tx = texture2D(atlas, vec2((floor(mod(vUv.x * 8.0, 3.0)) + 0.14 + 0.72 * x) / 8.0, 0.06 + 0.5 * t), -0.7);
  float solid = k > 3.5 ? 1.0 : k < 0.5 ? smoothstep(0.86, 0.55, t * mix(0.9, 1.12, clamp(airy - 0.5, 0.0, 1.0))) * smoothstep(0.0, 0.12, min(x, 1.0 - x) + 0.05) : k < 1.5 ? smoothstep(0.03, 0.17, t) : k < 2.5 ? smoothstep(0.03, 0.18, t) : 1.0;
  return max(solid, tx.a * smoothstep(1.0, 0.8, t) * (k > 0.5 && k < 2.5 ? step(0.35 * smoothstep(0.10, 0.0, t) + 0.5 * smoothstep(0.03, 0.0, t), tx.g) : 1.0));
#endif
}`;
const HASH = `
  float ign = fract(52.9829189 * fract(dot(gl_FragCoord.xy + 5.588238 * mod(frame, 64.0), vec2(0.06711056, 0.00583715)))); ign = fract(ign + h21(gl_FragCoord.xy + vCard.xy * 57.0));
  a = mix(a, smoothstep(0.22, 0.78, a), live); if (a < 0.02 || a <= ign) discard;`;
const FRAG = COVER + `
uniform sampler2D depth; uniform vec3 color, tips, key, back, keyC, backC, skyC, groundC; uniform float reach, toon, shine;
float thick(vec3 p, float r, float s) { float d = texture2D(depth, p.xy + r * vec2(h21(gl_FragCoord.xy + frame + s) - 0.5, h21(gl_FragCoord.yx - frame - s) - 0.5)).r; return max(0.0, p.z - d - 0.0022); }
float strand(vec3 T, vec3 H, float e) { float c = dot(T, H); return smoothstep(-1.0, 0.0, c) * pow(max(0.0, 1.0 - c * c), 0.5 * e); }
void main() {
  float a = cover(); ${HASH}
  float high = tx.r, id = tx.g, side = tx.b * 2.0 - 1.0; vec3 N = normalize(vN), E = normalize(cameraPosition - vP), T = normalize(vT);
#ifdef CARD
  float layer = vCard.x, rnd = vCard.y, vv = vCard.z; if (vCard.w > 0.5) side = -side;
#else
  float layer = vCard.z > 1.5 ? 0.0 : -1.0, rnd = 0.4, vv = vCard.w; if (layer < 0.0) high *= 0.5;
#endif
  bool inside = dot(N, E) < 0.0; if (inside) N = -N; vec3 B = normalize(cross(N, T));
  float far = vv > 0.45 ? (0.995 - vv) / 0.545 * 1.2 : 1.2 + (0.45 - vv) / 0.45 * 6.0;
  // Color: raíz honda, puntas, cada mechoncito y cada hebra con su tono, y alguna hebra clara.
  vec3 c = mix(color, tips, smoothstep(reach * 0.40, reach * 0.97, far) * 0.85); c *= mix(0.86, 1.12, rnd); c *= mix(0.86, 1.14, id); c = mix(c, c * vec3(1.16, 1.02, 0.86) * 1.22, smoothstep(0.86, 0.97, id) * 0.7); c = mix(c, c * vec3(1.08, 0.97, 0.88), fract(rnd * 7.3) * 0.5); c *= mix(0.62, 1.0, smoothstep(0.02, 0.42, far));
  // Sombra propia: lo que hay por encima, y el fondo del mechoncito.
  float hollow = mix(0.40, 1.0, smoothstep(0.08, 0.52, high)) * (layer < 0.0 ? 0.36 : layer < 0.5 ? 0.80 : layer < 1.5 ? 0.98 : 1.10); if (layer > 2.5) hollow = 0.95; if (inside) hollow *= 0.6;
  vec3 p = vSun.xyz / vSun.w * 0.5 + 0.5; float th = (thick(p, 0.003, 0.0) + thick(p, 0.008, 3.0) + thick(p, 0.015, 7.0)) / 3.0, lit = exp(-th * 62.0) * 0.88 + 0.12 * exp(-th * 9.0);
  vec3 n2 = normalize(N + B * side * 0.50); float nl = dot(n2, key), dif = mix(0.25, 1.0, clamp(nl, 0.0, 1.0) * 0.8 + 0.2 * clamp(nl * 0.5 + 0.5, 0.0, 1.0)); // 0,25 a 1 (Scheuermann)
  // Dos brillos corridos a lo largo de la hebra: el blanco hacia la raíz, el del color del pelo hacia la punta, rotos hebra a hebra.
  vec3 H = normalize(key + E); float jit = (id - 0.5) * 0.34 + (rnd - 0.5) * 0.16 + side * 0.05;
  float s1 = strand(normalize(T + N * (-0.12 + jit)), H, 190.0), s2 = strand(normalize(T + N * (0.10 + jit * 0.9)), H, 22.0), up = smoothstep(-0.05, 0.45, dot(N, key));
  float glint = smoothstep(0.35, 0.95, fract(id * 5.7 + rnd * 3.1));
  float cel = smoothstep(0.42, 0.50, dif * lit); vec3 light = keyC * mix(dif * lit, mix(0.42, 1.0, cel), toon); vec3 sky = mix(groundC, skyC, 0.5 + 0.5 * n2.y);
  vec3 o = c * (light + sky) * mix(hollow, mix(0.72, 1.0, hollow), toon * 0.8);
  vec3 spec = keyC * lit * up * hollow * shine * (s1 * mix(0.14, 0.80, id * id) * mix(vec3(1.0, 0.96, 0.90), c * 3.0, 0.45) + s2 * mix(0.75, 1.5, glint) * (c * 1.5 + 0.018)); o += mix(spec, spec * 0.75, toon);
  float rim = pow(1.0 - clamp(dot(N, E), 0.0, 1.0), 3.0); o += backC * hollow * c * rim * 0.9 * clamp(dot(N, back) + 0.45, 0.0, 1.0) + backC * hollow * strand(T, normalize(back + E), 60.0) * rim * c * 0.9;
  o = mix(o, 1.0 - exp(-o * 1.08), smoothstep(0.35, 1.1, max(o.r, max(o.g, o.b)))); gl_FragColor = vec4(o, 1.0);
}`;
const DEEP = COVER + `void main() { float a = cover(); ${HASH} gl_FragColor = vec4(gl_FragCoord.z, 0.0, 0.0, 1.0); }`;
// La sombra del pelo sobre la piel, que lo asienta en la cara.
const SKINV = `
#include <common>
#include <skinning_pars_vertex>
uniform mat4 sun; varying vec4 vSun; varying vec3 vN; void main() {
  #include <skinbase_vertex>
  #include <beginnormal_vertex>
  #include <skinnormal_vertex>
  #include <begin_vertex>
  #include <skinning_vertex>
  vec4 w = modelMatrix * vec4(transformed, 1.0); vSun = sun * w; vN = objectNormal; gl_Position = projectionMatrix * viewMatrix * w; }`;
const SKINF = `
#include <common>
uniform sampler2D depth; uniform float frame, toon; varying vec4 vSun; varying vec3 vN; float h21(vec2 p) { vec3 a = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); a += dot(a, a.yzx + 33.33); return fract((a.x + a.y) * a.z); }
void main() { vec3 p = vSun.xyz / vSun.w * 0.5 + 0.5; float s = 0.0; for (int i = 0; i < 4; i++) { float f = float(i) * 3.7; float d = texture2D(depth, p.xy + 0.011 * vec2(h21(gl_FragCoord.xy + frame + f) - 0.5, h21(gl_FragCoord.yx - frame - f) - 0.5)).r; s += step(d + 0.003, p.z) * exp(-max(0.0, p.z - d - 0.010) * 34.0) * 0.25; }
  gl_FragColor = vec4(mix(vec3(1.0), vec3(0.80, 0.58, 0.56), s * 0.95), 1.0); }`;

let sheet;
export async function make(renderer, url, o = {}) {
  const g = await loader.loadAsync(url), vrm = g.userData.vrm, scene = new THREE.Scene(); scene.background = new THREE.Color(o.back ?? 0xdfe4ee); scene.add(vrm.scene);
  const key = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62); scene.add(key, key.target, new THREE.AmbientLight(0xffffff, Math.PI * 0.36));
  let hair, face, toon = [], other = []; vrm.scene.traverse((m) => { if (!m.isMesh) return; m.frustumCulled = false; const n = [].concat(m.material).map((x) => x.name).join(' '); if (/^hair( |$)/.test(n)) { toon.push(m); hair ??= m; } else { other.push(m); if (/^face( |$)/.test(n)) face ??= m; } });
  const { out, kinds } = guides(hair.geometry), ribbons = cards(hair.geometry, out); sheet ??= atlas(o.size ?? 2048, o.size ?? 2048); sheet.anisotropy = renderer.capabilities.getMaxAnisotropy();
  let reach = 2.2; { const uv = hair.geometry.attributes.uv; for (let i = 0; i < uv.count; i++) { const w = uv.getY(i); if (w < 0.45) reach = Math.max(reach, 1.2 + (0.45 - w) / 0.45 * 6); } }
  const sunCam = new THREE.OrthographicCamera(-0.33, 0.33, 0.45, -0.45, 1.0, 2.0), sunRT = new THREE.WebGLRenderTarget(1024, 1400, { type: THREE.HalfFloatType, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter }), C = (r, g, b) => ({ value: new THREE.Color(r, g, b) });
  const shared = { atlas: { value: sheet }, frame: { value: 0 }, airy: { value: 1 }, toon: { value: o.toon ?? 0 }, shine: { value: 1 }, live: { value: 0 }, sink: { value: 0.0009 }, sun: { value: new THREE.Matrix4() }, depth: { value: sunRT.texture }, color: { value: new THREE.Color(o.color) }, tips: { value: new THREE.Color(o.tips) }, key: { value: new V() }, back: { value: new V() }, keyC: C(2.05, 1.94, 1.78), backC: C(1.1, 1.2, 1.45), skyC: C(0.70, 0.73, 0.82), groundC: C(0.42, 0.34, 0.32), reach: { value: reach } };
  const mk = (f, d) => new THREE.ShaderMaterial({ vertexShader: HEAD, fragmentShader: f, uniforms: shared, side: THREE.DoubleSide, defines: d }), shells = [[hair.geometry, {}], [ribbons, { CARD: 1 }]].map(([geo, d]) => { const m = new THREE.SkinnedMesh(geo, mk(FRAG, d)); m.bind(hair.skeleton, hair.bindMatrix); m.frustumCulled = false; m.userData = { look: m.material, deep: mk(DEEP, d) }; hair.parent.add(m); return m; });
  const shade = new THREE.SkinnedMesh(face.geometry, new THREE.ShaderMaterial({ vertexShader: SKINV, fragmentShader: SKINF, uniforms: shared, blending: THREE.MultiplyBlending, transparent: true, premultipliedAlpha: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -2 })); shade.bind(face.skeleton, face.bindMatrix); shade.frustumCulled = false; shade.renderOrder = 1; face.parent.add(shade);
  const api = { vrm, scene, kinds: { ...kinds, cintas: ribbons.index.count / 3 }, shared, shells, mode: 'fino', set(mode) { api.mode = mode; for (const m of toon) m.visible = mode === 'anime'; for (const s of [...shells, shade]) s.visible = mode !== 'anime'; },
    light(cam, at) { const r = new V().setFromMatrixColumn(cam.matrixWorld, 0), u = new V().setFromMatrixColumn(cam.matrixWorld, 1), f = new V().setFromMatrixColumn(cam.matrixWorld, 2); key.position.copy(at).addScaledVector(r, 0.42).addScaledVector(u, 0.95).addScaledVector(f, 0.75); key.target.position.copy(at); shared.key.value.copy(key.position).sub(at).normalize(); shared.back.value.copy(r).multiplyScalar(-0.75).addScaledVector(u, 0.55).addScaledVector(f, -0.65).normalize(); sunCam.position.copy(at).addScaledVector(shared.key.value, 1.5); sunCam.up.copy(u); sunCam.lookAt(at); sunCam.updateMatrixWorld(); shared.sun.value.multiplyMatrices(sunCam.projectionMatrix, sunCam.matrixWorldInverse); },
    draw(cam, target = null) {
      if (api.mode !== 'anime') { const vis = other.map((m) => m.visible), bg = scene.background; other.forEach((m) => { m.visible = false; }); shade.visible = false; scene.background = new THREE.Color(0xffffff); shells.forEach((m) => { m.material = m.userData.deep; }); renderer.setRenderTarget(sunRT); renderer.render(scene, sunCam); other.forEach((m, i) => { m.visible = vis[i]; }); scene.background = bg; shade.visible = true; shells.forEach((m) => { m.material = m.userData.look; }); }
      renderer.setRenderTarget(target); renderer.render(scene, cam);
    } };
  api.set('fino'); return api;
}

/** Imagen fija: muchas pasadas con ruido distinto, que juntas dan la transparencia exacta. */
export function still(renderer, api, { w, h, around = 0, up = 0, at, tall, n = 32, toon = 0, airy = 1, shine = 1 }) {
  api.shared.toon.value = toon; api.shared.airy.value = airy; api.shared.shine.value = shine;
  renderer.setPixelRatio(1); renderer.setSize(w, h, false); const cam = new THREE.PerspectiveCamera(14, w / h, 0.05, 40), c = new V(...at), d = tall / 2 / Math.tan(7 * Math.PI / 180), a = around * Math.PI / 180, e = up * Math.PI / 180;
  cam.position.set(c.x + d * Math.sin(a) * Math.cos(e), c.y + d * Math.sin(e), c.z + d * Math.cos(a) * Math.cos(e)); cam.lookAt(c); cam.updateMatrixWorld(); api.light(cam, c);
  const rt = new THREE.WebGLRenderTarget(w, h, { type: THREE.FloatType }), px = new Float32Array(w * h * 4), sum = new Float32Array(w * h * 4);
  for (let i = 0; i < n; i++) { api.shared.frame.value = i; const hal = (b, k) => { let f = 1, r = 0; for (; k > 0; k = Math.floor(k / b)) { f /= b; r += f * (k % b); } return r; }; cam.setViewOffset(w, h, hal(2, i + 1) - 0.5, hal(3, i + 1) - 0.5, w, h); api.draw(cam, rt); renderer.readRenderTargetPixels(rt, 0, 0, w, h, px); for (let j = 0; j < px.length; j++) sum[j] += px[j]; }
  renderer.setRenderTarget(null); rt.dispose();
  const out = document.createElement('canvas'); out.width = w; out.height = h; const x = out.getContext('2d'), im = x.createImageData(w, h);
  for (let y = 0; y < h; y++) for (let i = 0; i < w; i++) for (let k = 0; k < 4; k++) { const v = clamp(sum[((h - 1 - y) * w + i) * 4 + k] / n); im.data[(y * w + i) * 4 + k] = k === 3 ? 255 : 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055); }
  x.putImageData(im, 0, 0); return out;
}
export { THREE, act, blow };
