// Pelo fino, tercera versión: la luz. Tres caminos por dentro de cada hebra (reflejo, paso y rebote), luz que
// rebota entre hebras y tiñe la sombra, y dos maneras de dibujar la transparencia: exacta en quieto, sin grano en marcha.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { VRMLoaderPlugin } from '@pixiv/three-vrm';
import { act, blow } from '../tools/actos.js';
import { atlas, guides, cards, wisps, build, light, clamp } from './peinar.js';
const V = THREE.Vector3, loader = new GLTFLoader(); loader.register((p) => new VRMLoaderPlugin(p));

// KIND: 0 el mechón modelado (relleno), 1 cintas, 2 hebras sueltas.
const VERT = `
#include <common>
#include <skinning_pars_vertex>
attribute vec3 aWay; uniform mat4 sun; uniform vec2 view; varying vec3 vN, vT, vP; varying vec4 vSun, vA; varying vec2 vUv; varying float vThin;
#if KIND == 0
attribute vec4 aBase; attribute float aSky; varying vec2 vBase; uniform float sink;
#else
attribute vec4 aInfo;
#endif
void main() {
  #include <skinbase_vertex>
  #include <beginnormal_vertex>
  #include <skinnormal_vertex>
  mat4 sm = bindMatrixInverse * (skinWeight.x * boneMatX + skinWeight.y * boneMatY + skinWeight.z * boneMatZ + skinWeight.w * boneMatW) * bindMatrix; vec4 way = sm * vec4(aWay, 0.0);
  #include <begin_vertex>
  vThin = 1.0; vUv = uv;
  #if KIND == 0
  vA = vec4(0.5, aSky, aBase.w, 1.0); vBase = aBase.xz; vUv = vec2(uv.x, aBase.y); transformed -= normalize(normal) * sink * (aBase.z > 1.5 ? 1.5 : 1.0);
  #else
  vA = aInfo;
  #endif
  #include <skinning_vertex>
  vec4 w = modelMatrix * vec4(transformed, 1.0); vN = normalize(mat3(modelMatrix) * objectNormal + 1e-6); vT = dot(way.xyz, way.xyz) > 1e-6 ? normalize(mat3(modelMatrix) * way.xyz) : vec3(0.0, -1.0, 0.0); vP = w.xyz; vSun = sun * w; gl_Position = projectionMatrix * viewMatrix * w;
  #if KIND == 2
  // Tan fina como es, pero nunca menos de un píxel: lo que falta se quita de opacidad.
  vec4 q = projectionMatrix * viewMatrix * (w + vec4(vT * 0.002, 0.0)); vec2 d = normalize((q.xy / q.w - gl_Position.xy / gl_Position.w) * view + 1e-7), side = vec2(-d.y, d.x); float px = uv.y * projectionMatrix[1][1] / gl_Position.w * view.y * 0.5, wide = max(px, 1.15);
  vThin = min(1.0, px / wide * 1.35); gl_Position.xy += side * uv.x * wide * 0.5 / view * 2.0 * gl_Position.w; vUv = vec2(uv.x, 0.0);
  #endif
}`;
const COVER = `
#include <common>
uniform sampler2D atlas; uniform float frame, airy; varying vec4 vA; varying vec3 vN, vT, vP; varying vec4 vSun; varying vec2 vUv; varying float vThin; vec4 tx;
#if KIND == 0
varying vec2 vBase;
#endif
float h21(vec2 p) { vec3 a = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); a += dot(a, a.yzx + 33.33); return fract((a.x + a.y) * a.z); }
float cover() {
#if KIND == 2
  tx = vec4(0.92, vA.w, 0.5, 1.0); return vThin;
#elif KIND == 1
  tx = texture2D(atlas, vUv, -0.6); return clamp(tx.a * mix(1.30, 0.75, clamp(airy - 1.0, 0.0, 1.0)) * mix(1.25, 1.0, clamp(airy * 2.0 - 1.0, 0.0, 1.0)), 0.0, 1.0);
#else
  float x = vBase.x, t = vUv.y, k = vBase.y;
  if (k > 0.5 && k < 1.5 && vUv.x < 0.124) { tx = vec4(0.8, 0.35, 0.5, 1.0); return smoothstep(0.0, 0.22, t) * (0.34 + 0.34 * h21(floor(vP.xy * 1500.0) + floor(vP.z * 1500.0))); }
  tx = texture2D(atlas, vec2((floor(mod(vUv.x * 8.0, 5.0)) + 0.12 + 0.76 * x) / ${16}.0, 0.05 + 0.5 * t), -0.6);
  // Relleno: opaco cerca de la cabeza; en el nacimiento y hacia la punta solo quedan hebras enteras.
  float full = k < 0.5 ? step(t, 0.56 + 0.22 * tx.g) : k < 1.5 ? step(0.06 + 0.12 * tx.g, t) : k < 2.5 ? step(0.03 + 0.10 * tx.g, t) : 1.0; return k < 0.5 ? full * step(0.45, tx.a + step(t, 0.50)) : full;
#endif
}`;
// El relieve del mechoncito también desplaza la profundidad: donde dos cintas se cruzan se entretejen hebra a hebra.
const PUT = `
#if KIND != 2
  gl_FragDepth = gl_FragCoord.z + (0.62 - tx.r) * relief;
#else
  gl_FragDepth = gl_FragCoord.z;
#endif
`;
const PICK = `
#ifdef BLEND
  if (a < 0.03) discard;
#else
  if (live > 0.5) { if (a < 0.5) discard; } else { float ign = fract(52.9829189 * fract(dot(gl_FragCoord.xy + 5.588238 * mod(frame, 64.0), vec2(0.06711056, 0.00583715)))); ign = fract(ign + h21(gl_FragCoord.xy + vA.xw * 57.0)); if (a < 0.02 || a <= ign) discard; }
#endif
`;
const FRAG = COVER + `
uniform sampler2D depth; uniform vec3 color, tips, key, back, keyC, backC, skyC, groundC; uniform float reach, toon, shine, live, relief;
float behind(vec3 p, float r, float s) { float d = texture2D(depth, p.xy + r * vec2(h21(gl_FragCoord.xy + frame * (1.0 - live) + s) - 0.5, h21(gl_FragCoord.yx - frame * (1.0 - live) - s) - 0.5)).r; return max(0.0, p.z - d - 0.0024); }
float bell(float b, float x) { return exp(-0.5 * x * x / (b * b)) / (2.5066 * b); }
float fres(float c) { float k = 1.0 - c; float k2 = k * k; return 0.0465 + 0.9535 * k2 * k2 * k; }
/** Reflejo (R), paso (TT) y rebote interior (TRT), con las aproximaciones de Karis (Unreal, 2016) sobre Marschner. */
vec3 fibre(vec3 T, vec3 E, vec3 L, vec3 c, float rough, float shift, float glint, float through) {
  float sl = dot(T, L), sv = dot(T, E), cd = cos(0.5 * abs(asin(clamp(sv, -1.0, 1.0)) - asin(clamp(sl, -1.0, 1.0)))); vec3 lp = L - sl * T, vp = E - sv * T; float cp = dot(lp, vp) * inversesqrt(dot(lp, lp) * dot(vp, vp) + 1e-4), ch = sqrt(clamp(0.5 + 0.5 * cp, 0.0, 1.0)), VoL = dot(E, L), b = rough * rough; vec3 s = vec3(0.0);
  float sa = sin(-2.0 * shift), ca = cos(-2.0 * shift), sh = 2.0 * sa * (ca * ch * sqrt(max(0.0, 1.0 - sv * sv)) + sa * sv); s += bell(b * 1.4142 * max(ch, 0.25), sl + sv - sh) * 0.25 * ch * fres(sqrt(clamp(0.5 + 0.5 * VoL, 0.0, 1.0))) * 2.4;
  float n1 = 1.19 / cd + 0.36 * cd, a = 1.0 / n1, h = ch * (1.0 + a * (0.6 - 0.8 * cp)), f = fres(cd * sqrt(clamp(1.0 - h * h, 0.0, 1.0))); s += through * bell(b * 0.5 + 0.02, sl + sv - shift) * (1.0 - f) * (1.0 - f) * pow(c, vec3(0.5 * sqrt(max(0.0, 1.0 - h * h * a * a)) / cd)) * exp(-3.65 * cp - 3.98);
  f = fres(cd * 0.5); s += bell(b * 2.0, sl + sv - 4.0 * shift) * (1.0 - f) * (1.0 - f) * f * pow(c, vec3(0.8 / cd)) * exp(17.0 * cp - 16.78) * glint * 9.0; return s;
}
void main() {
  float a = cover(); ${PICK} ${PUT}
  float high = tx.r, id = tx.g, side = (tx.b * 2.0 - 1.0) * vA.w, rnd = vA.x, sky = vA.y, vv = vA.z; vec3 N = normalize(vN), E = normalize(cameraPosition - vP), T = normalize(vT);
#if KIND == 2
  side = 0.0;
#endif
  bool inside = dot(N, E) < 0.0; vec3 B = normalize(cross(N, T) + 1e-5); float far = vv > 0.45 ? (0.995 - vv) / 0.545 * 1.2 : 1.2 + (0.45 - vv) / 0.45 * 6.0;
  vec3 c = mix(color, tips, smoothstep(reach * 0.40, reach * 0.97, far) * 0.85);
  // Tono: cada hebra el suyo, pocas mucho más claras; los mechoncitos apenas cambian, para que no hagan parches.
  c *= mix(0.95, 1.05, rnd) * mix(0.80, 1.18, id); c = mix(c, c * vec3(1.22, 1.10, 0.96), smoothstep(0.90, 0.985, id)); c = mix(c, c * vec3(1.06, 0.98, 0.91), fract(id * 9.7)); c *= mix(0.70, 1.0, smoothstep(0.0, 0.45, far));
  vec3 deep = c * c, tint = deep / max(1e-3, dot(deep, vec3(0.2126, 0.7152, 0.0722)));
  vec3 p = vSun.xyz / vSun.w * 0.5 + 0.5; float th = (behind(p, 0.003, 0.0) + behind(p, 0.007, 3.0) + behind(p, 0.013, 7.0)) / 3.0, lit = exp(-th * 80.0), soft = exp(-th * 34.0);
  float groove = smoothstep(0.16, 0.62, high), hollow = mix(0.36, 1.0, groove); sky = clamp(sky, 0.0, 1.0); if (inside) sky *= 0.8;
  // Luz que rebota entre hebras: una difusa ancha que, cuanto más honda, más se tiñe del color del pelo.
  vec3 n2 = normalize(N * (inside ? -1.0 : 1.0) + B * side * 0.55), nf = normalize(mix(n2, normalize(E - T * dot(E, T)), 0.30)); float wrap = clamp((dot(nf, key) + 0.55) / 1.55, 0.0, 1.0), silk = 1.0 - abs(dot(T, key)), dif = mix(wrap * wrap * 0.35 + wrap * 0.65, silk, 0.25);
  float cel = smoothstep(0.34, 0.44, dif * soft); dif = mix(dif, mix(0.40, 0.95, cel), toon); float open = mix(soft, max(soft, 0.75), toon);
  vec3 o = c * keyC * dif * open * mix(1.0, hollow, 1.0 - toon * 0.7) * pow(tint, vec3((1.0 - soft) * 0.55));
  float air = sky * mix(hollow, 1.0, 0.25 + toon * 0.5); o += c * mix(groundC, skyC, 0.5 + 0.5 * n2.y) * mix(0.10, 1.0, air * air * 0.4 + air * 0.6) * pow(tint, vec3((1.0 - air) * 0.75));
  // Los brillos, con la inclinación y la aspereza de cada hebra.
  float jit = (id - 0.5) * 0.30 + (rnd - 0.5) * 0.07; vec3 T1 = normalize(T + N * jit * 0.75 + B * (side * 0.10 + (fract(id * 5.3) - 0.5) * 0.12)); float rough = mix(0.26, 0.40, fract(id * 3.7)), glint = mix(0.35, 1.9, smoothstep(0.2, 0.95, fract(id * 7.1 + rnd)));
  float face = smoothstep(-0.25, 0.35, dot(N, key)); vec3 s = fibre(T1, E, key, deep, rough, 0.055, glint, 0.25) * lit * face * mix(0.45, 1.0, groove); vec3 sheen = c * pow(max(0.0, 1.0 - pow(dot(T1, normalize(key + E)), 2.0)), 11.0) * 0.42 * mix(0.75, 1.25, id) * soft * face * groove;
  o += keyC * shine * (s * mix(vec3(1.0), 0.35 + 1.5 * c, 0.5) * 2.1 + sheen * 1.5) * mix(1.0, 0.7, toon);
  // Contraluz: la luz de detrás cruza las hebras finas y enciende el borde.
  float rim = pow(1.0 - abs(dot(N, E)), 2.4); o += backC * mix(0.15, 1.0, sky) * (fibre(T1, E, back, deep, 0.42, 0.055, 1.0, 1.6) * 0.55 + c * rim * 0.55 * clamp(dot(N, back) + 0.5, 0.0, 1.0));
  o = mix(o, 1.0 - exp(-o * 1.10), smoothstep(0.32, 1.1, max(o.r, max(o.g, o.b))));
  if (!(o.r >= 0.0 && o.g >= 0.0 && o.b >= 0.0 && o.r + o.g + o.b < 50.0)) o = c * 0.6;
#ifdef BLEND
  gl_FragColor = vec4(o, a);
#else
  gl_FragColor = vec4(o, 1.0);
#endif
}`;
const DEEP = COVER + `uniform float live, relief; void main() { float a = cover(); ${PICK} gl_FragColor = vec4(gl_FragCoord.z, 0.0, 0.0, 1.0); }`;
const SKINV = `
#include <common>
#include <skinning_pars_vertex>
uniform mat4 sun; varying vec4 vSun; void main() {
  #include <skinbase_vertex>
  #include <beginnormal_vertex>
  #include <skinnormal_vertex>
  #include <begin_vertex>
  #include <skinning_vertex>
  vec4 w = modelMatrix * vec4(transformed, 1.0); vSun = sun * w; gl_Position = projectionMatrix * viewMatrix * w; }`;
