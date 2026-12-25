// De los mechones modelados al pelo fino: guías suaves, mechoncitos en tres niveles hechos con cintas,
// hebras sueltas de verdad y la sombra que cada punto recibe del pelo que tiene alrededor.
import * as THREE from 'three';
const V = THREE.Vector3;
export const COLS = 16;
export const rng = (s) => () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
export const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), mix = (a, b, t) => a + (b - a) * t, ss = (a, b, x) => { x = clamp((x - a) / (b - a)); return x * x * (3 - 2 * x); };
/** Vaivén suave y repetible, de -1 a 1. */
const sway = (seed) => { const h = (i) => { let x = Math.imul((i | 0) + seed * 7919 + 13, 0x45d9f3b); x = Math.imul(x ^ x >>> 16, 0x45d9f3b); return ((x ^ x >>> 16) >>> 0) / 2147483648 - 1; }; return (x) => { const i = Math.floor(x), f = x - i, u = f * f * (3 - 2 * f); return mix(h(i), h(i + 1), u); }; };

/** Atlas de 16 mechoncitos dibujados hebra a hebra, de tupidos a ralos. Cada uno se divide en haces y cada
 *  haz en hacecillos (un tercio de su tamaño), que se retuercen y se cierran a distinta altura.
 *  R altura, G tono de la hebra, B hacia qué lado mira, A cuánto pelo hay. */
