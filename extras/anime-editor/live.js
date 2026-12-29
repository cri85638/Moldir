// The figure in motion: its pose, its moves, hair and cloth that swing, and the face it makes.
import * as THREE from 'three';
import { act, blow, hang, stride } from './moves.js';
import { dance, mood } from './dance.js';
import { Solid, covered } from './solid.js';
import { Cloth } from './cloth.js';
import { Details, facing, shy, shyFace } from './shy.js';

const OWN = ['startled', 'wince', 'shy', 'shock', 'pout', 'blinkLeft', 'blinkRight'], SHUT = ['happy', 'laugh', 'surprised', 'startled', 'shock', 'wince', 'wink', 'blink'];

export class Live {
  constructor(stage, rig, hands) {
    Object.assign(this, { stage, rig, hands, vrm: null, solid: null, joints: null, details: null, cloth: null, arms: 1.2, move: '', since: 0, wind: 0, wish: { firm: true, loose: true, blink: true, follow: false }, still: false, made: false });
    /** Expressions and how much of each, where the eyes look, wind as (x, y, z), a movement from a file. */
    this.faces = {}; this.gaze = [0, 0]; this.air = [0, 0, 0]; this.film = null; this.eyes = new THREE.Vector3(); this.steady = true;
    this.off = new THREE.Vector3(); this.goal = new THREE.Vector3(); this.side = new THREE.Vector3(); this.shake = false; let hold = null; const c = stage.canvas;
    // Shaking the figure by hand: it follows the pointer and swings back when let go.
    c.addEventListener('pointerdown', (e) => { if (!this.shake || !e.isPrimary) return; hold = [e.clientX, e.clientY]; c.setPointerCapture(e.pointerId); });
    c.addEventListener('pointermove', (e) => { if (!hold || !e.isPrimary) return; const k = stage.grain(stage.orbit.target); this.goal.set((e.clientX - hold[0]) * k, (hold[1] - e.clientY) * k, 0); });
    for (const n of ['pointerup', 'pointercancel']) c.addEventListener(n, (e) => { if (e.isPrimary) { hold = null; this.goal.set(0, 0, 0); } });
  }
  /** A new figure. What keeps limbs apart and moves the clothes is made when it is needed. */
  wear(vrm) {
    this.cloth?.drop(); Object.assign(this, { vrm, solid: null, joints: null, details: null, cloth: null, made: false }); this.arms = hang(vrm); this.step = stride(vrm); this.rig.wear(vrm);
    // While somebody is still pulling at a measure, the figure is shown without them.
    clearTimeout(this.later); if (this.still) this.rest(); else if (!this.woken) this.wake(); else { this.home(); vrm.scene.updateMatrixWorld(true); this.pose(0); vrm.springBoneManager?.reset(); this.later = setTimeout(() => { if (!this.still) this.wake(); }, 420); }
  }
  wake() {
    const { vrm, stage } = this; clearTimeout(this.later); if (!vrm) return; this.woken = true;
    if (!this.made) { vrm.humanoid.resetNormalizedPose(); this.home(); vrm.scene.updateMatrixWorld(true); this.solid = new Solid(vrm); this.joints = facing(vrm, this.solid.rig, this.solid); covered(vrm); this.cloth = new Cloth(vrm, stage, stage.engine); this.cloth.on = this.wish.loose; this.cloth.tension = this.stage.tension; this.cloth.told = this.told; this.made = true; this.pose(0); vrm.springBoneManager?.reset(); }
    stage.shown(); this.watch();
  }
  home() { const g = this.vrm.scene; g.position.set(0, 0, 0); g.rotation.set(0, 0, 0); }
  /** Stands as in its file, arms straight out and nothing moving, so that tools meet it where the engine has it. Skin under clothes is not drawn here either. */
  rest() {
    const { vrm } = this; if (!vrm) return; this.cloth?.drop(); covered(vrm); this.made = false; this.cloth = null; vrm.humanoid.resetNormalizedPose(); this.home();
    const e = vrm.expressionManager; for (const x of e?.expressions ?? []) x.weight = 0; e?.update(); if (vrm.lookAt) { vrm.lookAt.target = null; vrm.lookAt.reset(); } vrm.springBoneManager?.reset(); vrm.update(0); vrm.springBoneManager?.reset(); vrm.scene.updateMatrixWorld(true); this.stage.shown();
  }
  freeze(on) { if (on === this.still) return; this.still = on; this.rig.freeze = on; if (on) this.rest(); else this.wake(); }
  watch() { const l = this.vrm?.lookAt; if (!l) return; l.target = this.wish.follow ? this.stage.cam : null; if (!this.wish.follow) l.reset(); }
  start(kind) { this.move = kind; this.film = null; this.since = performance.now() / 1000; this.solid?.reset(); }
  play(frames) { this.move = ''; this.film = { frames, long: frames.at(-1).time || 0 }; this.since = performance.now() / 1000; this.solid?.reset(); }
  get busy() { return Boolean(this.move || this.film); }
  bone(n, x, y, z) { this.vrm.humanoid.getNormalizedBoneNode(n)?.rotation.set(x, y, z); }
  screen(f, t) {
    const { frames, long } = f, x = long ? t % long : 0; let k = frames.findIndex((g) => g.time > x); if (k < 0) k = frames.length - 1; const a = frames[Math.max(0, k - 1)], b = frames[k], s = b.time > a.time ? (x - a.time) / (b.time - a.time) : 0, h = this.vrm.humanoid, q = new THREE.Quaternion(), p = new THREE.Quaternion();
    h.resetNormalizedPose(); this.home(); for (const [n, u] of Object.entries(a.turns)) { const node = h.getNormalizedBoneNode(n); if (node) node.quaternion.copy(q.fromArray(u)).slerp(p.fromArray(b.turns[n] ?? u), s); }
    const hips = h.getNormalizedBoneNode('hips'), rest = h.normalizedRestPose.hips.position; hips.position.set(...[0, 1, 2].map((i) => rest[i] + a.hips[i] + (b.hips[i] - a.hips[i]) * s));
    return Object.fromEntries(Object.keys({ ...a.faces, ...b.faces }).map((n) => [n, (a.faces[n] ?? 0) + ((b.faces[n] ?? 0) - (a.faces[n] ?? 0)) * s]));
  }
  shaken(dt) {
    if (this.off.lengthSq() < 1e-9 && this.goal.lengthSq() === 0) return;
    this.off.lerp(this.goal, 1 - Math.exp(-13 * dt)); this.side.setFromMatrixColumn(this.stage.cam.matrixWorld, 0); const g = this.vrm.scene; g.position.addScaledVector(this.side, this.off.x); g.position.y += this.off.y; g.rotation.y += Math.max(-0.7, Math.min(0.7, this.off.x * 1.2));
  }
  /** One moment: `dt` seconds after the last. */
  pose(dt) {
    const { vrm, move, rig } = this, t = performance.now() / 1000, a = Math.sin(t * 1.6), dancing = move === 'bailar', hiding = move === 'pena', busy = this.busy; let film = null;
    const w = act(vrm, move ? t - this.since : 0, dancing || hiding ? 'quieto' : move || 'quieto', this.arms, this.step);
    if (this.film) film = this.screen(this.film, t - this.since);
    if (dancing) dance(vrm, t - this.since);
    if (hiding && this.joints) shy(vrm, this.joints, t - this.since);
    if (!busy) { const down = Math.min(1.16, this.arms); this.bone('leftUpperArm', 0.05, 0, -down - a * 0.02); this.bone('rightUpperArm', 0.05, 0, down + a * 0.02); this.bone('leftLowerArm', 0, -0.25, -0.08); this.bone('rightLowerArm', 0, 0.25, 0.08); this.bone('spine', 0.008 * a, 0, 0); }
    if (!this.film) rig.apply(busy, this.hands()); if (!busy) rig.ground(); this.shaken(dt); if (this.wish.firm && !this.film && this.solid) { this.solid.posed = !this.move; this.solid.solve(Math.max(dt, 1 / 240)); }
    const [ax, ay, az] = this.air, blowing = w || Math.hypot(ax, ay, az); if (blowing || this.wind) blow(vrm, w || blowing, t, w ? null : [ax, ay, az]); this.wind = blowing;
    // The face: what a movement brings, unless one was chosen.
    const e = vrm.expressionManager, mine = Object.entries(this.faces).filter(([, k]) => k > 0.004), own = Object.fromEntries(mine), brings = mine.length ? null : film ?? (dancing ? mood(t - this.since) : null);
    for (const x of e.expressions) { const n = x.expressionName; if (!/^[A-Z]/.test(n) && !/^look/.test(n)) x.weight = own[n] ?? brings?.[n] ?? 0; }
    const f = hiding && this.joints && shyFace(t - this.since, this.joints), acts = f && !mine.length; if (acts) { for (const n of OWN) e.setValue(n, f.set[n] ?? 0); for (const n of ['relaxed', 'happy', 'blink', 'aa']) e.setValue(n, f.set[n]); }
    if (vrm.lookAt && !this.wish.follow) { vrm.lookAt.yaw = f ? f.yaw : this.gaze[0]; vrm.lookAt.pitch = f ? f.pitch : this.gaze[1]; }
    if (!acts && this.wish.blink && !own.blink && !mine.some(([n, k]) => SHUT.includes(n) && k > 0.4) && !(film && 'blink' in film)) e.setValue('blink', t % 4.1 < 0.12 ? 1 : 0);
    vrm.update(dt);
    const far = this.stage.cam.position.distanceTo(vrm.humanoid.getRawBoneNode('head').getWorldPosition(this.eyes)); if (f) (this.details ??= new Details(vrm, this.joints)).draw(f, t - this.since, far); else if (this.details) this.details.clear();
    const c = this.cloth; if (c) { if (w) c.wind.set(2.2 * w * (1 + 0.6 * Math.sin(t * 2.3)), 0.4 * w, -0.8 * w * Math.sin(t * 1.7)); else { const g = 1 + 0.5 * Math.sin(t * 2.3) + 0.2 * Math.sin(t * 5.1); c.wind.set(ax * g * 2.4, ay * g * 2.4, az * g * 2.4); } c.step(dt); }
  }
}