const SKINF = `
#include <common>
uniform sampler2D depth; uniform float frame, live; uniform vec3 stain; varying vec4 vSun; float h21(vec2 p) { vec3 a = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); a += dot(a, a.yzx + 33.33); return fract((a.x + a.y) * a.z); }
void main() { vec3 p = vSun.xyz / vSun.w * 0.5 + 0.5; if (p.x < 0.01 || p.x > 0.99 || p.y < 0.01 || p.y > 0.99) discard; float s = 0.0; for (int i = 0; i < 6; i++) { float f = float(i) * 3.7, r = frame * (1.0 - live); float d = texture2D(depth, p.xy + 0.010 * vec2(h21(gl_FragCoord.xy + r + f) - 0.5, h21(gl_FragCoord.yx - r - f) - 0.5)).r; s += step(d + 0.003, p.z) * exp(-max(0.0, p.z - d - 0.010) * 30.0) / 6.0; }
  gl_FragColor = vec4(mix(vec3(1.0), stain, s * 0.95), 1.0); }`;

let sheet;
export async function make(renderer, url, o = {}) {
  const g = await loader.loadAsync(url), vrm = g.userData.vrm, scene = new THREE.Scene(); scene.background = new THREE.Color(o.back ?? 0xdfe4ee); scene.add(vrm.scene);
  const keyL = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62); scene.add(keyL, keyL.target, new THREE.AmbientLight(0xffffff, Math.PI * 0.36));
  let hair, toon = [], other = [], skins = []; const seen = new Set(); vrm.scene.traverse((m) => { if (!m.isMesh) return; m.frustumCulled = false; const n = [].concat(m.material).map((x) => x.name).join(' '); if (/^hair( |$)/.test(n)) { toon.push(m); hair ??= m; } else { other.push(m); const k = n.split(' ')[0]; if (['face', 'neck', 'body', 'top', 'collar'].includes(k) && !seen.has(k) && m.isSkinnedMesh) { seen.add(k); skins.push([m, k]); } } });
  const { out, kinds } = guides(hair.geometry), ribbons = build(cards(out)), loose = build(wisps(out, o.wisps ?? 1)); { const b = hair.geometry.attributes.aBase, P = hair.geometry.attributes.position; let top = -9, z0 = 9, z1 = -9; for (let i = 0; i < b.count; i++) if (b.getZ(i) === 1) { top = Math.max(top, P.getY(i)); z0 = Math.min(z0, P.getZ(i)); z1 = Math.max(z1, P.getZ(i)); } light(hair.geometry, [ribbons, loose], top > 0 ? new V(0, top - 0.108, (z0 + z1) / 2) : null); }
  const big = Math.min(4096, renderer.capabilities.maxTextureSize); sheet ??= atlas(big, big / 2); sheet.anisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy());
  let reach = 2.2; { const uv = hair.geometry.attributes.uv; for (let i = 0; i < uv.count; i++) { const w = uv.getY(i); if (w < 0.45) reach = Math.max(reach, 1.2 + (0.45 - w) / 0.45 * 6); } }
  const sunCam = new THREE.OrthographicCamera(-0.33, 0.33, 0.45, -0.45, 1.0, 2.0), sunRT = new THREE.WebGLRenderTarget(1024, 1400, { type: THREE.HalfFloatType, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter }), C = (r, g, b) => ({ value: new THREE.Color(r, g, b) }), num = (value) => ({ value });
  const shared = { atlas: num(sheet), frame: num(0), airy: num(1), toon: num(o.toon ?? 0), shine: num(1), live: num(0), relief: num(0.000012), sink: num(0.0010), view: num(new THREE.Vector2(1, 1)), sun: num(new THREE.Matrix4()), depth: num(sunRT.texture), color: num(new THREE.Color(o.color)), tips: num(new THREE.Color(o.tips)), key: num(new V()), back: num(new V()), keyC: C(2.05, 1.95, 1.80), backC: C(1.25, 1.35, 1.6), skyC: C(0.78, 0.81, 0.90), groundC: C(0.50, 0.41, 0.38), reach: num(reach) };
  const mk = (f, d, more = {}) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: f, uniforms: shared, side: THREE.DoubleSide, defines: d, ...more });
  const mesh = (geo, k, mat) => { const m = new THREE.SkinnedMesh(geo, mat); m.bind(hair.skeleton, hair.bindMatrix); m.frustumCulled = false; hair.parent.add(m); m.userData.kind = k; return m; };
  const solid = [hair.geometry, ribbons, loose].map((geo, k) => { const m = mesh(geo, k, mk(FRAG, { KIND: k })); m.userData.look = m.material; m.userData.deep = mk(DEEP, { KIND: k }); return m; }), blend = [ribbons, loose].map((geo, i) => { const m = mesh(geo, i + 1, mk(FRAG, { KIND: i + 1, BLEND: 1 }, { transparent: true, depthWrite: false, depthFunc: THREE.LessDepth })); m.renderOrder = 5 + i; return m; });
  const shade = skins.map(([m, k]) => { const x = new THREE.SkinnedMesh(m.geometry, new THREE.ShaderMaterial({ vertexShader: SKINV, fragmentShader: SKINF, uniforms: { ...shared, stain: /top|collar/.test(k) ? C(0.74, 0.70, 0.80) : C(0.80, 0.58, 0.55) }, blending: THREE.MultiplyBlending, transparent: true, premultipliedAlpha: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -2 })); x.bind(m.skeleton, m.bindMatrix); x.frustumCulled = false; x.renderOrder = 1; m.parent.add(x); return x; });
  const api = { vrm, scene, kinds: { ...kinds, cintas: ribbons.index.count / 3, hebras: loose.index.count / 3 }, shared, mode: 'fino', set(mode) { api.mode = mode; const f = mode !== 'anime'; for (const m of toon) m.visible = !f; for (const s of [...solid, ...blend, ...shade]) s.visible = f; },
    tint(c, t) { shared.color.value.set(c); shared.tips.value.set(t); },
    light(cam, at) { const z = cam.position.distanceTo(at); shared.relief.value = 0.0011 * cam.near * cam.far / ((cam.far - cam.near) * z * z); const r = new V().setFromMatrixColumn(cam.matrixWorld, 0), u = new V().setFromMatrixColumn(cam.matrixWorld, 1), f = new V().setFromMatrixColumn(cam.matrixWorld, 2); keyL.position.copy(at).addScaledVector(r, 0.42).addScaledVector(u, 0.95).addScaledVector(f, 0.75); keyL.target.position.copy(at); shared.key.value.copy(keyL.position).sub(at).normalize(); shared.back.value.copy(r).multiplyScalar(-0.75).addScaledVector(u, 0.55).addScaledVector(f, -0.65).normalize(); sunCam.position.copy(at).addScaledVector(shared.key.value, 1.5); sunCam.up.copy(u); sunCam.lookAt(at); sunCam.updateMatrixWorld(); shared.sun.value.multiplyMatrices(sunCam.projectionMatrix, sunCam.matrixWorldInverse); },
    draw(cam, target = null) {
      const f = api.mode !== 'anime', live = shared.live.value > 0.5; if (f) { const vis = other.map((m) => m.visible), bg = scene.background; other.forEach((m) => { m.visible = false; }); [...shade, ...blend, solid[2]].forEach((m) => { m.visible = false; }); scene.background = new THREE.Color(0xffffff); solid.forEach((m) => { m.material = m.userData.deep; }); shared.view.value.set(1024, 1400); renderer.setRenderTarget(sunRT); renderer.render(scene, sunCam); other.forEach((m, i) => { m.visible = vis[i]; }); scene.background = bg; shade.forEach((m) => { m.visible = true; }); solid.forEach((m) => { m.material = m.userData.look; }); solid[2].visible = !live; blend.forEach((m) => { m.visible = live; }); }
      renderer.setRenderTarget(target); if (target) shared.view.value.set(target.width, target.height); else renderer.getDrawingBufferSize(shared.view.value); renderer.render(scene, cam);
    } };
  api.set('fino'); return api;
}