export function atlas(W = 4096, H = 2048) {
  const cw = W / COLS, R = rng(23), n = W * H, A = new Float32Array(n), Z = new Float32Array(n), G = new Float32Array(n).fill(0.5), B = new Float32Array(n).fill(0.5);
  for (let col = 0; col < COLS; col++) {
    const kind = col < 5 ? 0 : col < 10 ? 1 : col < 14 ? 2 : 3, count = [270, 130, 52, 16][kind], big = [5, 4, 2 + (col & 1), 3][kind], reach = [0.42, 0.37, 0.27, 0.40][kind], mid = (col + 0.5) * cw, S = [];
    for (let k = 0; k < big; k++) {
      const x0 = (big === 1 ? 0 : (k + 0.5) / big * 2 - 1) * reach * (0.80 + 0.25 * R()), r0 = reach / Math.sqrt(big) * (0.80 + 0.5 * R()), end = [0.90, 0.80, 0.74, 0.78][kind] + (kind ? 0.24 : 0.10) * R(), sw = sway(col * 31 + k), z0 = 0.30 + 0.45 * R(), pull = (R() - 0.5) * 0.20;
      const small = kind === 3 ? 1 : 3 + Math.floor(3 * R());
      for (let q = 0; q < small; q++) {
        const a0 = 6.28 * R(), d0 = Math.sqrt(R()) * 0.72, r1 = r0 * 0.40 * (0.8 + 0.5 * R()), tw = (R() < 0.5 ? -1 : 1) * (0.5 + 1.3 * R()), e1 = end * (1 - 0.13 * R()), sw1 = sway(col * 97 + k * 11 + q), m = Math.max(2, Math.round(count / big / small));
        for (let i = 0; i < m; i++) { const stray = R() < 0.07; S.push({ x0, r0, end, sw, pull, a0, d0, r1, tw, e1, sw1, o: Math.sqrt(R()), ph: 6.28 * R(), w: (R() - 0.5) * 5, id: R(), start: (kind ? 0.13 : 0.035) * Math.pow(R(), 1.6), stop: stray ? 0.4 + 0.55 * R() : e1 * (1 - 0.10 * R() * R()), out: stray ? (R() - 0.5) * 0.30 : 0, px: (1.55 + 0.95 * R()) * (kind === 3 ? 0.85 : 1) * W / 4096, z: z0 + 0.22 * (R() - 0.5), fr: sway(col * 1009 + S.length) }); }
      }
    }
    S.sort((a, b) => a.z - b.z);
    for (const s of S) for (let y = Math.floor(s.start * H); y < Math.min(H, s.stop * H); y++) {
      const t = y / H, k = t / s.end, k1 = t / s.e1, close = Math.pow(Math.max(0, 1 - Math.pow(k, 3.4)), 0.7), close1 = Math.pow(Math.max(0, 1 - Math.pow(k1, 4.5)), 0.8);
      const R0 = s.r0 * mix(1.10, 0.80, ss(0.05, 0.6, k)) * close, a1 = s.a0 + s.tw * t * 2.4, R1 = s.r1 * mix(1.5, 0.75, ss(0.02, 0.45, k1)) * close1, a2 = s.ph + s.w * t;
      const cx = s.d0 * Math.cos(a1) * R0, cz = s.d0 * Math.sin(a1), sx = s.o * Math.cos(a2) * R1, sz = s.o * Math.sin(a2);
      const x = mid + cw * (s.x0 * mix(1, 0.88, t) + s.pull * t * t + 0.035 * s.sw(t * 3.0) * t + 0.016 * s.sw1(t * 6.0) + cx + sx + 0.006 * s.fr(t * 14.0) + s.out * t * t);
      const z = clamp(0.46 * s.z + 0.30 + 0.17 * cz + 0.15 * sz), age = clamp((t - s.start) / (s.stop - s.start)), w = s.px * 0.5 * (1 - 0.65 * Math.pow(age, 5)) * Math.min(1, age * 14 + 0.35);
      const lo = x - w, hi = x + w, i0 = Math.max(Math.floor(lo), col * cw + 2), i1 = Math.min(Math.ceil(hi), (col + 1) * cw - 2), side = 0.5 + 0.5 * clamp((sx / Math.max(1e-4, s.r1) * 0.55 + cx / Math.max(1e-4, s.r0) * 0.75), -1, 1);
      for (let i = i0; i < i1; i++) { const q = Math.min(i + 1, hi) - Math.max(i, lo); if (q <= 0) continue; const j = y * W + i, a = Math.min(1, q); A[j] += a * (1 - A[j]); Z[j] = mix(Z[j], z, a); G[j] = mix(G[j], s.id, a); B[j] = mix(B[j], side, a); }
    }
  }
  // Las versiones pequeñas promedian según cuánto pelo hay, para que las hebras no se pierdan ni se ensucien.
  const levels = []; let w = W, h = H, a = A, z = Z, g = G, b = B;
  for (;;) {
    const d = new Uint8Array(w * h * 4); for (let i = 0; i < w * h; i++) { d[i * 4] = 255 * z[i]; d[i * 4 + 1] = 255 * g[i]; d[i * 4 + 2] = 255 * b[i]; d[i * 4 + 3] = 255 * clamp(a[i]); } levels.push({ data: d, width: w, height: h });
    if (w <= COLS || h === 1) break; const w2 = w / 2, h2 = h / 2, N2 = w2 * h2, a2 = new Float32Array(N2), z2 = new Float32Array(N2), g2 = new Float32Array(N2), b2 = new Float32Array(N2);
    for (let y = 0; y < h2; y++) for (let x = 0; x < w2; x++) { const k0 = 2 * y * w + 2 * x, K = [k0, k0 + 1, k0 + w, k0 + w + 1]; let sa = 0, sz = 0, sg = 0, sb = 0; for (let e = 0; e < 4; e++) { const k = K[e], q = a[k] + 1e-4; sa += q; sz += z[k] * q; sg += g[k] * q; sb += b[k] * q; } const k = y * w2 + x; a2[k] = sa / 4; z2[k] = sz / sa; g2[k] = sg / sa; b2[k] = sb / sa; }
    w = w2; h = h2; a = a2; z = z2; g = g2; b = b2;
  }
  // three pide la cadena completa.
  while (w > 1 || h > 1) { w = Math.max(1, w >> 1); h = Math.max(1, h >> 1); levels.push({ data: new Uint8Array(w * h * 4).fill(140), width: w, height: h }); }
  const t = new THREE.DataTexture(levels[0].data, W, H, THREE.RGBAFormat); t.mipmaps = levels; t.generateMipmaps = false; t.minFilter = THREE.LinearMipmapLinearFilter; t.magFilter = THREE.LinearFilter; t.wrapS = t.wrapT = THREE.ClampToEdgeWrapping; t.needsUpdate = true; return t;
}

