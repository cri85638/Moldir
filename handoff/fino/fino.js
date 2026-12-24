// Prueba: los mechones modelados con textura de pelo fino, transparencia y luz de pelo real.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { VRMLoaderPlugin } from '@pixiv/three-vrm';
import { act, blow } from '../tools/actos.js';
const V = THREE.Vector3, loader = new GLTFLoader(); loader.register((p) => new VRMLoaderPlugin(p));
const rng = (s) => () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), ss = (a, b, x) => { x = clamp((x - a) / (b - a)); return x * x * (3 - 2 * x); };

/** Miles de hebras pintadas una a una: rojo su tono, verde lo arriba que está, azul dónde hay pelo. */
export function strands(size = 2048) {
  const c = document.createElement('canvas'); c.width = c.height = size; const g = c.getContext('2d'), R = rng(7);
  g.fillStyle = 'rgb(128,0,0)'; g.fillRect(0, 0, size, size); g.globalCompositeOperation = 'source-over';
  const layers = 7, per = 700, k = size / 2048;
  // Hebras vecinas se juntan en haces finos: no hay pelo peinado al milímetro.
  const bunch = Array.from({ length: 90 }, () => ({ x: R() * size, a: (R() - 0.5) * 46 * k, p: R() * 6.28, f: 1.2 + R() * 2.4 }));
  for (let l = 0; l < layers; l++) for (let i = 0; i < per; i++) {
    const x0 = R() * size; let b = bunch[0], bd = 1e9; for (const q of bunch) { let d = Math.abs(q.x - x0); d = Math.min(d, size - d); if (d < bd) { bd = d; b = q; } }
    let dx = b.x - x0; if (dx > size / 2) dx -= size; if (dx < -size / 2) dx += size;
    const w0 = (1.7 + 1.3 * R()) * k, end = R() < 0.55 ? 1.02 : 0.45 + 0.55 * R(), join = 0.25 + 0.5 * R(), own = (R() - 0.5) * 16 * k, p = R() * 6.28, f = 2 + R() * 3;
    const stray = R() < 0.05 ? (R() - 0.5) * 130 * k : 0, tone = Math.floor(R() * 255), up = Math.floor(255 * (l + 0.3 + 0.7 * R()) / (layers + 0.3));
    const at = (t) => x0 + dx * join * ss(0.05, 0.9, t) + b.a * Math.sin(b.p + b.f * t * 3) * t + own * Math.sin(p + f * t * 3.1) * ss(0, 0.3, t) + stray * t * t;
    const n = 26, L = [], Q = []; for (let j = 0; j <= n; j++) { const t = end * j / n, w = 0.5 * w0 * (1 - 0.75 * Math.pow(j / n, 5)); const x = at(t); L.push([x - w, t * size]); Q.push([x + w, t * size]); }
    g.fillStyle = `rgb(${tone},${up},255)`;
    for (const o of [-size, 0, size]) { if (x0 + o < -200 * k || x0 + o > size + 200 * k) continue; g.beginPath(); L.forEach(([x, y], j) => j ? g.lineTo(x + o, y) : g.moveTo(x + o, y)); for (let j = n; j >= 0; j--) g.lineTo(Q[j][0] + o, Q[j][1]); g.fill(); }
  }
  return c;
}

