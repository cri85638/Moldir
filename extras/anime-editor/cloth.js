// Clothes with a life of their own. The engine lets them fall and swing (crates/sculta-anime/src/sim/live.rs): it is
// told where the bones are, and answers how every garment would lie at rest for them to carry it. So an answer that
// comes a little late only makes the cloth lag, never leave the body. On the page only: a .vrm holds the cut of the
// clothes and bones to swing them.
import * as THREE from 'three';

const round = (x) => Math.round(x * 1e5) / 1e5;

export class Cloth {
  constructor(vrm, stage, engine) {
    Object.assign(this, { vrm, stage, engine, on: true, wind: new THREE.Vector3(), ready: false, busy: false, gone: false, late: 0, all: [], bones: [], fits: [], tension: false, since: 0 });
    this.hang();
  }
  /** Asks for the garments, and finds their meshes and bones on the page. */
  async hang() {
    let said; try { ({ said } = await this.engine.ask({ do: 'hang' })); } catch { return; } if (this.gone || !said.pieces.length) return;
    const bones = new Map(); this.vrm.scene.traverse((o) => { if (!o.isSkinnedMesh) return; o.skeleton.bones.forEach((b, i) => { if (!bones.has(b.name)) bones.set(b.name, { node: b, back: o.skeleton.boneInverses[i] }); }); });
    // What the engine has by now may be a newer figure than the one that is shown.
    this.bones = said.bones.map((n) => bones.get(n)); this.all = said.pieces.map((p) => ({ ...p, mesh: this.stage.meshes.find((m) => m.name === p.name && m.nth === p.nth)?.mesh }));
    if (this.all.some((p) => p.mesh?.geometry.attributes.position.count !== p.n)) return;
    for (const p of this.all) {
      const g = p.mesh.geometry; p.pos = g.attributes.position.array.slice(); p.nrm = g.attributes.normal.array.slice();
      for (const k of ['position', 'normal']) { const a = new THREE.BufferAttribute(g.attributes[k].array.slice(), 3); a.setUsage(THREE.DynamicDrawUsage); g.setAttribute(k, a); }
      if (!g.attributes.tight) g.setAttribute('tight', new THREE.BufferAttribute(new Float32Array(p.n).fill(-9), 1));
    }
    this.ready = true;
  }
  /** After vrm.update: everything goes on by `dt`, as soon as the engine has time for it. */
  step(dt) {
    this.late = Math.min(0.05, this.late + dt); if (!this.ready || !this.on || this.busy || dt <= 0) return;
    this.vrm.humanoid.getRawBoneNode('hips').updateWorldMatrix(true, true); const m = this.m_ ??= new THREE.Matrix4(), at = [];
    for (const b of this.bones) { if (!b) { at.push(1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0); continue; } const e = m.multiplyMatrices(b.node.matrixWorld, b.back).elements; for (let r = 0; r < 3; r++) at.push(round(e[r]), round(e[4 + r]), round(e[8 + r]), round(e[12 + r])); }
    this.busy = true; const now = performance.now(), say = this.tension && now - this.since > 500, q = { do: 'swing', at, dt: this.late, wind: this.wind.toArray().map(round), floor: 0, tight: this.tension, say }; this.late = 0; if (say) this.since = now;
    this.engine.ask(q).then((r) => { this.busy = false; if (!this.gone && this.on && this.ready) this.lay(r); }, () => { this.busy = false; this.ready = false; });
  }
  lay({ said, data }) {
    const all = new Float32Array(data); let i = 0;
    for (const p of this.all) { const a = p.mesh.geometry.attributes; a.position.array.set(all.subarray(i, i += 3 * p.n)); a.normal.array.set(all.subarray(i, i += 3 * p.n)); a.position.needsUpdate = a.normal.needsUpdate = true; }
    if (i < all.length) for (const p of this.all) { const a = p.mesh.geometry.attributes.tight; a.array.set(all.subarray(i, i += p.n)); a.needsUpdate = true; }
    if (said.fits) { this.fits = said.fits; this.told?.(said.fits); }
  }
  /** Lies as it is cut again. */
  reset() { for (const p of this.all) if (p.pos) { const a = p.mesh.geometry.attributes; a.position.array.set(p.pos); a.normal.array.set(p.nrm); a.position.needsUpdate = a.normal.needsUpdate = true; } }
  drop() { this.gone = true; this.ready = false; this.reset(); }
}