/** Los mechones del modelo como guías. */
export function guides(geo) {
  const P = geo.attributes.position, N = geo.attributes.normal, uv = geo.attributes.uv, SI = geo.attributes.skinIndex, SW = geo.attributes.skinWeight, ix = geo.index.array, n = P.count, par = new Int32Array(n).map((_, i) => i);
  const find = (i) => { while (par[i] !== i) i = par[i] = par[par[i]]; return i; }; for (let i = 0; i < ix.length; i += 3) { const a = find(ix[i]); par[find(ix[i + 1])] = a; par[find(ix[i + 2])] = find(a); }
  const parts = new Map(), first = new Map(); for (let i = 0; i < n; i++) { const r = find(i); parts.has(r) ? parts.get(r).push(i) : parts.set(r, [i]); } for (let i = 0; i < ix.length; i += 3) { const r = find(ix[i]); if (!first.has(r)) first.set(r, [ix[i], ix[i + 1], ix[i + 2]]); }
  const base = new Float32Array(n * 4), way = new Float32Array(n * 3), out = [], p = new V(), q = new V(), at = (i, o) => o.fromBufferAttribute(P, i), kinds = {}, skin = (i) => { const o = []; for (let e = 0; e < 4; e++) { const w = SW.getComponent(i, e); if (w > 0) o.push([SI.getComponent(i, e), w]); } return o; };
  for (const [r, list] of parts) {
    const f = first.get(r); if (!f) continue; list.sort((a, b) => a - b); const b0 = list[0], per = Math.max(...f) - Math.min(...f) - 1, rows = Math.floor(list.length / per); if (rows < 2) continue;
    const kind = per <= 13 ? 'lock' : per === 41 ? (rows >= 17 ? 'bun' : 'cap') : per === 29 || per === 15 ? 'bun' : 'comb'; kinds[kind] = (kinds[kind] ?? 0) + 1;
    const loop = kind === 'lock' && at(b0, p).distanceTo(at(b0 + (rows - 1) * per, q)) < 1e-4, strip = Math.floor(uv.getX(b0) * 8 + 1e-3);
    let fat = 0; if (kind === 'lock') for (let i = 0; i < per; i++) fat = Math.max(fat, at(b0 + (rows - 1) * per + i, p).distanceTo(at(b0 + (rows - 1) * per, q)));
    const tight = kind === 'comb' || loop || per === 13 || ((per === 9 || per === 7) && rows > 24 && fat > 0.003);
    for (const v of list) { const k = v - b0, j = Math.min(rows - 1, Math.floor(k / per)), i = k % per, x = kind === 'cap' || kind === 'bun' ? (i / (per - 1) * 14) % 1 : (uv.getX(v) * 8) % 1; base.set([x, j / (rows - 1), kind === 'cap' ? 1 : kind === 'comb' ? 2 : kind === 'bun' ? 3 : tight ? 4 : 0, uv.getY(v)], v * 4); if (k < rows * per) { at(b0 + Math.min(rows - 1, j + 1) * per + i, p).sub(at(b0 + Math.max(0, j - 1) * per + i, q)); if (kind === 'cap') p.negate(); p.normalize().toArray(way, v * 3); } }
    if (kind === 'cap' || kind === 'bun') continue;
    for (const g0 of kind === 'lock' ? [null] : Array.from({ length: Math.floor(per / 6) }, (_, i) => i * 6)) {
      const G = { id: out.length, kind, strip, loop, tight, plait: kind === 'lock' && tight, rows: [] };
      for (let j = 0; j < rows; j++) { const b = b0 + j * per, nn = new V(), l = new V(), rr = new V(); let hi2;
        if (g0 === null) { let lo = 0, hi = 0; for (let i = 0; i < per - 1; i++) { const u = (uv.getX(b + i) * 8) % 1; if (u < (uv.getX(b + lo) * 8) % 1) lo = i; if (u > (uv.getX(b + hi) * 8) % 1) hi = i; } at(b + lo, l); at(b + hi, rr); for (const i of per <= 7 ? [1, 2] : [1, 2, 3, 4]) nn.add(q.fromBufferAttribute(N, b + i)); hi2 = at(b + (per <= 7 ? 1 : 2), new V()); }
        else { for (let i = 0; i < 6; i++) nn.add(q.fromBufferAttribute(N, b + g0 + i)); at(b + g0, l); at(b + g0 + 5, rr); hi2 = at(b + g0 + 2, new V()).add(at(b + g0 + 3, q)).multiplyScalar(0.5); }
        nn.normalize(); const m = l.clone().lerp(rr, 0.5), s = g0 === null ? b : b + g0 + 2; G.rows.push({ c: m, across: rr.clone().sub(l).multiplyScalar(0.5), nn, high: Math.max(0, hi2.sub(m).dot(nn)), skin: skin(s), v: uv.getY(s) }); }
      // Suavizado: una guía sin quiebros, salvo en las trenzas, que ya son suaves.
      if (!tight) for (let r = 0; r < 2; r++) { const c = G.rows.map((x) => x.c.clone()); for (let j = 1; j < rows - 1; j++) G.rows[j].c.lerp(c[j - 1].clone().add(c[j + 1]).multiplyScalar(0.5), 0.5); }
      G.long = 0; for (let i = 1; i < rows; i++) G.long += G.rows[i].c.distanceTo(G.rows[i - 1].c); G.half = Math.max(...G.rows.map((x) => x.across.length())); out.push(G);
    }
  }
  geo.setAttribute('aBase', new THREE.BufferAttribute(base, 4)); geo.setAttribute('aWay', new THREE.BufferAttribute(way, 3)); return { out, kinds };
}

