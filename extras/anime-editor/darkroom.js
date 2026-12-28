// Pictures by the engine: cloth that falls and folds, soft shadows, light that goes into skin. They take some seconds,
// so they are made by an engine of their own beside the one that answers the page.
import * as THREE from 'three';
import { Engine } from './engine.js';
import { NAMES } from './bones.js';
import { calls, studio } from './recipe.js';
import { act, download, el } from './ui.js';

const deg = THREE.MathUtils.radToDeg, round = (x) => +x.toFixed(4);

/** Parts that change how clothes fall. */
const WORN = ['body', 'wear', 'drape', 'layer', 'brush', 'bucket', 'sticker', 'erase', 'blur', 'tone'];

export class Darkroom {
  constructor(app) { this.app = app; this.engine = null; this.told = new Set(); this.busy = false; }

  /** The figure as it stands on the page, for the engine: every bone, the face and the camera. */
  scene([w, h], share) {
    const { live, stage, doc } = this.app, human = live.vrm.humanoid, e = new THREE.Euler(), joints = [];
    for (const n of [...NAMES, 'leftEye', 'rightEye']) { const b = human.getNormalizedBoneNode(n); if (!b) continue; e.setFromQuaternion(b.quaternion, 'ZYX'); joints.push([n, ...[e.x, e.y, e.z].map((a) => round(deg(a)))]); }
    const hips = human.getRawBoneNode('hips').getWorldPosition(new THREE.Vector3()), from = (p) => p.clone().sub(hips).toArray().map(round), { cam, orbit } = stage;
    const face = Object.entries(live.faces).filter(([, k]) => k > 0.01).map(([n, k]) => k < 0.99 ? `${n}:${round(k)}` : n).join(' ');
    return { do: 'take', base: doc.base, parts: calls(doc), joints, face, eye: from(cam.position), at: from(orbit.target), lens: round(2 * deg(Math.atan(stage.half * share))), w, h };
  }
  /** Where the light stands from the viewer, as the engine takes it. */
  light() { const w = this.app.stage.way, m = this.app.stage.cam.matrixWorld, x = new THREE.Vector3(), y = new THREE.Vector3(), z = new THREE.Vector3(); m.extractBasis(x, y, z); return [Math.atan2(w.dot(x), w.dot(z)), Math.asin(Math.max(-1, Math.min(1, w.dot(y))))].map((a) => round(deg(a))); }

  /** The engine of the darkroom, with what the page has brought. It goes away when it has had nothing to do for a while. */
  async hire() {
    clearTimeout(this.rest); this.engine ??= new Engine(WORKER); for (const [id, data] of Object.entries(this.app.doc.assets)) if (!this.told.has(id)) { this.told.add(id); await this.engine.ask({ do: 'asset', name: id, data }); }
    return this.engine;
  }
  leave() { clearTimeout(this.rest); this.rest = setTimeout(() => { if (this.busy || this.falling) return; this.engine?.worker.terminate(); this.engine = null; this.told.clear(); }, 90000); }

  /** Lets the clothes fall on the figure at ease, and gives the page the folds they fall into. Only what is worn and what it is worn on matters. */
  async folds() {
    const { app } = this, own = calls(app.doc), key = JSON.stringify([app.doc.base, own.filter(([k]) => WORN.includes(k))]); if (this.falling || this.busy) return; if (this.key === key && this.fell) { app.stage.woven(this.fell); return; }
    this.falling = true;
    try { const e = await this.hire(); await e.ask({ do: 'make', base: app.doc.base, parts: own }); const r = await e.ask({ do: 'weave', folds: true }); if (JSON.stringify([app.doc.base, calls(app.doc).filter(([k]) => WORN.includes(k))]) === key) { this.key = key; this.fell = r; await app.chain; app.stage.woven(r); } } catch { /* The clothes keep the maps without folds. */ } finally { this.falling = false; this.leave(); }
  }

  async develop() {
    if (this.busy) return null; this.busy = true; const { app } = this, p = app.photo, s = p.shot, size = p.measure;
    try {
      await app.settled(); const q = this.scene(size, p.rect.h / app.stage.fitted[1]), k = studio(s), f = s.final; delete k.lens; delete k.light;
      // A light with a name has a place, colours and a wall of its own; the page's own stands where it is seen.
      q.parts.push(['photo', null, { ...k, light: f.mood === 'own' ? this.light() : f.mood, shadow: f.shadow, skin: f.skin, relief: f.relief, occlusion: f.occlusion, shine: f.shine, ...(s.behind === 'image' ? { background: 'clear' } : {}) }], ['drape', 'fine', { folds: f.folds, ...(s.wind.some(Boolean) ? { wind: [s.wind[0] * 9, -s.wind[2] * 9, s.wind[1] * 9] } : {}) }]);
      const r = await (await this.hire()).ask(q), { w, h } = r.said, c = el('canvas', { width: w, height: h }), g = c.getContext('2d'), own = el('canvas', { width: w, height: h });
      own.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(r.data), w, h), 0, 0); if (s.behind === 'image') g.drawImage(await p.painted(w, h, true), 0, 0); g.drawImage(own, 0, 0);
      return c;
    } finally { this.busy = false; this.leave(); }
  }
  /** Makes one and shows it over the stage, to keep it or not. */
  async open() {
    const { app } = this, from = performance.now(); if (this.busy) return; document.querySelector('.final')?.remove();
    const say = () => { app.note(`Haciendo la foto final… ${Math.round((performance.now() - from) / 1000)} s`); }, tick = setInterval(say, 1000); say(); app.draw();
    try { const c = await this.develop(); clearInterval(tick); app.note(''); this.show(c); } catch (e) { clearInterval(tick); app.note(`No salió la foto (${e.message})`, true); } app.draw();
  }
  show(c) {
    const box = el('div', { className: 'final', role: 'dialog', 'aria-label': 'Foto final' }, c, el('div', { className: 'acts-row' }, act('Guardar', () => c.toBlob((b) => { download(b, `${this.app.photo.name}-final.png`); this.app.note('Foto guardada'); }, 'image/png'), { ic: 'save', main: true }), act('Cerrar', () => box.remove(), { ic: 'close' })));
    document.querySelector('#stage').append(box);
  }
}
