// Fine hair for the editor: ribbons and loose strands grown from the locks of a finished figure, lit as fibres.
// It only changes how the page shows the figure; the file keeps its toon hair.
import * as THREE from 'three';
import { atlas, guides, cards, wisps, build, light } from './groom.js';
const V = THREE.Vector3;

// KIND: 0 the modelled lock (filling), 1 ribbons, 2 loose strands.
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
  // As thin as it is but never below a pixel: what is missing comes off its opacity.
  vec4 q = projectionMatrix * viewMatrix * (w + vec4(vT * 0.002, 0.0)); vec2 d = normalize((q.xy / q.w - gl_Position.xy / gl_Position.w) * view + 1e-7), side = vec2(-d.y, d.x); float px = uv.y * projectionMatrix[1][1] / gl_Position.w * view.y * 0.5, wide = max(px, 1.15);
  vThin = min(1.0, px / wide * 1.35); gl_Position.xy += side * uv.x * wide * 0.5 / view * 2.0 * gl_Position.w; vUv = vec2(uv.x, 0.0);
  #endif
}`;
const COVER = `
#include <common>
uniform sampler2D atlas; uniform float airy; varying vec4 vA; varying vec3 vN, vT, vP; varying vec4 vSun; varying vec2 vUv; varying float vThin; vec4 tx;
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
  tx = texture2D(atlas, vec2((floor(mod(vUv.x * 8.0, 5.0)) + 0.12 + 0.76 * x) / 16.0, 0.05 + 0.5 * t), -0.6);
  // Filling: solid near the head; at the hairline and towards the tip only whole strands remain.
  float full = k < 0.5 ? step(t, 0.56 + 0.22 * tx.g) : k < 1.5 ? step(0.06 + 0.12 * tx.g, t) : k < 2.5 ? step(0.03 + 0.10 * tx.g, t) : 1.0; return k < 0.5 ? full * step(0.45, tx.a + step(t, 0.50)) : full;