const crs = (a, b, c, d, f) => b + 0.5 * f * (c - a + f * (2 * a - 5 * b + 4 * c - d + f * (3 * (b - c) + d - a)));
/** Un punto de la guía: dónde, a lo ancho, hacia fuera, y sus huesos mezclados. */
function sample(g, t) {
  const m = g.rows.length - 1, x = clamp(t) * m, i = Math.min(m - 1, Math.floor(x)), f = x - i, a = g.rows[i], b = g.rows[i + 1], p = g.rows[Math.max(0, i - 1)], q = g.rows[Math.min(m, i + 2)], w = new Map();
  for (const [k, v] of a.skin) w.set(k, (w.get(k) ?? 0) + v * (1 - f)); for (const [k, v] of b.skin) w.set(k, (w.get(k) ?? 0) + v * f);
  return { c: new V(crs(p.c.x, a.c.x, b.c.x, q.c.x, f), crs(p.c.y, a.c.y, b.c.y, q.c.y, f), crs(p.c.z, a.c.z, b.c.z, q.c.z, f)), across: a.across.clone().lerp(b.across, f), nn: a.nn.clone().lerp(b.nn, f).normalize(), high: mix(a.high, b.high, f), v: mix(a.v, b.v, f), skin: [...w].filter((e) => e[1] > 1e-3).sort((u, v) => v[1] - u[1]).slice(0, 4) };
}
/** La guía en pasos, con un marco que no gira de golpe. */
function trail(g, t0, t1, n) {
  const L = Array.from({ length: n }, (_, j) => sample(g, mix(t0, t1, j / (n - 1)))); let prev = null;
  L.forEach((a, j) => { const z = L[Math.max(0, j - 1)].c, b = L[Math.min(n - 1, j + 1)].c; a.along = b.clone().sub(z); if (a.along.lengthSq() < 1e-14) a.along.set(0, -1, 0); a.along.normalize(); a.hw = a.across.length(); a.dir = (a.hw > 1e-5 ? a.across.clone().divideScalar(a.hw) : (prev ?? new V(1, 0, 0)).clone()); if (prev && a.hw < 8e-4 && prev.dot(a.dir) < 0.5) a.dir.copy(prev); a.dir.addScaledVector(a.along, -a.dir.dot(a.along)).normalize(); a.out = a.along.clone().cross(a.dir); if (a.out.dot(a.nn) < 0) a.out.negate(); a.out.normalize(); prev = a.dir; a.t = mix(t0, t1, j / (n - 1)); }); return L;
}