/** Lo que cada punto del pelo sabe de su mechón: dónde está a lo ancho y a lo largo, cuánto mide y hacia dónde va. */
function comb(geo) {
  const P = geo.attributes.position, uv = geo.attributes.uv, ix = geo.index.array, n = P.count, par = new Int32Array(n).map((_, i) => i);
  const find = (i) => { while (par[i] !== i) i = par[i] = par[par[i]]; return i; }; for (let i = 0; i < ix.length; i += 3) { const a = find(ix[i]); par[find(ix[i + 1])] = a; par[find(ix[i + 2])] = find(a); }
  const parts = new Map(); for (let i = 0; i < n; i++) { const r = find(i); parts.has(r) ? parts.get(r).push(i) : parts.set(r, [i]); }
  const first = new Map(); for (let i = 0; i < ix.length; i += 3) { const r = find(ix[i]); if (!first.has(r)) first.set(r, [ix[i], ix[i + 1], ix[i + 2]]); }
  const A = new Float32Array(n * 4), B = new Float32Array(n * 4), T = new Float32Array(n * 3), p = new V(), q = new V(), get = (i, o) => o.fromBufferAttribute(P, i); let id = 0; const kinds = {};
  for (const [r, list] of parts) {
    list.sort((a, b) => a - b); const base = list[0], f = first.get(r); if (!f) continue; const per = Math.max(...f) - Math.min(...f) - 1, rows = Math.floor(list.length / per); id++;
    const kind = per === 41 && list.length >= 14 * 41 ? (rows >= 17 ? 'bun' : 'cap') : list.length > 600 ? 'comb' : 'lock'; kinds[kind] = (kinds[kind] ?? 0) + 1;
    // Largo recorrido hasta cada fila, y ancho de la fila más ancha.
    const mid = (j, o) => { o.set(0, 0, 0); for (let i = 0; i < per - 1; i++) o.add(get(base + j * per + i, p)); return o.divideScalar(per - 1); };
    let wide = 0, long = 0; const far = [0], a = new V(), b = new V();
    if (kind === 'lock') for (let j = 0; j < rows; j++) { let lo = 0, hi = 0; for (let i = 0; i < per; i++) { const u = (uv.getX(base + j * per + i) * 8) % 1; if (u < (uv.getX(base + j * per + lo) * 8) % 1) lo = i; if (u > (uv.getX(base + j * per + hi) * 8) % 1) hi = i; } wide = Math.max(wide, get(base + j * per + lo, p).distanceTo(get(base + j * per + hi, q))); }
    if (kind === 'lock') for (let j = 1; j < rows; j++) { long += mid(j, a).distanceTo(mid(j - 1, b)); far.push(long); }
    for (const v of list) {
      const k = v - base, j = Math.min(rows - 1, Math.floor(k / per)), i = k % per; let x = (uv.getX(v) * 8) % 1, t = kind === 'lock' ? far[j] / long : j / (rows - 1), w = wide, L = long, seed = id * 0.6180339;
      if (kind !== 'lock') { w = 0.02; L = 0.28; if (kind !== 'comb') { x = i / (per - 1) * 14; } else { seed += Math.floor(i / 7) * 0.377; } }
      // Dirección de la hebra: a la fila siguiente por la misma columna.
      const up = Math.min(rows - 1, j + 1), dn = Math.max(0, j - 1); if (k < rows * per) { get(base + up * per + i, p).sub(get(base + dn * per + i, q)); if (kind === 'cap') p.negate(); p.normalize().toArray(T, v * 3); }
      A.set([x, t, w, seed % 1], v * 4); B.set([kind === 'lock' ? 0 : kind === 'cap' ? 1 : kind === 'comb' ? 2 : 3, L, Math.floor(uv.getX(v) * 8), uv.getY(v)], v * 4);
    }
  }
  geo.setAttribute('aLock', new THREE.BufferAttribute(A, 4)); geo.setAttribute('aMore', new THREE.BufferAttribute(B, 4)); geo.setAttribute('aWay', new THREE.BufferAttribute(T, 3)); return kinds;
}