#endif
}`;
// The relief of a tuft shifts its depth too: where two ribbons cross they interweave strand by strand.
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
  if (a < 0.5) discard;
#endif
`;
const FRAG = COVER + `
uniform sampler2D depth; uniform vec3 color, tips, key, back, keyC, backC, skyC, groundC; uniform float reach, toon, shine, relief;
float behind(vec3 p, float r, float s) { float d = texture2D(depth, p.xy + r * vec2(h21(gl_FragCoord.xy + s) - 0.5, h21(gl_FragCoord.yx - s) - 0.5)).r; return max(0.0, p.z - d - 0.0024); }
float bell(float b, float x) { return exp(-0.5 * x * x / (b * b)) / (2.5066 * b); }
float fres(float c) { float k = 1.0 - c; float k2 = k * k; return 0.0465 + 0.9535 * k2 * k2 * k; }
/** Reflection (R), transmission (TT) and inner bounce (TRT), after the approximations of Karis for Marschner's model. */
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
  // Every strand has its own shade, a few are much lighter; tufts hardly differ, or they would look like patches.
  c *= mix(0.95, 1.05, rnd) * mix(0.80, 1.18, id); c = mix(c, c * vec3(1.22, 1.10, 0.96), smoothstep(0.90, 0.985, id)); c = mix(c, c * vec3(1.06, 0.98, 0.91), fract(id * 9.7)); c *= mix(0.70, 1.0, smoothstep(0.0, 0.45, far));
  vec3 deep = c * c, tint = deep / max(1e-3, dot(deep, vec3(0.2126, 0.7152, 0.0722)));
  vec3 p = vSun.xyz / vSun.w * 0.5 + 0.5; float th = (behind(p, 0.003, 0.0) + behind(p, 0.007, 3.0) + behind(p, 0.013, 7.0)) / 3.0, lit = exp(-th * 80.0), soft = exp(-th * 34.0);
  float groove = smoothstep(0.16, 0.62, high), hollow = mix(0.36, 1.0, groove); sky = clamp(sky, 0.0, 1.0); if (inside) sky *= 0.8;
  // Light bouncing between strands: wide and soft, the deeper the more it takes the colour of the hair.
  vec3 n2 = normalize(N * (inside ? -1.0 : 1.0) + B * side * 0.55), nf = normalize(mix(n2, normalize(E - T * dot(E, T)), 0.30)); float wrap = clamp((dot(nf, key) + 0.55) / 1.55, 0.0, 1.0), silk = 1.0 - abs(dot(T, key)), dif = mix(wrap * wrap * 0.35 + wrap * 0.65, silk, 0.25);
  float cel = smoothstep(0.34, 0.44, dif * soft); dif = mix(dif, mix(0.40, 0.95, cel), toon); float open = mix(soft, max(soft, 0.75), toon);
  vec3 o = c * keyC * dif * open * mix(1.0, hollow, 1.0 - toon * 0.7) * pow(tint, vec3((1.0 - soft) * 0.55));
  float air = sky * mix(hollow, 1.0, 0.25 + toon * 0.5); o += c * mix(groundC, skyC, 0.5 + 0.5 * n2.y) * mix(0.10, 1.0, air * air * 0.4 + air * 0.6) * pow(tint, vec3((1.0 - air) * 0.75));
  // Highlights, with the tilt and roughness of each strand.
  float jit = (id - 0.5) * 0.30 + (rnd - 0.5) * 0.07; vec3 T1 = normalize(T + N * jit * 0.75 + B * (side * 0.10 + (fract(id * 5.3) - 0.5) * 0.12)); float rough = mix(0.26, 0.40, fract(id * 3.7)), glint = mix(0.35, 1.9, smoothstep(0.2, 0.95, fract(id * 7.1 + rnd)));
  float face = smoothstep(-0.25, 0.35, dot(N, key)); vec3 s = fibre(T1, E, key, deep, rough, 0.055, glint, 0.25) * lit * face * mix(0.45, 1.0, groove); vec3 sheen = c * pow(max(0.0, 1.0 - pow(dot(T1, normalize(key + E)), 2.0)), 11.0) * 0.42 * mix(0.75, 1.25, id) * soft * face * groove;
  o += keyC * shine * (s * mix(vec3(1.0), 0.35 + 1.5 * c, 0.5) * 2.1 + sheen * 1.5) * mix(1.0, 0.7, toon);
  // Light from behind passes thin strands and lights the rim.
  float rim = pow(1.0 - abs(dot(N, E)), 2.4); o += backC * mix(0.15, 1.0, sky) * (fibre(T1, E, back, deep, 0.42, 0.055, 1.0, 1.6) * 0.55 + c * rim * 0.55 * clamp(dot(N, back) + 0.5, 0.0, 1.0));
  o = mix(o, 1.0 - exp(-o * 1.10), smoothstep(0.32, 1.1, max(o.r, max(o.g, o.b))));
  if (!(o.r >= 0.0 && o.g >= 0.0 && o.b >= 0.0 && o.r + o.g + o.b < 50.0)) o = c * 0.6;
#ifdef BLEND
  gl_FragColor = vec4(o, a);
#else
  gl_FragColor = vec4(o, 1.0);
#endif
  #include <colorspace_fragment>
}`;
const DEEP = COVER + `uniform float relief; void main() { float a = cover(); ${PICK} gl_FragColor = vec4(gl_FragCoord.z, 0.0, 0.0, 1.0); }`;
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
uniform sampler2D depth; uniform vec3 stain; varying vec4 vSun; float h21(vec2 p) { vec3 a = fract(vec3(p.xyx) * vec3(.1031, .1030, .0973)); a += dot(a, a.yzx + 33.33); return fract((a.x + a.y) * a.z); }
void main() { vec3 p = vSun.xyz / vSun.w * 0.5 + 0.5; if (p.x < 0.01 || p.x > 0.99 || p.y < 0.01 || p.y > 0.99) discard; float s = 0.0; for (int i = 0; i < 6; i++) { float f = float(i) * 3.7; float d = texture2D(depth, p.xy + 0.010 * vec2(h21(gl_FragCoord.xy + f) - 0.5, h21(gl_FragCoord.yx - f) - 0.5)).r; s += step(d + 0.003, p.z) * exp(-max(0.0, p.z - d - 0.010) * 30.0) / 6.0; }
  gl_FragColor = vec4(mix(vec3(1.0), stain, s * 0.95), 1.0);
  #include <colorspace_fragment>
}`;

let shared; // the picture of the strands and the shadow map serve every figure
/** Grow fine hair on a figure. Returns null for one without hair. */
export function fine(renderer, scene, vrm, look) {
  let hair, face; const toon = [], other = [], skins = [], seen = new Set();
  vrm.scene.traverse((m) => { if (!m.isMesh) return; const n = [].concat(m.material)[0].name.split(' ')[0]; if (n === 'hair') { toon.push(m); hair ??= m; } else { other.push(m); if (n === 'face') face ??= m; if (['face', 'neck', 'body', 'top', 'collar'].includes(n) && !seen.has(n) && m.isSkinnedMesh) { seen.add(n); skins.push([m, n]); } } });
  if (!hair) return null;
  const { out } = guides(hair.geometry), ribbons = build(cards(out)), loose = build(wisps(out));
  { const b = hair.geometry.attributes.aBase, P = hair.geometry.attributes.position; let top = -9, z0 = 9, z1 = -9; for (let i = 0; i < b.count; i++) if (b.getZ(i) === 1) { top = Math.max(top, P.getY(i)); z0 = Math.min(z0, P.getZ(i)); z1 = Math.max(z1, P.getZ(i)); } light(hair.geometry, [ribbons, loose], top > 0 ? new V(0, top - 0.108, (z0 + z1) / 2) : null); }
  if (!shared) { const big = Math.min(4096, renderer.capabilities.maxTextureSize), sheet = atlas(big, big / 2); sheet.anisotropy = Math.min(8, renderer.capabilities.getMaxAnisotropy()); shared = { sheet, map: new THREE.WebGLRenderTarget(1024, 1400, { type: THREE.HalfFloatType, minFilter: THREE.NearestFilter, magFilter: THREE.NearestFilter }) }; }
  let reach = 2.2; { const uv = hair.geometry.attributes.uv; for (let i = 0; i < uv.count; i++) { const w = uv.getY(i); if (w < 0.45) reach = Math.max(reach, 1.2 + (0.45 - w) / 0.45 * 6); } }
  const sunCam = new THREE.OrthographicCamera(-0.33, 0.33, 0.45, -0.45, 1, 2), num = (value) => ({ value }), C = (r, g, b) => num(new THREE.Color(r, g, b)), white = new THREE.Color(0xffffff);
  const U = { atlas: num(shared.sheet), airy: num(1), toon: num(0), shine: num(1), relief: num(0), sink: num(0.0010), view: num(new THREE.Vector2(1, 1)), sun: num(new THREE.Matrix4()), depth: num(shared.map.texture), color: num(new THREE.Color()), tips: num(new THREE.Color()), key: num(new V()), back: num(new V()), keyC: C(2.05, 1.95, 1.80), backC: C(1.25, 1.35, 1.6), skyC: C(0.78, 0.81, 0.90), groundC: C(0.50, 0.41, 0.38), reach: num(reach) };
  const mk = (f, d, more = {}) => new THREE.ShaderMaterial({ vertexShader: VERT, fragmentShader: f, uniforms: U, side: THREE.DoubleSide, defines: d, ...more }), mine = [];
  const add = (geo, mat, like, order = 0) => { const m = new THREE.SkinnedMesh(geo, mat); m.bind(like.skeleton, like.bindMatrix); m.frustumCulled = false; m.renderOrder = order; like.parent.add(m); mine.push(m); return m; };
  const solid = [hair.geometry, ribbons].map((geo, k) => { const m = add(geo, mk(FRAG, { KIND: k }), hair); m.userData = { look: m.material, deep: mk(DEEP, { KIND: k }) }; return m; });
  const soft = [ribbons, loose].map((geo, i) => add(geo, mk(FRAG, { KIND: i + 1, BLEND: 1 }, { transparent: true, depthWrite: false, depthFunc: THREE.LessDepth }), hair, 5 + i));
  const shade = skins.map(([m, k]) => add(m.geometry, new THREE.ShaderMaterial({ vertexShader: SKINV, fragmentShader: SKINF, uniforms: { ...U, stain: /top|collar/.test(k) ? C(0.74, 0.70, 0.80) : C(0.80, 0.58, 0.55) }, blending: THREE.MultiplyBlending, transparent: true, premultipliedAlpha: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -1, polygonOffsetUnits: -2 }), m, 1));
  toon.forEach((m) => { m.visible = false; });
  // Lit as fibres, hair needs a deeper colour than flat paint to look the same.
  const deeper = (hex) => { const c = new THREE.Color(hex), h = c.getHSL({}, THREE.SRGBColorSpace); return c.setHSL(h.h, h.s * 0.92, h.l * 0.76, THREE.SRGBColorSpace); };
  const head = new V(), r = new V(), u = new V(), f = new V();
  const api = {
    set(o) { if (o.color) U.color.value.copy(deeper(o.color)); if (o.tips) U.tips.value.copy(deeper(o.tips)); for (const k of ['toon', 'airy', 'shine']) if (o[k] !== undefined) U[k].value = o[k]; },
    /** Light and shadow for this moment; call it before the scene is drawn. */
    prepare(cam) {
      vrm.humanoid.getRawBoneNode('head').getWorldPosition(head); head.y += 0.03; const z = cam.position.distanceTo(head); cam.updateMatrixWorld(); U.relief.value = 0.0011 * cam.near * cam.far / ((cam.far - cam.near) * z * z);
      r.setFromMatrixColumn(cam.matrixWorld, 0); u.setFromMatrixColumn(cam.matrixWorld, 1); f.setFromMatrixColumn(cam.matrixWorld, 2);
      U.key.value.set(0, 0, 0).addScaledVector(r, 0.42).addScaledVector(u, 0.95).addScaledVector(f, 0.75).normalize(); U.back.value.set(0, 0, 0).addScaledVector(r, -0.75).addScaledVector(u, 0.55).addScaledVector(f, -0.65).normalize();
      sunCam.position.copy(head).addScaledVector(U.key.value, 1.5); sunCam.up.copy(u); sunCam.lookAt(head); sunCam.updateMatrixWorld(); U.sun.value.multiplyMatrices(sunCam.projectionMatrix, sunCam.matrixWorldInverse);
      const hidden = [...other, ...shade, ...soft], vis = hidden.map((m) => m.visible), bg = scene.background; hidden.forEach((m) => { m.visible = false; }); solid.forEach((m) => { m.material = m.userData.deep; }); scene.background = white;
      renderer.setRenderTarget(shared.map); renderer.render(scene, sunCam); renderer.setRenderTarget(null);
      hidden.forEach((m, i) => { m.visible = vis[i]; }); solid.forEach((m) => { m.material = m.userData.look; }); scene.background = bg; renderer.getDrawingBufferSize(U.view.value);
    },
    /** Back to toon hair. */
    dispose() { toon.forEach((m) => { m.visible = true; }); for (const m of mine) { m.removeFromParent(); m.material.dispose(); m.userData.deep?.dispose(); } ribbons.dispose(); loose.dispose(); },
  };
  api.set(look); return api;
}