/** Dónde va un haz dentro de su mechón: su sitio, su vaivén, y cómo se separa hacia la punta. */
const course = (g, s0, depth, loose, seed) => { const A = sway(seed), B = sway(seed + 1), half = g.half; return (a, extra = 0) => { const t = a.t, s = clamp(s0 + loose * (0.55 * A(t * 2.6) * ss(0.05, 0.6, t) + 0.22 * A(t * 7 + 9) * ss(0.2, 1, t)), -1.25, 1.25), dome = Math.sqrt(Math.max(0, 1 - Math.min(1, s * s))), reach = Math.max(a.hw, g.tight ? 0 : half * 0.24 * ss(0.45, 1, t)); const c = a.c.clone().addScaledVector(a.dir, s * reach).addScaledVector(a.out, a.high * dome * depth + extra + loose * 0.0016 * B(t * 4) * ss(0.1, 0.7, t)); if (t > 1) c.addScaledVector(a.along, (t - 1) * g.long); return { c, s, dome }; }; };

/** Cintas: haces de cada mechón, con otra tanda metida entre ellos y mechoncitos ralos por encima. */
export function cards(G) {
  const o = { pos: [], nrm: [], uv: [], info: [], way: [], si: [], sw: [], idx: [] }, R = rng(5), bands = [[], [], [], []]; let seed = 1;
  for (const g of G) {
    if (g.long < 0.012 || g.half < 0.0009) continue; const K = clamp(Math.round(g.half / 0.0046), 1, 7), under = g.strip === 0 && !g.tight;
    // nivel: cuántos, dibujos desde y hasta, ancho respecto a su parte, hondura, alza, soltura
    const plan = g.tight ? [[K, 0, 5, 1.45, 0.96, 0.0002, 0.05], [Math.max(1, K - 1), 5, 10, 1.25, 1, 0.0006, 0.10], [R() < 0.5 ? 1 : 0, 10, 14, 1.2, 1, 0.0010, 0.30]]
      : [[K, 0, 5, 1.38, 0.86, 0.0000, 0.18], [K, 0, 10, 1.12, 1.0, 0.0008, 0.36], [under ? 0 : K, 5, 14, 1.05, 1.0, 0.0015, 0.52], [under || g.half < 0.006 ? 0 : Math.ceil(K / 2), 10, 16, 1.0, 1.0, 0.0022, 0.85]];
    plan.forEach(([count, from, to, wide, depth, lift, loose], level) => {
      for (let k = 0; k < count; k++) {
        const col = from + Math.floor(R() * (to - from)), s0 = count === 1 ? (R() - 0.5) * 0.4 : ((k + (level & 1 ? 0.15 + 0.7 * R() : 0.5)) / count * 2 - 1) * 0.84 + (R() - 0.5) * 0.12, rnd = R(), flip = R() < 0.5, ride = course(g, s0, depth, loose, seed += 2), roll = g.tight ? 0 : (R() - 0.5) * [0.2, 0.5, 0.9, 1.3][level];
        const t0 = g.loop ? 0 : g.tight ? (level ? 0.5 * R() : 0) : [0, 0.10, 0.32, 0.45][level] * R(), t1 = g.loop ? 1 : g.tight ? (level === 2 ? Math.min(1, t0 + 0.45) : 1) : [0.90 + 0.10 * R(), 0.84 + 0.18 * R(), 0.78 + 0.28 * R(), 0.72 + 0.36 * R()][level];
        const w0 = Math.max(0.0022, g.half * wide / count) * (0.85 + 0.3 * R()), rows = g.tight ? clamp(Math.round(g.rows.length * (t1 - t0)), 6, 120) : clamp(Math.round(g.long * (t1 - t0) / 0.016) + 3, 6, 28), L = trail(g, t0, t1, rows), start = o.pos.length / 3, pts = L.map((a) => ride(a, lift * (0.3 + 0.7 * Math.sin(Math.PI * clamp((a.t - t0) / (t1 - t0) * 1.1 + 0.06)))));
        for (let j = 0; j < rows; j++) {
          const u = j / (rows - 1), a = L[j], { c, s, dome } = pts[j], along = pts[Math.min(rows - 1, j + 1)].c.clone().sub(pts[Math.max(0, j - 1)].c), w = w0 * (g.tight ? Math.min(1, a.hw / g.half + 0.15) : mix(1, 0.72, u) * Math.min(1, 0.45 + 3 * a.t));
          if (along.lengthSq() < 1e-14) along.copy(a.along); along.normalize(); const nn = a.out.clone().multiplyScalar(0.45 + 0.55 * dome).addScaledVector(a.dir, 0.80 * s).normalize(), face = nn.clone().applyAxisAngle(along, roll * ss(0.1, 0.8, u)), across = face.clone().cross(along).normalize(); if (across.dot(a.dir) < 0) across.negate();
          for (let e = 0; e < 3; e++) { const x = e - 1, q = c.clone().addScaledVector(across, x * w).addScaledVector(face, -x * x * w * 0.18), m = nn.clone().addScaledVector(across, 0.35 * x).normalize(); o.pos.push(q.x, q.y, q.z); o.nrm.push(m.x, m.y, m.z); o.uv.push((col + 0.02 + 0.96 * (flip ? 1 - e / 2 : e / 2)) / COLS, g.plait ? mix(0.06, 0.60, u) : g.tight ? mix(0.0, 0.62, u) : mix(0.004, 0.998, u)); o.info.push(rnd, 1, a.v, flip ? -1 : 1); o.way.push(along.x, along.y, along.z); for (let i = 0; i < 4; i++) { o.si.push(a.skin[i]?.[0] ?? 0); o.sw.push(a.skin[i]?.[1] ?? 0); } }
          if (j) for (let e = 0; e < 2; e++) { const v = start + j * 3 + e; bands[level].push(v - 3, v - 2, v + 1, v - 3, v + 1, v); }
        }
      }
    });
  }
  o.idx = bands.flat(); return o; // de dentro a fuera, para mezclar en orden cuando se mueve
}