const VERT = `
#include <common>
#include <skinning_pars_vertex>
attribute vec4 aLock, aMore; attribute vec3 aWay;
uniform float shell; uniform mat4 sun;
varying vec4 vLock, vMore; varying vec3 vN, vT, vP; varying vec4 vSun;
void main() {
  #include <skinbase_vertex>
  #include <beginnormal_vertex>
  #include <skinnormal_vertex>
  vec4 way = vec4(aWay, 0.0); mat4 sm = bindMatrixInverse * (skinWeight.x * boneMatX + skinWeight.y * boneMatY + skinWeight.z * boneMatZ + skinWeight.w * boneMatW) * bindMatrix; way = sm * way;
  #include <begin_vertex>
  // Las capas de fuera se separan hacia las puntas.
  transformed += normalize(normal) * shell * mix(0.4, 1.0, smoothstep(0.0, 0.5, aLock.y));
  #include <skinning_vertex>
  vec4 w = modelMatrix * vec4(transformed, 1.0);
  vLock = aLock; vMore = aMore; vN = normalize(mat3(modelMatrix) * objectNormal); vT = mat3(modelMatrix) * way.xyz; vP = w.xyz; vSun = sun * w;
  gl_Position = projectionMatrix * viewMatrix * w;
}`;
const COVER = `
#include <common>
uniform sampler2D fibres; uniform float sparse, frame, airy; uniform float solid;
varying vec4 vLock, vMore; varying vec3 vN, vT, vP; varying vec4 vSun;
float h21(vec2 p) { vec3 a = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); a += dot(a, a.yzx + 33.33); return fract((a.x + a.y) * a.z); }
vec3 fibre; vec2 fuv;
float cover() {
  float x = vLock.x, t = vLock.y, w = max(vLock.z, 0.006), kind = vMore.x;
  // 80 mm de pelo caben en el dibujo; cada mechón coge un trozo distinto y tan ancho como él.
  float u = vLock.w * 7.31 + (gl_FrontFacing ? 0.0 : 0.43) + shift() + x * w / 0.080;
  float v = kind < 0.5 ? mix(0.02, 0.98, t) : 0.10 + 0.35 * t;
  fuv = vec2(u, 1.0 - v); fibre = texture2D(fibres, fuv, -1.6).rgb;
  float a = fibre.b;
  float side = kind < 0.5 ? min(x, 1.0 - x) * 2.0 : 1.0;
  // Cuántas hebras faltan: en los bordes, hacia la punta y en las capas de fuera.
  float gone = sparse;
  gone = max(gone, 0.92 * (1.0 - smoothstep(0.0, 0.34 + 0.35 * t, side)));
  if (kind < 0.5) { gone = max(gone, 0.88 * smoothstep(0.55, 1.0, t)); gone = max(gone, 0.55 * smoothstep(0.10, 0.0, t)); }
  else if (kind < 1.5) gone = max(gone, 1.0 - smoothstep(0.0, 0.16, t));
  else if (kind < 2.5) gone = max(gone, 0.92 - smoothstep(0.0, 0.10, t));
  gone = min(0.97, gone * airy); a *= smoothstep(gone - 0.12, gone + 0.08, fibre.r + 0.02);
  // Debajo hay más pelo del que se pinta: cerca de la cabeza no se transparenta.
  float under = solid * (kind < 0.5 ? smoothstep(0.62, 0.20, t) * smoothstep(0.10, 0.55, side) : kind < 1.5 ? smoothstep(0.10, 0.30, t) : smoothstep(0.02, 0.14, t));
  return clamp(max(a, under * mix(1.0, 0.55, clamp(airy - 1.0, 0.0, 1.0))), 0.0, 1.0);
}`;
const HASH = `
  float ign = fract(52.9829189 * fract(dot(gl_FragCoord.xy + 5.588238 * mod(frame, 64.0), vec2(0.06711056, 0.00583715))));
  ign = fract(ign + h21(gl_FragCoord.xy + layer * 17.0) * 0.5 + layer * 0.37);
  if (a < 0.01 || a <= ign) discard;`;
