// What is seen: the figure as the engine makes it, its pictures, the camera and the light.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { FullScreenQuad } from 'three/examples/jsm/postprocessing/Pass.js';
import { UnrealBloomPass } from 'three/examples/jsm/postprocessing/UnrealBloomPass.js';
import { VRMLoaderPlugin, VRMUtils } from '@pixiv/three-vrm';
import { bytes, floats, whole } from './engine.js';
import { LIGHT, pieceName, UNPAINTED } from './catalog.js';
import { lit, Shade } from './light.js';

const FOV = 22;
/** How much sooner the deepest furrow of cloth turns to shade than the cloth around it, as in the engine's files. */
const SHUT = 0.45;
export const HAIRY = (n) => /^hair(_ties|_gold|_pearls|_\d)?$/.test(n);
/** The usual light: a key light over the viewer's right shoulder, and enough in the shade. */
export { LIGHT };

export class Stage {
  constructor(canvas) {
    this.canvas = canvas;
    const r = this.renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true, canvas, powerPreference: 'high-performance' }); r.setClearColor(0, 0);
    this.scene = new THREE.Scene(); this.cam = new THREE.PerspectiveCamera(FOV, 1, 0.05, 60);
    this.orbit = new OrbitControls(this.cam, canvas); this.orbit.enableDamping = true; this.orbit.dampingFactor = 0.12; this.orbit.minDistance = 0.25; this.orbit.maxDistance = 40;
    this.key = new THREE.DirectionalLight(); this.fill = new THREE.AmbientLight(); this.scene.add(this.key, this.key.target, this.fill); this.shade = new Shade(r, this.key);
    /** Helpers of the tools: drawn over the figure, never in a picture. */
    this.over = new THREE.Group(); this.scene.add(this.over);
    this.loader = new GLTFLoader(); this.loader.register((p) => new VRMLoaderPlugin(p));
    this.pictures = new Map(); this.tiles = new Map(); this.threads = []; this.tension = false; this.toons = []; this.pieces = []; this.meshes = []; this.vrm = null; this.loose = null; this.solo = ''; this.wire = false;
    this.size = { top: 1.6, chin: 1.35 }; this.framed = ''; this.arms = false; this.light = { ...LIGHT }; this.bloom = null; this.fitted = [0, 0];
    this.at0 = new THREE.Vector3(); this.ray_ = new THREE.Raycaster(); this.at = new THREE.Vector2();
  }

  /** Shows what an answer of the engine has changed. Tells whether there is a new figure. */
  async apply({ said, data }) {
    const masks = new Set((said.toons ?? []).map((t) => t.mask));
    for (const p of said.pictures ?? []) { this.pictures.get(p.id)?.dispose(); this.pictures.set(p.id, this.picture(bytes(data, p.at).slice(), p.w, p.h, !masks.has(p.id))); }
    const all = said.kind === 'all'; let old;
    if (all) old = await this.load(bytes(data, said.file).slice().buffer);
    if (said.toons) {
      // Its maps are made later: until then it keeps the ones it had.
      const old = new Map(this.toons.map((t) => [t.name, t.weave])); for (const t of said.toons) t.weave = old.get(t.name); this.toons = said.toons; this.pieces = said.pieces;
    }
    if (said.kind === 'hair') this.hang(said.hair, data); else if (all) this.unhang();
    if (said.toons) this.dress();
    if (old) { this.scene.remove(old.scene); VRMUtils.deepDispose(old.scene); this.scene.add(this.vrm.scene); } else if (all) this.scene.add(this.vrm.scene);
    if (said.toons) this.tidy();
    return all;
  }
  picture(data, w, h, seen = true) {
    const t = new THREE.DataTexture(data, w, h, THREE.RGBAFormat); t.colorSpace = seen ? THREE.SRGBColorSpace : THREE.NoColorSpace; t.wrapS = THREE.RepeatWrapping; t.wrapT = THREE.ClampToEdgeWrapping;
    t.magFilter = THREE.LinearFilter; t.minFilter = THREE.LinearMipmapLinearFilter; t.generateMipmaps = true; t.anisotropy = Math.min(4, this.renderer.capabilities.getMaxAnisotropy()); t.needsUpdate = true; return t;
  }
  async load(buffer) {
    // The loader remarks on the draft of the limits for every single lock.
    const say = console.warn; console.warn = (...a) => { if (!/VRMC_springBone_limit/.test(a[0])) say(...a); }; let g; try { g = await this.loader.parseAsync(buffer, ''); } finally { console.warn = say; } const old = this.vrm, seen = {};
    this.vrm = g.userData.vrm; this.vrm.scene.updateMatrixWorld(true); this.meshes = [];
    this.vrm.scene.traverse((o) => { if (!o.isMesh) return; o.frustumCulled = false; this.meshes.push({ mesh: o, k: g.parser.associations.get(o)?.meshes ?? 0 }); });
    this.meshes.sort((a, b) => a.k - b.k); for (const m of this.meshes) { m.name = [m.mesh.material].flat()[0].name; m.nth = seen[m.name] = (seen[m.name] ?? -1) + 1; lit(m.mesh, m.name); }
    return old;
  }
  /** The toon of the piece with this name. */
  toonOf(name, nth = 0) { const p = this.pieces.filter((p) => p.name === name)[nth]; return p && this.toons[p.toon]; }
  dress() {
    const loose = this.loose?.children.map((mesh) => ({ mesh, name: mesh.userData.name, nth: mesh.userData.nth })) ?? [];
    for (const { mesh, name, nth } of [...this.meshes, ...loose]) {
      const t = this.toonOf(name, nth); if (!t) continue; const map = this.pictures.get(t.map), mask = t.mask ? this.pictures.get(t.mask) : null, weave = this.pictures.get(t.weave) ?? null;
      for (const m of [mesh.material].flat()) {
        if (!m.isMToonMaterial) continue; m.map = map ?? null; m.shadeMultiplyTexture = map ?? null; if (mask || !m.outlineWidthMultiplyTexture) m.outlineWidthMultiplyTexture = mask;
        m.shadeColorFactor.setRGB(...t.shade); m.shadingShiftFactor = t.shift; m.shadingToonyFactor = t.toony; m.parametricRimColorFactor.setRGB(...t.rim); m.parametricRimFresnelPowerFactor = t.narrow; m.rimLightingMixFactor = t.rim.some(Boolean) ? 0.5 : 0;
        m.emissive.setRGB(...t.glow); m.outlineWidthFactor = t.line; m.outlineColorFactor.setRGB(...t.ink); m.outlineLightingMixFactor = 0;
        if (m.isOutline) { m.visible = !this.wire; continue; } m.wireframe = this.wire;
        if (Boolean(m.normalMap) !== Boolean(weave)) m.needsUpdate = true; m.normalMap = m.shadingShiftTexture = weave; m.shadingShiftTextureScale = SHUT;
      }
    }
    this.thread(); this.strain(this.tension); this.shade.tune([...this.meshes, ...loose]); this.shown();
  }
  /** The maps of the clothes, which the engine tells after the figure: slopes of seams and folds, and what lies deep; the
   *  scans they are woven of, and where on its cloth every corner lies. */
  woven({ said, data }) {
    for (const w of said.weaves) { const t = this.toons[w.toon]; if (t?.name !== w.name) continue; if (w.at && !this.pictures.has(w.id)) this.pictures.set(w.id, this.picture(bytes(data, w.at).slice(), w.w, w.h, false)); t.weave = w.id; }
    for (const t of said.tiles) { if (t.at && !this.tiles.has(t.name)) { const p = this.picture(bytes(data, t.at).slice(), t.w, t.h, false); p.wrapT = THREE.RepeatWrapping; p.anisotropy = Math.min(8, this.renderer.capabilities.getMaxAnisotropy()); this.tiles.set(t.name, { ...t, picture: p }); } }
    this.threads = said.woven.map((w) => ({ ...w, at: floats(data, w.at).slice() })); this.dress(); this.tidy();
  }
  /** Gives every garment its threads. */
  thread() {
    for (const { name, nth, tile, at } of this.threads) {
      const mesh = this.meshes.find((m) => m.name === name && m.nth === nth)?.mesh, t = this.tiles.get(tile), g = mesh?.geometry; if (!t || g?.attributes.position.count * 2 !== at.length) continue;
      if (g.attributes.cloth?.array !== at) g.setAttribute('cloth', new THREE.BufferAttribute(at, 2)); for (const m of [mesh.material].flat()) if (m.uniforms?.tile_) { m.uniforms.tile_.value = t.picture; m.uniforms.steep_.value = m.normalMap ? t.steep : 0; }
    }
  }
  /** Shows how tightly the clothes are held instead of their colours. */
  strain(on) { this.tension = on; for (const { mesh, name, nth } of this.meshes) { const worn = on && this.toonOf(name, nth)?.weave; for (const m of [mesh.material].flat()) if (m.uniforms?.strain_) m.uniforms.strain_.value = worn ? 1 : 0; } }
  /** One piece alone, or all of them; and the hair as it is worked on, or combed into fine strands, in place of the one that hangs on bones. */
  shown() { for (const { mesh, name } of this.meshes) { mesh.visible = (!this.solo || name === this.solo) && !(this.loose && HAIRY(name)) && !this.under?.has(mesh); } if (this.loose) this.loose.visible = !this.solo || HAIRY(this.solo); }
  tidy() { const used = new Set(this.toons.flatMap((t) => [t.map, t.mask, t.weave])); for (const [id, t] of this.pictures) if (!used.has(id)) { t.dispose(); this.pictures.delete(id); } }
  hang(all, data) {
    const like = [this.meshes.find((m) => m.name === 'hair')?.mesh.material ?? []].flat(), seen = {}; this.unhang(); this.loose = new THREE.Group();
    for (const p of all) {
      const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.BufferAttribute(floats(data, p.pos).slice(), 3)); g.setAttribute('normal', new THREE.BufferAttribute(floats(data, p.nrm).slice(), 3)); g.setAttribute('uv', new THREE.BufferAttribute(floats(data, p.uv).slice(), 2)); g.setIndex(new THREE.BufferAttribute(whole(data, p.index).slice(), 1));
      const mats = like.map((m) => m.clone()); mats.forEach((_, i) => g.addGroup(0, Infinity, i)); const mesh = new THREE.Mesh(g, mats); mesh.frustumCulled = false; mesh.castShadow = mesh.receiveShadow = true; mesh.userData = { name: p.name, nth: seen[p.name] = (seen[p.name] ?? -1) + 1 }; this.loose.add(mesh);
    }
    this.scene.add(this.loose);
  }
  unhang() { if (!this.loose) return; for (const m of this.loose.children) { m.geometry.dispose(); for (const x of m.material) x.dispose(); } this.loose.removeFromParent(); this.loose = null; this.shown(); }

  /** A stretch of a picture that a brush has changed. */
  patch({ said, data }) {
    const t = this.toons[said.toon]; if (!t || !said.area) return; const [x0, y0, x1, y1] = said.area, [w, h] = said.size, rows = new Uint8Array(data);
    let tex = this.pictures.get(t.map); const alone = this.toons.filter((x) => x.map === t.map).length < 2;
    if (!tex || tex.image.width !== w || tex.image.height !== h || !alone) {
      // Enlarged for painting, or shared until now.
      const px = tex && tex.image.width === w && tex.image.height === h ? tex.image.data.slice() : new Uint8Array(w * h * 4), id = alone ? t.map : `${t.map}+${said.toon}`; if (alone) tex?.dispose(); tex = this.picture(px, w, h); t.map = id; this.pictures.set(id, tex); this.rows(tex, rows, x0, y0, x1, y1); this.dress();
    } else {
      this.rows(tex, rows, x0, y0, x1, y1); const part = new THREE.DataTexture(rows, x1 - x0, y1 - y0, THREE.RGBAFormat); part.colorSpace = THREE.SRGBColorSpace; part.needsUpdate = true; this.renderer.copyTextureToTexture(part, tex, null, new THREE.Vector2(x0, y0)); part.dispose();
    }
    if (said.id && said.id !== t.map) { this.pictures.delete(t.map); this.pictures.get(said.id)?.dispose(); this.pictures.set(said.id, tex); t.map = said.id; }
  }
  rows(tex, rows, x0, y0, x1, y1) { const w = tex.image.width, n = (x1 - x0) * 4; for (let y = y0; y < y1; y++) tex.image.data.set(rows.subarray((y - y0) * n, (y - y0 + 1) * n), (y * w + x0) * 4); }
  /** The pixels of a piece: { data, width, height }. */
  pixels(name) { const t = this.toonOf(name); return t && this.pictures.get(t.map)?.image; }
  /** The pieces one can paint, each once. */
  paintable() { return [...new Set(this.pieces.map((p) => p.name))].filter((n) => !UNPAINTED.includes(n)).map((n) => [n, pieceName(n)]).sort((a, b) => a[1].localeCompare(b[1], 'es')); }

  fit() {
    const b = this.canvas.parentElement.getBoundingClientRect(), r = this.renderer; if (!b.width || !b.height) return; this.fitted = [b.width, b.height];
    r.setPixelRatio(Math.min(devicePixelRatio, 2)); r.setSize(b.width, b.height, false); this.cam.aspect = b.width / b.height; this.cam.updateProjectionMatrix(); this.bloom?.size(b.width, b.height);
  }
  /** Puts the camera before the figure: 'all', 'face' or 'back'. `arms` keeps room for arms held out. */
  frame(what) {
    this.framed = what; const { top, chin } = this.size, head = top - chin, tall = what === 'face' ? head * 1.9 : top * (this.cam.aspect < 1 ? 1.42 : 1.2), mid = what === 'face' ? chin + head * 0.42 : top * (this.cam.aspect < 1 ? 0.5 : 0.52), wide = what === 'face' ? tall * 0.78 : top * (this.arms ? 1.06 : 0.56);
    const d = Math.max(tall / 2, wide / 2 / this.cam.aspect) / this.half, back = what === 'back' ? -1 : 1; this.orbit.target.set(0, mid, 0); this.cam.position.set(d * 0.2 * back, mid + d * 0.02, d * 0.98 * back); this.orbit.update();
  }
  /** Brings a place nearer without turning round it. */
  near(p, far) { const d = this.cam.position.clone().sub(this.orbit.target).normalize(); this.orbit.target.copy(p); this.cam.position.copy(p).addScaledVector(d, far); }
  /** The ray under a pointer, as the engine takes it. */
  ray(x, y, press = 1) { const b = this.canvas.getBoundingClientRect(); this.at.set((x - b.left) / b.width * 2 - 1, 1 - (y - b.top) / b.height * 2); this.ray_.setFromCamera(this.at, this.cam); const { origin: o, direction: d } = this.ray_.ray; return [o.x, o.y, o.z, d.x, d.y, d.z, press].map((c) => +c.toFixed(6)); }
  /** The piece under a pointer, or the place on the one that is named: only for a figure that stands still. */
  hit(x, y, name) {
    this.ray(x, y); let best = null; const plain = this.plain ??= new THREE.Mesh(undefined, new THREE.MeshBasicMaterial({ side: THREE.DoubleSide })); plain.matrixAutoUpdate = false;
    const all = [...this.meshes.filter((m) => m.mesh.visible), ...(this.loose?.visible ? this.loose.children.map((mesh) => ({ mesh, name: mesh.userData.name })) : [])];
    for (const m of all) { if (name ? m.name !== name : UNPAINTED.includes(m.name)) continue; const g = m.mesh.geometry; plain.geometry = g; const groups = g.groups; g.groups = []; const [h] = this.ray_.intersectObject(plain, false); g.groups = groups; if (h && (!best || h.distance < best.far)) best = { name: m.name, point: h.point, far: h.distance }; }
    return best;
  }
  /** Where a place in the world lies on the page. */
  onPage(p) { const b = this.canvas.getBoundingClientRect(), q = p.clone().project(this.cam); return [b.left + (q.x + 1) / 2 * b.width, b.top + (1 - q.y) / 2 * b.height, q.z]; }
  get half() { return Math.tan(this.cam.fov * Math.PI / 360); }
  /** Metres a pixel is wide at a place. */
  grain(p) { return 2 * this.half * this.cam.position.distanceTo(p) / this.canvas.clientHeight; }

  lamp() {
    const l = this.light, m = this.cam.matrixWorld, [a, b] = [l.side, l.high].map((x) => x * Math.PI / 180), k = this.way ??= new THREE.Vector3(), x = new THREE.Vector3(), y = new THREE.Vector3(), z = new THREE.Vector3(); m.extractBasis(x, y, z);
    // It goes with the viewer unless it has been given a place of its own.
    if (l.fixed) k.set(Math.sin(a) * Math.cos(b), Math.sin(b), Math.cos(a) * Math.cos(b)); else if (l.side === LIGHT.side && l.high === LIGHT.high) k.copy(z).addScaledVector(x, 0.42).addScaledVector(y, 0.52); else k.set(0, 0, 0).addScaledVector(x, Math.sin(a) * Math.cos(b)).addScaledVector(y, Math.sin(b)).addScaledVector(z, Math.cos(a) * Math.cos(b));
    // Shadows are as fine as what is seen of them: the closer the view, the smaller the place they are made for.
    const { top } = this.size, seen = this.half * this.cam.position.distanceTo(this.orbit.target) * Math.max(1, this.cam.aspect) * 1.25, all = seen > 0.62 * top + 0.4, mid = this.mid_ ??= new THREE.Vector3(); if (all) mid.set(0, top * 0.52, 0).add(this.vrm?.scene.position ?? this.at0); else mid.copy(this.orbit.target); this.shade.aim(k, mid, all ? 0.62 * top + 0.4 : seen);
    this.key.color.set(l.color); this.key.intensity = Math.PI * 0.62 * l.strength; this.fill.intensity = Math.PI * 0.36 * l.fill; this.fill.color.set(0xffffff).lerp(new THREE.Color(l.color), 0.35);
  }
  /** Glow around what is bright on the figure, whatever is behind it: { strength, from }, or null. */
  glow(o) {
    const b = this.bloom; if (!o?.strength) { if (b) { b.sharp.dispose(); b.spare.dispose(); b.pass.dispose(); b.quad.material.dispose(); b.quad.dispose(); } this.bloom = null; return; }
    if (!b) {
      const [w, h] = this.fitted, sharp = new THREE.WebGLRenderTarget(w / 2, h / 2, { type: THREE.HalfFloatType }), quad = new FullScreenQuad(new THREE.ShaderMaterial({ uniforms: { map: { value: null }, solid: { value: 0 } }, vertexShader: 'varying vec2 v; void main() { v = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }', fragmentShader: 'varying vec2 v; uniform sampler2D map; uniform float solid; void main() { vec3 c = clamp(texture2D(map, v).rgb, 0.0, 1.0); gl_FragColor = vec4(c, solid * max(c.r, max(c.g, c.b))); }', blending: THREE.CustomBlending, blendSrc: THREE.OneMinusDstColorFactor, blendDst: THREE.OneFactor, blendSrcAlpha: THREE.OneMinusDstAlphaFactor, blendDstAlpha: THREE.OneFactor, depthTest: false, depthWrite: false, transparent: true }));
      this.bloom = { sharp, spare: sharp.clone(), pass: new UnrealBloomPass(new THREE.Vector2(w / 2, h / 2), 1, 0.6, 0.8), quad, size(w, h) { sharp.setSize(w / 2, h / 2); this.spare.setSize(w / 2, h / 2); this.pass.setSize(w / 2, h / 2); } };
    }
    // Its five blurs add up to three times the light; so it is as strong as in the pictures of the engine.
    Object.assign(this.bloom.pass, { strength: 0.42 * o.strength, radius: 0, threshold: (o.from ?? 0.8) ** 2.2 });
  }
  render(clear) {
    this.lamp(); const r = this.renderer, b = this.bloom; if (!b) { r.render(this.scene, this.cam); return; } const back = this.scene.background, on = this.over.visible;
    this.scene.background = null; this.over.visible = false; r.setRenderTarget(b.sharp); r.clear(); r.render(this.scene, this.cam); b.pass.render(r, b.spare, b.sharp, 0, false); this.scene.background = back; this.over.visible = on; r.setRenderTarget(null);
    r.render(this.scene, this.cam); const m = b.quad.material.uniforms; m.map.value = b.pass.renderTargetsHorizontal[0].texture; m.solid.value = clear ? 1 : 0; r.autoClear = false; b.quad.render(r); r.autoClear = true;
  }
  /** A picture `w` by `h` pixels of a part of what is seen, { x, y, w, h } on the stage, without helpers. */
  async shoot(w, h, r, clear) {
    const g = this.renderer, on = this.over.visible, [a, b] = this.fitted, ratio = g.getPixelRatio(); this.over.visible = false;
    try {
      this.cam.setViewOffset(a, b, r.x, r.y, r.w, r.h); g.setPixelRatio(1); g.setSize(w, h, false); this.bloom?.size(w, h);
      this.render(clear); return await new Promise((yes) => this.canvas.toBlob(yes, 'image/png'));
    } finally { this.over.visible = on; this.cam.clearViewOffset(); g.setPixelRatio(ratio); g.setSize(a, b, false); this.bloom?.size(a, b); this.render(); }
  }
  /** What is behind the figure: null for the light table, 'clear', or a texture or colour. */
  behind(b) { if (this.scene.background?.isTexture && this.scene.background !== b) this.scene.background.dispose(); this.scene.background = b === 'clear' ? null : b; }
}