/** Hebras sueltas de verdad: cintas de una décima de milímetro que miran siempre a la cámara. */
export function wisps(G, amount = 1) {
  const o = { pos: [], nrm: [], uv: [], info: [], way: [], si: [], sw: [], idx: [] }, R = rng(77); let seed = 50000;
  const strand = (P, W, meta) => { const s = o.pos.length / 3; P.forEach((p, j) => { const along = P[Math.min(P.length - 1, j + 1)].c.clone().sub(P[Math.max(0, j - 1)].c); if (along.lengthSq() < 1e-14) along.set(0, -1, 0); along.normalize(); const u = j / (P.length - 1); for (const e of [-1, 1]) { o.pos.push(p.c.x, p.c.y, p.c.z); o.nrm.push(p.n.x, p.n.y, p.n.z); o.uv.push(e, W * Math.min(1, 0.4 + u * 6) * (1 - 0.75 * u ** 4)); o.info.push(meta.rnd, 1, p.v, meta.id); o.way.push(along.x, along.y, along.z); for (let i = 0; i < 4; i++) { o.si.push(p.skin[i]?.[0] ?? 0); o.sw.push(p.skin[i]?.[1] ?? 0); } } if (j) { const v = s + j * 2; o.idx.push(v - 2, v - 1, v + 1, v - 2, v + 1, v); } }); };
  for (const g of G) {
    if (g.long < 0.03 || g.half < 0.0009) continue; const under = g.strip === 0 && !g.tight;
    const many = Math.round(amount * (g.plait ? 5 : g.tight ? 5 : under ? 3 : clamp(g.half / 0.0011, 5, 22)));
    for (let k = 0; k < many; k++) {
      const t0 = g.tight ? 0.85 * R() : mix(0.06, 0.70, R()), span = g.tight ? 0.05 + 0.12 * R() : 0.28 + 0.6 * R(), t1 = Math.min(g.tight ? 1 : 1.07, t0 + span), n = g.tight ? 9 : clamp(Math.round(g.long * (t1 - t0) / 0.011) + 4, 8, 26), side = (R() * 2 - 1) * 1.02, ride = course(g, side, 1, g.tight ? 0.1 : 0.55, seed += 2), X = sway(seed + 7), Y = sway(seed + 8), stray = (R() < 0.12 ? 0.0085 : 0.0032) * (0.4 + R()) * (g.tight ? 0.8 : clamp(g.long / 0.14, 0.35, 1.3)), rnd = R();
      const L = trail(g, t0, t1, n); strand(L.map((a) => { const u = (a.t - t0) / (t1 - t0), { c, s, dome } = ride(a, 0.0012); c.addScaledVector(a.dir, stray * u * (0.9 * X(u * 2.2) + side * 0.8)).addScaledVector(a.out, stray * u * (0.55 + 0.75 * Y(u * 2.2)) * (g.tight ? 1 - u : 1)); return { c, n: a.out.clone().multiplyScalar(0.5 + 0.5 * dome).addScaledVector(a.dir, 0.7 * s).normalize(), skin: a.skin, v: a.v }; }), 0.00009 + 0.00005 * R(), { rnd, id: R() });
    }
    // Nacimiento del pelo: pelillos cortos que salen de la piel y se unen al peinado.
    if (g.kind === 'comb') for (let k = 0; k < Math.round(30 * amount); k++) {
      const len = mix(0.012, 0.042, R() * R()), t1 = clamp(len / g.long, 0.02, 0.4), side = R() * 2 - 1, back = 0.0075 * R() * R(), fan = (R() - 0.5) * 0.013, up = 0.0010 + 0.0016 * R(), rnd = R(), L = trail(g, 0, t1, 8), a0 = L[0];
      strand(L.map((a) => { const u = a.t / t1, c = a.c.clone().addScaledVector(a.dir, side * a.hw + fan * u * u).addScaledVector(a.out, 0.0003 + up * Math.sin(Math.PI * Math.min(1, u * 0.9)) + a.high * u).addScaledVector(a0.along, -back * (1 - u)); return { c, n: a.out.clone(), skin: a.skin, v: a.v }; }), 0.00006 + 0.00005 * R(), { rnd, id: R() });
    }
  }
  return o;
}