const FRAG = COVER.replace('float cover()', 'uniform float layer; float shift() { return layer * 0.291; }\nfloat cover()') + `
uniform sampler2D depth; uniform vec3 color, tips, key, back, keyC, backC, skyC, groundC; uniform float spread, reach;
float thick(vec3 p, float r) { float d = texture2D(depth, p.xy + r * vec2(h21(gl_FragCoord.xy + frame) - 0.5, h21(gl_FragCoord.yx - frame) - 0.5)).r; return max(0.0, p.z - d - 0.0018); }
float hl(vec3 T, vec3 V, vec3 L, float e) { vec3 H = normalize(L + V); float c = dot(T, H), s = sqrt(max(0.0, 1.0 - c * c)); return smoothstep(-1.0, 0.0, c) * pow(s, e); }
void main() {
  float a = cover();
  ${HASH}
  float t = vLock.y, one = fibre.r, up = mix(0.22, 1.08, fibre.g) ;
  vec3 N = normalize(vN), E = normalize(cameraPosition - vP), T = normalize(vT); if (dot(N, E) < 0.0) N = normalize(N - 1.6 * dot(N, E) * E);
  vec3 B = normalize(cross(N, T));
  // Cada hebra va un poco a su aire: sigue el dibujo.
  float tilt = (texture2D(fibres, fuv + vec2(0.0015, 0.0)).g - texture2D(fibres, fuv - vec2(0.0015, 0.0)).g);
  T = normalize(T + B * tilt * 0.22 + N * (one - 0.5) * 0.10); vec3 n2 = normalize(N + B * tilt * 0.80);
  float far = vMore.w > 0.45 ? (0.995 - vMore.w) / 0.545 * 1.2 : 1.2 + (0.45 - vMore.w) / 0.45 * 6.0;
  float along = vMore.x < 0.5 ? t : 0.12;
  vec3 c = mix(color, tips, smoothstep(reach * 0.40, reach * 0.97, far) * 0.85);
  c *= mix(0.45, 1.55, one); c = mix(c, c * vec3(1.12, 0.95, 0.80), fibre.g * 0.6);
  c *= mix(0.60, 1.0, smoothstep(0.0, 0.35, along + 0.12)); if (!gl_FrontFacing) c *= 0.72; c *= vMore.z < 0.5 ? 0.70 : 1.0;
  vec3 p = vSun.xyz / vSun.w * 0.5 + 0.5; float th = 0.0; th += thick(p, 0.004); th += thick(p, 0.009); th += thick(p, 0.016); th = th / 3.0 * spread;
  float lit = exp(-th * 95.0) * 0.86 + 0.14 * exp(-th * 14.0);
  float dif = mix(max(0.0, (dot(n2, key) + 0.35) / 1.35), sqrt(max(0.0, 1.0 - pow(dot(T, key), 2.0))), 0.35);
  float ao = up * mix(0.70, 1.0, smoothstep(0.0, 0.5, min(vLock.x, 1.0 - vLock.x) * 2.0 + step(0.5, vMore.x)));
  vec3 o = c * (keyC * dif * lit * 0.95 + mix(groundC, skyC, 0.5 + 0.5 * n2.y) * 1.0) * ao;
  // Dos brillos: el de la superficie, del color de la luz, y el que ha pasado por dentro, del color del pelo.
  float s1 = hl(normalize(T - N * (0.10 + 0.16 * (one - 0.5) + 0.05 * (vLock.w - 0.5))), E, key, 260.0), s2 = hl(normalize(T + N * (0.14 + 0.24 * (one - 0.5))), E, key, 34.0);
  float face = smoothstep(-0.15, 0.45, dot(N, key));
  o += lit * face * ao * keyC * (s1 * 0.26 * pow(one, 1.6) * 2.2 * mix(c * 2.2, vec3(1.0, 0.97, 0.92), 0.45) + s2 * 1.05 * c * mix(0.3, 1.7, fibre.g));
  // La luz de detrás enciende las hebras sueltas.
  float rim = pow(1.0 - max(0.0, dot(N, E)), 2.6), b2 = hl(normalize(T - N * 0.05), E, back, 40.0);
  o += backC * ao * (c * rim * 0.95 * max(0.0, dot(N, back) + 0.5) + b2 * 0.22 * (0.4 + rim) * mix(c, vec3(1.0), 0.35));
  o = mix(o, 1.0 - exp(-o), smoothstep(0.25, 0.9, max(o.r, max(o.g, o.b))));
  gl_FragColor = vec4(o, 1.0);
}`;
const DEEP = COVER.replace('float cover()', 'uniform float layer; float shift() { return layer * 0.291; }\nfloat cover()') + `void main() { float a = cover(); ${HASH} gl_FragColor = vec4(gl_FragCoord.z, 0.0, 0.0, 1.0); }`;

