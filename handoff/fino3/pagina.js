import { make, THREE, act, blow } from './fino.js';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
const $ = (s) => document.querySelector(s), cv = $('canvas'), say = (t) => { $('#aviso').textContent = t; $('#aviso').hidden = !t; };
const GENTE = JSON.parse($('#gente').textContent), open = async (id) => { const b = Uint8Array.from(atob($('#' + id).textContent.trim()), (c) => c.charCodeAt(0)); return URL.createObjectURL(new Blob([await new Response(new Blob([b]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()])); };
const st = { quien: 'sora', modo: 'fino', mueve: 'quieto', tono: 'suyo', airy: 1, toon: 0, shine: 1 }; let api = null, r, cam, orb; const made = {};
try { r = new THREE.WebGLRenderer({ canvas: cv, antialias: false, powerPreference: 'high-performance' }); } catch { say('Este navegador no puede mostrar 3D (WebGL).'); }
cam = new THREE.PerspectiveCamera(20, 1, 0.05, 40); orb = new OrbitControls(cam, cv); orb.enableDamping = true; orb.enablePan = false; orb.minDistance = 0.45; orb.maxDistance = 6; cam.near = 0.2; cam.far = 14;
// Mezcla de pasadas: quieto se afina solo; en marcha se promedian las últimas.
const quad = new THREE.Mesh(new THREE.PlaneGeometry(2, 2), null), flat = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1), qs = new THREE.Scene(); quad.frustumCulled = false; qs.add(quad);
const vs = 'varying vec2 u; void main() { u = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }';
const blend = new THREE.ShaderMaterial({ vertexShader: vs, fragmentShader: 'varying vec2 u; uniform sampler2D a, b; uniform float k; void main() { gl_FragColor = mix(texture2D(b, u), texture2D(a, u), k); }', uniforms: { a: { value: null }, b: { value: null }, k: { value: 1 } }, depthTest: false, depthWrite: false });
const show = new THREE.ShaderMaterial({ vertexShader: vs, fragmentShader: 'varying vec2 u; uniform sampler2D a; void main() { vec3 c = clamp(texture2D(a, u).rgb, 0.0, 1.0); gl_FragColor = vec4(mix(12.92 * c, 1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, step(0.0031308, c)), 1.0); }', uniforms: { a: { value: null } }, depthTest: false, depthWrite: false });
let one, sum, old, W = 0, H = 0, n = 0, frame = 0, slow = 0, scale = 1;
const rt = (d) => new THREE.WebGLRenderTarget(W, H, { type: THREE.HalfFloatType, depthBuffer: d, minFilter: THREE.LinearFilter, samples: d ? 4 : 0 });
const size = () => { const b = cv.parentElement.getBoundingClientRect(), dpr = Math.min(devicePixelRatio || 1, 2) * scale; const w = Math.max(2, Math.round(b.width * dpr)), h = Math.max(2, Math.round(b.height * dpr)); if (w === W && h === H) return; W = w; H = h; r.setPixelRatio(1); r.setSize(W, H, false); cam.aspect = W / H; cam.updateProjectionMatrix(); [one, sum, old].forEach((x) => x?.dispose()); one = rt(true); sum = rt(false); old = rt(false); n = 0; };
const pass = (m, to) => { quad.material = m; r.setRenderTarget(to); r.render(qs, flat); };
const halton = (b, k) => { let f = 1, x = 0; for (; k > 0; k = Math.floor(k / b)) { f /= b; x += f * (k % b); } return x; };
let head = new THREE.Vector3(), t = 0, last = performance.now(); const from = new THREE.Vector3(), was = new THREE.Vector3();
async function pick(who) { st.quien = who; say('Peinando a ' + GENTE[who].nombre + '…'); await new Promise((k) => setTimeout(k, 30)); try { api = made[who] ??= await make(r, await open('v-' + who), GENTE[who]); } catch (e) { say('No se pudo cargar: ' + e.message); return; } api.set(st.modo); tint(); for (const k of ['airy', 'toon', 'shine']) api.shared[k].value = st[k]; act(api.vrm, 0, 'quieto'); api.vrm.update(1 / 60); api.vrm.springBoneManager.reset(); const h = api.vrm.humanoid.getRawBoneNode('head').getWorldPosition(new THREE.Vector3()); const dy = h.y + 0.045 - head.y; head.set(0, h.y + 0.045, 0.02); if (!from.lengthSq()) cam.position.set(0.55, head.y + 0.05, 1.45); else cam.position.y += dy; from.set(1, 1, 1); orb.target.copy(head); say(''); n = 0; paint(); window.listo = true; }
const TONOS = { negro: ['#17131a', '#2c2430'], castano: ['#4a2c1c', '#7d5434'], rubio: ['#b08a4a', '#dcc084'], rojo: ['#8c3416', '#c0622c'], platino: ['#b9b2ac', '#e2ddd6'], rosa: ['#b8506e', '#e79ab0'], azul: ['#24406e', '#5f8fc4'] }, tint = () => { const g = GENTE[st.quien], t = TONOS[st.tono] ?? [g.color, g.tips]; api?.tint(...t); };
const DUR = { girar: 6.4, cabeza: 4, viento: 5 };
function loop(now) {
  requestAnimationFrame(loop); const dt = Math.min(0.05, (now - last) / 1000); last = now; if (!api || !r) return; size(); orb.update();
  const moving = st.mueve !== 'quieto'; t += dt; const steps = Math.max(1, Math.round(dt * 60)); for (let i = 0; i < steps; i++) { const w = act(api.vrm, moving ? t % (DUR[st.mueve] * 100) : 0, st.mueve); blow(api.vrm, w, t); if (moving) api.vrm.update(1 / 60); } if (moving) api.vrm.scene.updateMatrixWorld(true);
  const turned = was.distanceToSquared(cam.position) > 1e-9; was.copy(cam.position); if (moving || turned) n = 0; if (n > 40) return; n++;
  const passes = 1;
  for (let p = 0; p < passes; p++) { frame++; api.shared.frame.value = frame % 64; cam.updateMatrixWorld(); api.light(cam, head); cam.setViewOffset(W, H, halton(2, frame % 64 + 1) - 0.5, halton(3, frame % 64 + 1) - 0.5, W, H); const live = moving || turned; api.shared.live.value = 1; api.draw(cam, one); [sum, old] = [old, sum]; blend.uniforms.a.value = one.texture; blend.uniforms.b.value = old.texture; blend.uniforms.k.value = live ? 1 : Math.max(1 / 40, 1 / n); pass(blend, sum); }
  cam.clearViewOffset(); show.uniforms.a.value = sum.texture; pass(show, null); slow = slow * 0.9 + dt * 100; if (slow > 55 && scale > 0.6) { scale *= 0.85; slow = 20; }
}
function paint() { for (const b of document.querySelectorAll('[data-k]')) b.setAttribute('aria-pressed', String(st[b.dataset.k]) === b.dataset.v); }
document.addEventListener('click', (e) => { const b = e.target.closest('[data-k]'); if (!b) return; const { k, v } = b.dataset; if (k === 'quien') return pick(v), paint(); st[k] = v; if (k === 'modo') api?.set(v); if (k === 'tono') tint(); if (k === 'mueve' && v === 'quieto') { act(api.vrm, 0, 'quieto'); api.vrm.springBoneManager.reset(); for (let i = 0; i < 40; i++) api.vrm.update(1 / 60); } t = 0; n = 0; paint(); });
for (const k of ['airy', 'toon', 'shine']) $('#' + k).addEventListener('input', (e) => { st[k] = +e.target.value; if (api) api.shared[k].value = st[k]; n = 0; });
addEventListener('resize', () => { n = 0; }); if (r) { pick('sora'); requestAnimationFrame(loop); }