export function build(o) { const g = new THREE.BufferGeometry(), f = (n, a, k) => g.setAttribute(n, new THREE.BufferAttribute(new Float32Array(a), k)); f('position', o.pos, 3); f('normal', o.nrm, 3); f('uv', o.uv, 2); f('aInfo', o.info, 4); f('aWay', o.way, 3); f('skinWeight', o.sw, 4); g.setAttribute('skinIndex', new THREE.BufferAttribute(new Uint16Array(o.si), 4)); g.setIndex(o.idx); return g; }

/** Cuánta luz del entorno llega a cada punto: se cuenta el pelo en celdas de 5 mm y se mira hacia fuera en
 *  varias direcciones. Da el fondo entre mechones y el volumen, sin manchas de una cinta a otra. */
export function light(solid, geos, head) {
  const cell = 0.005, lo = new V(9, 9, 9), hi = new V(-9, -9, -9), p = new V(), n = new V(), P0 = solid.attributes.position; for (let i = 0; i < P0.count; i++) { p.fromBufferAttribute(P0, i); lo.min(p); hi.max(p); } lo.addScalar(-0.03); hi.addScalar(0.03);
  const X = Math.ceil((hi.x - lo.x) / cell), Y = Math.ceil((hi.y - lo.y) / cell), Z = Math.ceil((hi.z - lo.z) / cell), D = new Float32Array(X * Y * Z), at = (x, y, z) => { const i = (x - lo.x) / cell | 0, j = (y - lo.y) / cell | 0, k = (z - lo.z) / cell | 0; return i < 0 || j < 0 || k < 0 || i >= X || j >= Y || k >= Z ? -1 : (k * Y + j) * X + i; };
  // Pelo por celda: el área de las cintas.
  const a = new V(), b = new V(), c = new V(); for (const g of geos.slice(0, 1)) { const P = g.attributes.position, I = g.index.array; for (let i = 0; i < I.length; i += 3) { a.fromBufferAttribute(P, I[i]); b.fromBufferAttribute(P, I[i + 1]); c.fromBufferAttribute(P, I[i + 2]); const area = b.clone().sub(a).cross(p.copy(c).sub(a)).length() * 0.5; for (const [u, v] of [[0.33, 0.33], [0.6, 0.2], [0.2, 0.6]]) { const q = at(a.x + (b.x - a.x) * u + (c.x - a.x) * v, a.y + (b.y - a.y) * u + (c.y - a.y) * v, a.z + (b.z - a.z) * u + (c.z - a.z) * v); if (q >= 0) D[q] += area / 3 / (cell * cell); } } }
  const S = new Float32Array(D.length); for (let k = 1; k < Z - 1; k++) for (let j = 1; j < Y - 1; j++) for (let i = 1; i < X - 1; i++) { const q = (k * Y + j) * X + i; S[q] = D[q] * 0.4 + 0.1 * (D[q - 1] + D[q + 1] + D[q - X] + D[q + X] + D[q - X * Y] + D[q + X * Y]); }
  const dirs = []; for (let i = 0; i < 18; i++) { const y = 1 - 2 * (i + 0.5) / 18, r = Math.sqrt(1 - y * y), f = i * 2.39996; dirs.push(new V(r * Math.cos(f), y, r * Math.sin(f))); }
  for (const g of [solid, ...geos]) { const P = g.attributes.position, N = g.attributes.normal, out = g === solid ? new Float32Array(P.count) : g.attributes.aInfo.array;
    for (let i = 0; i < P.count; i++) { p.fromBufferAttribute(P, i); n.fromBufferAttribute(N, i); let sum = 0, all = 0; for (const d of dirs) { const w = Math.max(0, d.dot(n) + 0.25) * (d.y > 0 ? 1.25 : 0.8); if (w <= 0) continue; let th = 0; for (let s = 1; s <= 8; s++) { const e = 0.0035 + s * 0.0055, x = p.x + d.x * e, y = p.y + d.y * e, z = p.z + d.z * e, q = at(x, y, z); if (q >= 0) th += S[q]; if (head && (x - head.x) ** 2 / 0.0062 + (y - head.y) ** 2 / 0.0088 + (z - head.z) ** 2 / 0.0088 < 1) { th += 6; break; } } sum += w * Math.exp(-0.62 * th); all += w; } const ao = clamp(sum / all * 1.30); if (g === solid) out[i] = ao; else out[i * 4 + 1] = ao; }
    if (g === solid) g.setAttribute('aSky', new THREE.BufferAttribute(out, 1)); else g.attributes.aInfo.needsUpdate = true; }
}