export async function make(renderer, url, o = {}) {
  const g = await loader.loadAsync(url), vrm = g.userData.vrm, scene = new THREE.Scene(); scene.background = new THREE.Color(o.back ?? 0xdfe4ee); scene.add(vrm.scene);
  const key = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62); scene.add(key, key.target, new THREE.AmbientLight(0xffffff, Math.PI * 0.36));
  let hair, toon = []; vrm.scene.traverse((m) => { if (!m.isMesh) return; m.frustumCulled = false; const n = [].concat(m.material).map((x) => x.name).join(' '); if (/^hair(_\d+)?( \(Outline\))?$/.test(m.name) || /^hair( |$)/.test(n)) { toon.push(m); if (!hair) hair = m; } });
  let reach = 0; { const uv = hair.geometry.attributes.uv; for (let i = 0; i < uv.count; i++) { const w = uv.getY(i); reach = Math.max(reach, w > 0.45 ? 0 : 1.2 + (0.45 - w) / 0.45 * 6); } reach = Math.max(reach, 2.2); }
  const kinds = comb(hair.geometry), tex = new THREE.CanvasTexture(strands(o.size ?? 2048)); tex.wrapS = tex.wrapT = THREE.RepeatWrapping; tex.anisotropy = renderer.capabilities.getMaxAnisotropy(); tex.generateMipmaps = true; tex.minFilter = THREE.LinearMipmapLinearFilter;
  const sunCam = new THREE.OrthographicCamera(-0.33, 0.33, 0.45, -0.45, 1.0, 2.0), sunRT = new THREE.WebGLRenderTarget(1024, 1400, { type: THREE.HalfFloatType, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter });
  const lin = (h) => new THREE.Color(h), shared = { fibres: { value: tex }, frame: { value: 0 }, sun: { value: new THREE.Matrix4() }, depth: { value: sunRT.texture }, color: { value: lin(o.color) }, tips: { value: lin(o.tips) }, key: { value: new V() }, back: { value: new V() }, keyC: { value: new THREE.Color(1.75, 1.68, 1.58) }, backC: { value: new THREE.Color(1.2, 1.32, 1.6) }, skyC: { value: new THREE.Color(0.55, 0.60, 0.70) }, groundC: { value: new THREE.Color(0.30, 0.25, 0.24) }, spread: { value: 1.0 }, reach: { value: reach }, airy: { value: 1 } };
  // Una base tupida y dos capas de hebras sueltas por encima.
  const shells = [[0, 0.0, 1], [0.0022, 0.42, 0], [0.0048, 0.74, 0]].map(([off, sparse, solid], i) => {
    const u = { ...shared, shell: { value: off }, sparse: { value: sparse }, solid: { value: solid }, layer: { value: i } }, mk = (f) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: f, uniforms: u, side: THREE.DoubleSide, skinning: true });
    const m = new THREE.SkinnedMesh(hair.geometry, mk(FRAG)); m.bind(hair.skeleton, hair.bindMatrix); m.frustumCulled = false; m.userData = { look: m.material, deep: mk(DEEP) }; hair.parent.add(m); return m;
  });
  const others = []; vrm.scene.traverse((m) => { if (m.isMesh && !shells.includes(m)) others.push(m); });
  const api = { vrm, scene, kinds, shared, shells, mode: 'fino', set(mode) { api.mode = mode; for (const m of toon) m.visible = mode === 'anime'; for (const s of shells) s.visible = mode !== 'anime'; },
    light(cam, at) { const r = new V().setFromMatrixColumn(cam.matrixWorld, 0), u = new V().setFromMatrixColumn(cam.matrixWorld, 1), f = new V().setFromMatrixColumn(cam.matrixWorld, 2); key.position.copy(at).addScaledVector(r, 0.42).addScaledVector(u, 0.75).addScaledVector(f, 0.8); key.target.position.copy(at); shared.key.value.copy(key.position).sub(at).normalize(); shared.back.value.copy(r).multiplyScalar(-0.75).addScaledVector(u, 0.55).addScaledVector(f, -0.65).normalize(); sunCam.position.copy(at).addScaledVector(shared.key.value, 1.5); sunCam.up.copy(u); sunCam.lookAt(at); sunCam.updateMatrixWorld(); shared.sun.value.multiplyMatrices(sunCam.projectionMatrix, sunCam.matrixWorldInverse); },
    draw(cam, target = null) {
      if (api.mode !== 'anime') { const vis = others.map((m) => m.visible), bg = scene.background; others.forEach((m) => { m.visible = false; }); scene.background = new THREE.Color(0xffffff); shells.forEach((m, i) => { m.material = m.userData.deep; m.visible = i < 2; }); renderer.setRenderTarget(sunRT); renderer.render(scene, sunCam); others.forEach((m, i) => { m.visible = vis[i]; }); scene.background = bg; shells.forEach((m) => { m.material = m.userData.look; m.visible = true; }); }
      renderer.setRenderTarget(target); renderer.render(scene, cam);
    } };
  api.set('fino'); return api;
}

/** Imagen fija: muchas pasadas con ruido distinto, que juntas dan la transparencia exacta. */
export function still(renderer, api, { w, h, around = 0, up = 0, at, tall, n = 32 }) {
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