/** Imagen fija: muchas pasadas con ruido distinto, que juntas dan la transparencia exacta. */
export function still(renderer, api, { w, h, around = 0, up = 0, at, tall, n = 32, toon = 0, airy = 1, shine = 1, live = 0, color, tips }) {
  Object.assign(api.shared.toon, { value: toon }); api.shared.airy.value = airy; api.shared.shine.value = shine; api.shared.live.value = live; if (color) api.tint(color, tips ?? color);
  renderer.setPixelRatio(1); renderer.setSize(w, h, false); const cam = new THREE.PerspectiveCamera(14, w / h, 0.3, 12), c = new V(...at), d = tall / 2 / Math.tan(7 * Math.PI / 180), a = around * Math.PI / 180, e = up * Math.PI / 180;
  cam.position.set(c.x + d * Math.sin(a) * Math.cos(e), c.y + d * Math.sin(e), c.z + d * Math.cos(a) * Math.cos(e)); cam.lookAt(c); cam.updateMatrixWorld(); api.light(cam, c);
  const rt = new THREE.WebGLRenderTarget(w, h, { type: live ? THREE.HalfFloatType : THREE.FloatType, samples: live && n === 1 ? 4 : 0 }), px = live ? new Uint16Array(w * h * 4) : new Float32Array(w * h * 4), sum = new Float32Array(w * h * 4); 
  for (let i = 0; i < n; i++) { api.shared.frame.value = i; const hal = (b, k) => { let f = 1, r = 0; for (; k > 0; k = Math.floor(k / b)) { f /= b; r += f * (k % b); } return r; }; cam.setViewOffset(w, h, hal(2, i + 1) - 0.5, hal(3, i + 1) - 0.5, w, h); api.draw(cam, rt); renderer.readRenderTargetPixels(rt, 0, 0, w, h, px); for (let j = 0; j < px.length; j++) sum[j] += live ? THREE.DataUtils.fromHalfFloat(px[j]) : px[j]; }
  renderer.setRenderTarget(null); rt.dispose();
  const out = document.createElement('canvas'); out.width = w; out.height = h; const x = out.getContext('2d'), im = x.createImageData(w, h);
  for (let y = 0; y < h; y++) for (let i = 0; i < w; i++) for (let k = 0; k < 4; k++) { const v = clamp(sum[((h - 1 - y) * w + i) * 4 + k] / n); im.data[(y * w + i) * 4 + k] = k === 3 ? 255 : 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * Math.pow(v, 1 / 2.4) - 0.055); }
  x.putImageData(im, 0, 0); return out;
}
export { THREE, act, blow };
