// A body that nothing goes through: hands, fingers, arms and legs are kept outside trunk, head, limbs and each other.
// The forms are measured on the figure itself as it is dressed, at rest, so they fit every build and every garment.
import * as THREE from 'three';

const V = THREE.Vector3, Q = THREE.Quaternion, SIDES = [['left', 1], ['right', -1]];
/** The most an arm turns about its own length for the sake of its elbow. */
const WRING = 30 * Math.PI / 180;
export const FINGERS = ['Index', 'Middle', 'Ring', 'Little'];
/** The bones of a figure, named, with their places and turns in the world. */
export class Rig {
  constructor(vrm) {
    this.vrm = vrm; this.n = (b) => vrm.humanoid.getNormalizedBoneNode(b); this.root = vrm.humanoid.normalizedHumanBonesRoot;
    vrm.humanoid.resetNormalizedPose(); vrm.scene.updateMatrixWorld(true); this.rest = {}; const inv = vrm.scene.matrixWorld.clone().invert();
    for (const b of Object.keys(vrm.humanoid.normalizedHumanBones)) if (this.n(b)) this.rest[b] = this.n(b).getWorldPosition(new V()).applyMatrix4(inv);
    const l = (a, b) => this.rest[a].distanceTo(this.rest[b]); this.arm = [l('leftUpperArm', 'leftLowerArm'), l('leftLowerArm', 'leftHand')]; this.leg = [l('leftUpperLeg', 'leftLowerLeg'), l('leftLowerLeg', 'leftFoot')];
  }
  refresh() { this.root.updateWorldMatrix(true, true); }
  at(b, x = 0, y = 0, z = 0) { return new V(x, y, z).applyMatrix4(this.n(b).matrixWorld); }
  turn(b) { return this.n(b).getWorldQuaternion(new Q()); }
  /** Gives a bone a turn in the world. */
  set(b, q) { const n = this.n(b); n.quaternion.copy(n.parent.getWorldQuaternion(new Q()).invert().multiply(q)); n.updateWorldMatrix(false, true); }
  /** Two bones and a hinge reach for `goal`; the joint between them goes towards `pole`. */
  reach(up, low, end, goal, pole, bend, len, give = 0) {
    const a = this.at(up), d = goal.clone().sub(a), all = len[0] + len[1], soft = give * all + 1e-5, near = 0.9985 * all - soft, far = Math.max(d.length(), Math.abs(len[0] - len[1]) + 0.01), L = far > near ? near + soft * (1 - Math.exp((near - far) / soft)) : far; d.normalize(); // a limb never snaps straight
    const p = pole.clone().sub(a); p.addScaledVector(d, -p.dot(d)); if (p.lengthSq() < 1e-8) p.set(0, 0, 1).addScaledVector(d, -d.z); p.normalize();
    const c = Math.min(1, Math.max(-1, (len[0] ** 2 + L * L - len[1] ** 2) / (2 * len[0] * L))), k = a.clone().addScaledVector(d, len[0] * c).addScaledVector(p, len[0] * Math.sqrt(1 - c * c)), e = a.clone().addScaledVector(d, L);
    const u = k.clone().sub(a).normalize(), v = e.sub(k).normalize(), h = u.clone().cross(v); if (h.lengthSq() < 1e-6) h.copy(p).cross(d).negate(); h.normalize();
    // Every bone from the way it runs at rest.
    const q = (w, from, to) => { const ax = this.rest[to].clone().sub(this.rest[from]).normalize(), b = bend.clone().addScaledVector(ax, -bend.dot(ax)).normalize(), k = h.clone().addScaledVector(w, -h.dot(w)).normalize(); return new Q().setFromRotationMatrix(new THREE.Matrix4().makeBasis(w, k, w.clone().cross(k)).multiply(new THREE.Matrix4().makeBasis(ax, b, ax.clone().cross(b)).transpose())); };
    if (!/Arm$/.test(up)) { this.set(up, q(u, up, low)); this.set(low, q(v, low, end)); return; }
    // An arm goes the shortest way from where it is at rest, and turns about itself only a little towards what its elbow
    // asks for: wrung skin tears at the shoulder. The engine does the same when a hand is dragged (reach.rs).
    const run = (from, to, turn) => this.rest[to].clone().sub(this.rest[from]).normalize().applyQuaternion(turn), P = this.n(up).parent.getWorldQuaternion(new Q()), straight = new Q().setFromUnitVectors(run(up, low, P), u).multiply(P), asked = q(u, up, low).multiply(straight.clone().invert()), wrung = 2 * Math.atan2(asked.x * u.x + asked.y * u.y + asked.z * u.z, asked.w), x = Math.min(1, Math.max(0, (u.angleTo(v) - 0.21) / 0.84));
    const first = new Q().setFromAxisAngle(u, WRING * Math.sin(wrung) * x * x * (3 - 2 * x)).multiply(straight); this.set(up, first); this.set(low, new Q().setFromUnitVectors(run(low, end, first), v).multiply(first));
  }
  hand(side, goal, pole, turn, give = 0) {
    const f = side === 'left' ? 1 : -1; this.reach(`${side}UpperArm`, `${side}LowerArm`, `${side}Hand`, goal, pole, new V(0, -f, 0), this.arm, give);
    if (!turn) return;
    // The forearm takes half of the twist of the hand along.
    const low = this.turn(`${side}LowerArm`), r = low.clone().invert().multiply(turn); if (r.w < 0) r.set(-r.x, -r.y, -r.z, -r.w); const tw = 2 * Math.atan2(r.x, r.w);
    this.set(`${side}LowerArm`, low.multiply(new Q().setFromAxisAngle(new V(1, 0, 0), tw * 0.5))); this.set(`${side}Hand`, turn);
  }
  foot(side, goal, pole, turn) { this.reach(`${side}UpperLeg`, `${side}LowerLeg`, `${side}Foot`, goal, pole, new V(1, 0, 0), this.leg, 0.012); if (turn) this.set(`${side}Foot`, turn); }
}

const TRUNK = ['hips', 'spine', 'chest', 'upperChest'], ROUND = 40, UP = 9;
export class Solid {
  constructor(vrm, rig = new Rig(vrm)) { this.rig = rig; this.vrm = vrm; this.held = {}; this.on = true; this.measure(); rig.refresh(); this.legs(1 / 60); this.combed(); }
  /** The outline of trunk and head as distances from inside, and the thickness of the limbs. */
  measure() {
    const { vrm, rig } = this, inv = vrm.scene.matrixWorld.clone().invert(), raw = new Map(); vrm.update(0); vrm.scene.updateMatrixWorld(true);
    for (const b of Object.keys(vrm.humanoid.humanBones)) raw.set(vrm.humanoid.getRawBoneNode(b), b);
    const own = (o) => { while (o && !raw.has(o)) o = o.parent; return raw.get(o); }, pts = {}, v = new V();
    vrm.scene.traverse((o) => {
      if (!o.isSkinnedMesh || /hair|eye|iris|lash|brow|lid|mouth|glasses/.test([o.material].flat()[0].name)) return; /* What hangs before a leg does not make it thicker. */ const loose = /^(skirt|coat|apron|cape|flounce|fringe|ribbon|cords|ruffles|sash|belt|towel|bag|jacket|top)/.test([o.material].flat()[0].name), g = o.geometry, J = g.attributes.skinIndex, W = g.attributes.skinWeight, seen = new Set(g.index.array), names = o.skeleton.bones.map(own);
      for (const i of seen) { let k = 0; for (let e = 1; e < 4; e++) if (W.getComponent(i, e) > W.getComponent(i, k)) k = e; const b = names[J.getComponent(i, k)]; if (!b || (loose && /Leg$/.test(b))) continue; o.getVertexPosition(i, v); v.applyMatrix4(o.matrixWorld).applyMatrix4(inv); (pts[b] ??= []).push(v.clone()); }
    });
    // The trunk, by the height over each of its bones and the way round.
    const R = rig.rest, trunk = [...TRUNK, 'leftShoulder', 'rightShoulder', 'neck', 'leftUpperLeg', 'rightUpperLeg'].flatMap((b) => pts[b] ?? []); this.trunk = TRUNK.map((b, i) => {
      const o = R[b], lo = i ? 0 : -0.11, hi = i < 3 ? R[TRUNK[i + 1]].y - o.y : R.neck.y - o.y - 0.045, map = Array.from({ length: UP + 1 }, () => new Float32Array(ROUND)), step = (hi - lo) / UP;
      for (const p of trunk) { const y = (p.y - o.y - lo) / step; if (y < -0.7 || y > UP + 0.7) continue; const x = p.x - o.x, z = p.z - o.z, r = Math.hypot(x, z); if (Math.abs(p.x) > R.leftUpperArm.x + 0.035) continue; const a = Math.round((Math.atan2(x, z) / (2 * Math.PI) + 1) * ROUND) % ROUND; for (const j of [Math.floor(y), Math.ceil(y)]) if (j >= 0 && j <= UP) map[j][a] = Math.max(map[j][a], r); }
      for (const m of map) for (let k = 0; k < 3; k++) for (let a = 0; a < ROUND; a++) if (!m[a]) { const l = m[(a + ROUND - 1) % ROUND], r = m[(a + 1) % ROUND]; m[a] = l && r ? (l + r) / 2 : l || r; }
      return { b, lo, hi, step, map };
    });
    const face = pts.head ?? [], c = new V(0, 0, 0); { const lo = new V(9, 9, 9), hi = new V(-9, -9, -9); for (const p of face) { lo.min(p); hi.max(p); } c.addVectors(lo, hi).multiplyScalar(0.5); }
    const HU = 14, HR = 28, hm = Array.from({ length: HU + 1 }, () => new Float32Array(HR)); for (const p of face) { const d = p.clone().sub(c), r = d.length(), u = Math.round(Math.acos(d.y / r) / Math.PI * HU), a = Math.round((Math.atan2(d.x, d.z) / (2 * Math.PI) + 1) * HR) % HR; hm[u][a] = Math.max(hm[u][a], r); }
    for (let k = 0; k < 6; k++) for (let u = 0; u <= HU; u++) for (let a = 0; a < HR; a++) if (!hm[u][a]) { const near = [hm[u][(a + 1) % HR], hm[u][(a + HR - 1) % HR], hm[Math.max(0, u - 1)][a], hm[Math.min(HU, u + 1)][a]].filter(Boolean); if (near.length) hm[u][a] = near.reduce((x, y) => x + y) / near.length; }
    // Over the brow lies a fringe: hands stay before it, as far as it is one lock thick.
    const hair = hm.map((r) => r.slice()); vrm.scene.traverse((o) => { if (!o.isSkinnedMesh || [o.material].flat()[0].name !== 'hair') return; const g = o.geometry.attributes.position; for (let i = 0; i < g.count; i++) { v.fromBufferAttribute(g, i).sub(c); if (v.z < 0.03 || v.y < -0.04) continue; const r = v.length(), u = Math.round(Math.acos(v.y / r) / Math.PI * HU), a = Math.round((Math.atan2(v.x, v.z) / (2 * Math.PI) + 1) * HR) % HR; hair[u][a] = Math.max(hair[u][a], Math.min(r, hm[u][a] + 0.024)); } });
    this.head = { c: c.sub(R.head), map: hm, hair, HU, HR };
    { const u = R.head.clone().sub(R.neck), L = u.length(); u.divideScalar(L); const l = (pts.neck ?? []).map((p) => { v.copy(p).sub(R.neck); const t = v.dot(u); return t < 0.35 * L || t > 0.9 * L ? 0 : v.addScaledVector(u, -t).length(); }).filter(Boolean).sort((a, b) => a - b); this.neck = l[Math.floor(l.length * 0.6)] ?? 0.045; }
    // Limbs: thickness at five places from joint to joint.
    const limb = (b, to) => { const a = R[b], d = R[to].clone().sub(a), L = d.length(); d.divideScalar(L); const bins = [[], [], [], [], []]; for (const p of pts[b] ?? []) { const q = p.clone().sub(a), t = q.dot(d); if (t < -0.02 || t > L + 0.02) continue; bins[Math.min(4, Math.max(0, Math.round(t / L * 4)))].push(q.addScaledVector(d, -t).length()); } const r = bins.map((x) => x.length ? x.sort((m, n) => m - n)[Math.floor(x.length * 0.8)] : 0), any = Math.max(...r, 0.02);
      // Towards the other leg a calf is far thinner than it is deep.
      const f = /^left/.test(b) ? -1 : 1, near = [[], [], [], [], []]; if (/Leg$/.test(b)) for (const p of pts[b] ?? []) { const q = p.clone().sub(a), t = q.dot(d); if (t < -0.02 || t > L + 0.02) continue; q.addScaledVector(d, -t); if (f * q.x > 0) near[Math.min(4, Math.max(0, Math.round(t / L * 4)))].push(f * q.x); }
      return { b, to, r: r.map((x) => x || any), side: near.map((x, i) => x.length ? x.sort((m, n) => m - n)[Math.floor(x.length * 0.92)] : r[i] || any) }; };
    this.limbs = {}; for (const [s] of SIDES) for (const [b, to] of [['UpperArm', 'LowerArm'], ['LowerArm', 'Hand'], ['UpperLeg', 'LowerLeg'], ['LowerLeg', 'Foot']]) this.limbs[s + b] = limb(s + b, s + to);
    this.size = R.leftHand.distanceTo(R.leftMiddleProximal) / 0.0865;
  }
  /** How far a ball of radius `r` at `p` must move, and which way, to leave the trunk. */
  fromTrunk(p, r, out) {
    let most = 0; for (const t of this.trunk) {
      const n = this.rig.n(t.b), q = p.clone().applyMatrix4(n.matrixWorld.clone().invert()), y = (q.y - t.lo) / t.step; if (y < -0.4 || y > UP + 0.4) continue;
      const a = (Math.atan2(q.x, q.z) / (2 * Math.PI) + 1) * ROUND, a0 = Math.floor(a), k = a - a0, yy = Math.min(UP - 1e-6, Math.max(0, y)), j = Math.floor(yy), w = yy - j, m = (j) => t.map[j][a0 % ROUND] * (1 - k) + t.map[j][(a0 + 1) % ROUND] * k, far = m(j) * (1 - w) + m(j + 1) * w, l = Math.hypot(q.x, q.z), deep = far + r - l;
      if (deep > most) { most = deep; out.set(q.x, 0, q.z); if (l < 0.02) out.set(0, 0, 1); out.normalize().transformDirection(n.matrixWorld).multiplyScalar(deep); }
    } return most;
  }
  fromHead(p, r, out, map = this.head.map) {
    const { c, HU, HR } = this.head, n = this.rig.n('head'), q = p.clone().applyMatrix4(n.matrixWorld.clone().invert()).sub(c), l = q.length(); if (l > 0.3) return 0;
    const u = Math.acos(q.y / Math.max(l, 1e-6)) / Math.PI * HU, a = (Math.atan2(q.x, q.z) / (2 * Math.PI) + 1) * HR, u0 = Math.min(HU - 1, Math.floor(u)), a0 = Math.floor(a), k = a - a0, w = u - u0, m = (u) => map[u][a0 % HR] * (1 - k) + map[u][(a0 + 1) % HR] * k, deep = m(u0) * (1 - w) + m(u0 + 1) * w + r - l;
    if (deep > 0) out.copy(q).normalize().transformDirection(n.matrixWorld).multiplyScalar(deep); return Math.max(0, deep);
  }
  fromLimb(p, r, name, out) {
    const m = this.limbs[name], a = this.rig.at(m.b), b = this.rig.at(m.to), d = b.sub(a), L = d.length(); d.divideScalar(L); const q = p.clone().sub(a), t = Math.min(L, Math.max(0, q.dot(d))), x = t / L * 4, i = Math.min(3, Math.floor(x)), R = m.r[i] + (m.r[i + 1] - m.r[i]) * (x - i); q.addScaledVector(d, -t); const l = q.length(), deep = R + r - l;
    if (deep > 0) { if (l < 1e-4) q.set(0, 0, 1); out.copy(q).normalize().multiplyScalar(deep); } return Math.max(0, deep);
  }
  /** The largest push out of everything that `skip` does not name. */
  push(p, r, skip = '') {
    const best = new V(), o = new V(); let most = 0; const take = (d) => { if (d > most) { most = d; best.copy(o); } };
    take(this.fromTrunk(p, r, o)); if (!/head/.test(skip)) take(this.fromHead(p, r, o, this.head.hair)); for (const n of Object.keys(this.limbs)) if (!skip.includes(n)) take(this.fromLimb(p, r, n, o)); return [most, best];
  }
  /** Hair keeps off face, neck and trunk as they were measured, dressed: no joint of a lock comes nearer than it
   *  lies at rest. The round pieces a VRM carries are only near the true form, and other viewers go by those. */
  combed() {
    const { vrm, rig } = this, man = vrm.springBoneManager; if (!man || man.joints.size === 0) return; const head = vrm.humanoid.getRawBoneNode('head'), inside = (o) => { for (; o; o = o.parent) if (o === head) return true; return false; }, tail = new V(), o = new V();
    // Each part by the bone it goes with, seen from the place it has at rest.
    const part = (b, far) => { const raw = vrm.humanoid.getRawBoneNode(b), n = rig.n(b); raw.updateWorldMatrix(true, false); n.updateWorldMatrix(true, false); return { raw, near: raw.matrixWorld.clone().invert().multiply(n.matrixWorld).invert(), far }; };
    const { c, map, HU, HR } = this.head, skull = part('head', (q, out) => { out.copy(q).sub(c); const l = out.length(); if (l > 0.3 || l < 1e-5) return 9; const u = Math.acos(out.y / l) / Math.PI * HU, a = (Math.atan2(out.x, out.z) / (2 * Math.PI) + 1) * HR, u0 = Math.min(HU - 1, Math.floor(u)), a0 = Math.floor(a), k = a - a0, w = u - u0, m = (u) => map[u][a0 % HR] * (1 - k) + map[u][(a0 + 1) % HR] * k; out.divideScalar(l); return l - m(u0) * (1 - w) - m(u0 + 1) * w; });
    const up = rig.rest.head.clone().sub(rig.rest.neck), L = up.length(); up.divideScalar(L); const throat = part('neck', (q, out) => { const t = q.dot(up); if (t < -0.02 || t > L + 0.03) return 9; out.copy(q).addScaledVector(up, -t); const l = out.length(); if (l < 1e-5) return 9; out.divideScalar(l); return l - this.neck; });
    const trunk = this.trunk.filter((t) => /hest/.test(t.b)).map((t) => part(t.b, (q, out) => { const y = (q.y - t.lo) / t.step; if (y < -0.3 || y > UP + 0.3) return 9; const l = Math.hypot(q.x, q.z); if (l < 1e-4 || l > 0.35) return 9; const a = (Math.atan2(q.x, q.z) / (2 * Math.PI) + 1) * ROUND, a0 = Math.floor(a), k = a - a0, yy = Math.min(UP - 1e-6, Math.max(0, y)), j = Math.floor(yy), w = yy - j, m = (j) => t.map[j][a0 % ROUND] * (1 - k) + t.map[j][(a0 + 1) % ROUND] * k; out.set(q.x / l, 0, q.z / l); return l - m(j) * (1 - w) - m(j + 1) * w; }));
    const off = (p, at, out) => p.far(out.copy(at).applyMatrix4(p.inv), out), parts = [...trunk, throat, skull]; for (const p of parts) p.inv = p.near.clone().multiply(p.raw.matrixWorld.clone().invert());
    for (const j of man.joints) {
      if (!j.child || !inside(j.bone)) continue; j.child.updateWorldMatrix(true, false); tail.setFromMatrixPosition(j.child.matrixWorld); const colliders = [];
      for (const p of parts) {
        const rest = off(p, tail, o), room = Math.min(rest - 0.0015, 0.014); if (rest < -0.020) continue; const me = new THREE.Object3D(), inv = new THREE.Matrix4(); me.colliderMatrix = new THREE.Matrix4();
        me.shape = { type: 'measured', calculateCollision: (_, at, r, out) => { inv.copy(p.raw.matrixWorld).invert().premultiply(p.near); const d = p.far(out.copy(at).applyMatrix4(inv), out) - room; if (d < 0) out.transformDirection(inv.invert()); return d; } }; p.raw.add(me); colliders.push(me);
      }
      if (colliders.length) j.colliderGroups = [...j.colliderGroups, { name: 'measured', colliders }];
    }
  }
  /** Balls along the palm and the fingers of a hand: [place, radius, finger or -1]. */
  balls(side) {
    const f = side === 'left' ? 1 : -1, s = this.size, g = this.rig, out = [[0.030, 0.010], [0.034, -0.014], [0.066, 0.018], [0.068, -0.004], [0.064, -0.026]].map(([x, z]) => [g.at(`${side}Hand`, f * x * s, -0.002 * s, z * s), 0.0125 * s, -1]);
    [...FINGERS, 'Thumb'].forEach((n, i) => { const J = i < 4 ? ['Proximal', 'Intermediate', 'Distal'] : ['Metacarpal', 'Proximal', 'Distal'], k = J.map((j) => g.at(`${side}${n}${j}`)), tip = k[2].clone().addScaledVector(k[2].clone().sub(k[1]).normalize(), 0.020 * s), r = (i === 3 ? 0.0062 : 0.0072) * s; k.push(tip); for (let j = 1; j < 4; j++) { out.push([k[j], r, i]); out.push([k[j - 1].clone().lerp(k[j], 0.5), r, i]); } }); return out;
  }
  /** Moves what lies inside something else; call it when the pose of a moment is set, before vrm.update. */
  solve(dt = 1 / 60) {
    if (!this.on) return; const g = this.rig; g.refresh(); this.legs(dt); this.lean(dt); const o = new V();
    // The hand that lies on top gives way to the other.
    const order = g.rests ? [...SIDES].reverse() : SIDES;
    for (const [side, f] of order) {
      const other = side === 'left' ? 'right' : 'left', key = side + 'Arm', turn = g.turn(`${side}Hand`), own = `${side}UpperArm ${side}LowerArm${g.rests ? ' head' : ''}`, want = new V(), from = g.at(`${side}Hand`), elbow = g.at(`${side}LowerArm`), bent = new V(), arm = [`${side}UpperArm`, `${side}LowerArm`, `${side}Hand`].map((b) => g.n(b)), asked = arm.map((b) => b.quaternion.clone()), rel = g.n('hips').worldToLocal(from.clone()), was = this.held[key + 'P'] ?? rel, fast = Math.min(0.12, rel.distanceTo(was)); this.held[key + 'P'] = rel;
      // What is asked for before the body stays before it: nothing is pushed out through the back.
      const chest = g.turn('upperChest'), ahead = new V(0, 0, 1).applyQuaternion(chest), before = from.clone().sub(g.at('upperChest')).dot(ahead) > 0.06, keep = (v) => { if (!before) return v; const l = v.length(), z = v.dot(ahead); if (z < 0) { v.addScaledVector(ahead, -z + 0.35 * l); if (v.lengthSq() > 1e-10) v.setLength(l); } return v; };
      // From where it was held a moment ago, a little closer to what is asked for: so it stays on one side of things.
      const h = this.held[key] ??= new V(), e = this.held[key + 'E'] ??= new V(), back = 0.94 ** (dt * 60); want.copy(h).multiplyScalar(back); bent.copy(e).multiplyScalar(back); if (want.lengthSq() + bent.lengthSq() > 1e-7) g.hand(side, from.clone().add(want), this.elbow(side, elbow).clone().add(bent), turn);
      for (let k = 0; k < 12; k++) {
        const sum = new V(), up = new V(); let most = 0, high = 0; const shift = (d, v) => { if (d > most) { most = d; sum.copy(v); } }, lift = (d, v) => { if (d > high) { high = d; up.copy(v); } };
        for (const [p, r, n] of this.balls(side)) if (n < 0 || n === 1 || n === 4) shift(...this.push(p, r, own));
        const lo = g.at(`${side}LowerArm`), hi = g.at(`${side}Hand`); for (const t of [0.12, 0.3, 0.45, 0.6]) lift(...this.push(lo.clone().lerp(hi, t), this.limbs[`${side}LowerArm`].r[Math.round(t * 4)] * 0.92, own)); for (const t of [0.6, 0.78, 0.97]) shift(...this.push(lo.clone().lerp(hi, t), this.limbs[`${side}LowerArm`].r[Math.round(t * 4)] * 0.92, own));
        // An arm somebody poses lies on the ribs and presses into them, but its middle does not go through the chest to
        // reach the other side. The movements know their way.
        const root = g.at(`${side}UpperArm`), wide = this.limbs[`${side}UpperArm`].r; if (this.posed) for (const t of [0.5, 0.68, 0.86]) { const [d, v] = this.push(root.clone().lerp(lo, t), wide[Math.round(t * 4)] * 0.35, own); if (d > 0.008) lift(d, v); }
        if (side === order[1][0]) { const theirs = this.balls(other); for (const [p, r, n] of this.balls(side)) for (const [q, s, m] of theirs) if (n < 0 || m < 0) { o.subVectors(p, q); const d = (r + s) * 0.92 - o.length(); if (d > most) { most = d; sum.copy(o.normalize().multiplyScalar(d)); } } }
        if (Math.max(most, high) < 0.0008) break; keep(sum); keep(up); want.addScaledVector(sum, 1.02); if (high > most * 0.5) { bent.addScaledVector(up, 1.8); want.addScaledVector(up, 0.35); } g.hand(side, from.clone().add(want), this.elbow(side, elbow).clone().add(bent), turn);
      }
      // Corrections follow on a spring, the stiffer the faster the hand has been moving.
      bent.clampLength(0, 0.16); want.clampLength(0, 0.14); const haste = this.held[key + 'F'] = (this.held[key + 'F'] ?? 0) + (fast / (dt * 60) - (this.held[key + 'F'] ?? 0)) * (1 - 0.8 ** (dt * 60)), w = Math.min(0.9 / dt, 24 + 420 * haste), ease = (v, to, n) => { const u = this.held[key + n] ??= new V(); u.addScaledVector(to.clone().sub(v).multiplyScalar(w * w).addScaledVector(u, -2 * w), dt / (1 + w * dt)); v.addScaledVector(u, dt); }; ease(e, bent, 'V'); ease(h, want, 'W'); arm.forEach((b, i) => b.quaternion.copy(asked[i])); arm[0].updateWorldMatrix(false, true); const much = Math.min(1, (h.length() + e.length()) / 0.015);
      if (much > 0.01) { g.hand(side, from.clone().add(h), this.elbow(side, elbow).clone().add(e), turn); if (much < 1) { const k = much * much * (3 - 2 * much); arm.forEach((b, i) => b.quaternion.slerpQuaternions(asked[i], b.quaternion.clone(), k)); arm[0].updateWorldMatrix(false, true); } }
      // What is still deep inside comes out at once, however fast the hand is.
      for (let k = 0; k < 6; k++) { const out = new V(); let most = 0; for (const [p, r, n] of this.balls(side)) if (n < 0 || n === 1) { const [d, v] = this.push(p, r, own); if (d > most) { most = d; out.copy(v); } } const lo = g.at(`${side}LowerArm`), hi = g.at(`${side}Hand`); for (const t of [0.7, 0.95]) { const [d, v] = this.push(lo.clone().lerp(hi, t), this.limbs[`${side}LowerArm`].r[Math.round(t * 4)] * 0.92, own); if (d > most) { most = d; out.copy(v); } } if (most < 0.010) break; keep(out); h.addScaledVector(out, 1 - 0.006 / most).clampLength(0, 0.24); g.hand(side, from.clone().add(h), this.elbow(side, elbow).clone().add(e), turn); }
      this.fingers(side, f, own);
    }
    this.bow(dt);
  }
  /** An elbow inside the trunk goes round outside. */
  elbow(side, at) { const o = new V(), d = this.fromTrunk(at, this.limbs[`${side}UpperArm`].r[3] * 0.9, o); return d > 0 ? at.clone().add(o.multiplyScalar(1.6)) : at; }
  /** Fingers that touch something open or close until they lie on it. */
  fingers(side, f, own) {
    const g = this.rig, theirs = this.balls(side === 'left' ? 'right' : 'left'), deep = (i) => { let m = 0; for (const [p, r, n] of this.balls(side)) if (n === i) { m = Math.max(m, this.push(p, r * 0.9, own)[0]); for (const [q, s] of theirs) m = Math.max(m, (r + s) * 0.92 - p.distanceTo(q)); } return m; };
    [...FINGERS, 'Thumb'].forEach((n, i) => {
      let d = deep(i), key = side + n, back = this.held[key] ?? 0; if (d < 0.001 && !back) return; const J = i < 4 ? ['Proximal', 'Intermediate'] : ['Metacarpal', 'Proximal'], bones = J.map((j) => g.n(`${side}${n}${j}`)), base = bones.map((b) => b.quaternion.clone()), axis = new V(0, 0, 1);
      const put = (a) => { bones.forEach((b, j) => b.quaternion.copy(base[j]).multiply(new Q().setFromAxisAngle(axis, f * a * (j ? 0.7 : 1)))); bones[0].updateWorldMatrix(false, true); };
      let best = 0, low = d; if (d >= 0.001) for (const a of [0.12, 0.24, 0.38, 0.55, 0.75, -0.12, -0.25, -0.4]) { put(a); const x = deep(i) + Math.abs(a) * 0.0006; if (x < low - 0.0003) { low = x; best = a; } if (x < 0.001) break; }
      back += (best - back) * (Math.abs(best) > Math.abs(back) ? 0.5 : 0.15); if (Math.abs(back) < 0.004) back = 0; this.held[key] = back; put(back);
    });
  }
  /** How deep belly and chest lie in the thighs: [depth, height over the hips]. */
  belly() {
    let most = 0, high = 0.2; const o = new V(), hip = this.rig.at('hips'), up = new V(0, 1, 0).applyQuaternion(this.rig.turn('spine'));
    for (const t of this.trunk.slice(1)) { const m = this.rig.n(t.b).matrixWorld; for (let j = 0; j <= UP; j += 3) for (let a = 0; a < ROUND; a += 2) { const w = a / ROUND * 2 * Math.PI, p = new V(Math.sin(w) * t.map[j][a], t.lo + j * t.step, Math.cos(w) * t.map[j][a]).applyMatrix4(m); for (const s of ['leftUpperLeg', 'rightUpperLeg']) { const l = this.rig.at(s), d = this.rig.at(s.replace('Upper', 'Lower')).sub(l), k = p.clone().sub(l).dot(d) / d.lengthSq(); if (k < 0.5) continue; /* the fold of the hip is flesh on flesh */ const x = this.fromLimb(p, 0, s, o); if (x > most) { most = x; high = Math.max(0.12, p.clone().sub(hip).dot(up)); } } } } return [most, high];
  }
  /** A trunk bent into the thighs straightens up until it only rests on them. */
  lean(dt) {
    const g = this.rig, n = g.n('spine'), had = this.held.lean ?? 0, q = n.quaternion.clone(), put = (a) => { n.quaternion.copy(q).multiply(new Q().setFromAxisAngle(new V(1, 0, 0), -a)); n.updateWorldMatrix(false, true); };
    let a = had * 0.96 ** (dt * 60); for (let i = 0; i < 4; i++) { put(a); const [d, h] = this.belly(); if (d < 0.020) break; a = Math.min(0.45, a + (d - 0.018) / h * 0.8); }
    const step = (a - had) * (1 - 0.8 ** (dt * 60)), v = this.held.leanV ?? 0; this.held.leanV = v + Math.max(-0.0022, Math.min(0.0022, step - v)) * dt * 60; this.held.lean = Math.max(0, had + this.held.leanV); put(this.held.lean);
  }
  /** A head bowed onto folded arms (`rig.rests`) lies on them: it comes up until it does not go into them or the knees. */
  bow(dt) {
    const g = this.rig, had = this.held.bow ?? 0; if (!g.rests && had < 0.002) { this.held.bow = 0; return; }
    const n = g.n('neck'), q = n.quaternion.clone(), o = new V(), put = (a) => { n.quaternion.copy(q).multiply(new Q().setFromAxisAngle(new V(1, 0, 0), -a)); n.updateWorldMatrix(false, true); }, on = [];
    if (g.rests) for (const [s] of SIDES) { const m = this.limbs[`${s}LowerArm`], a = g.at(`${s}LowerArm`), b = g.at(`${s}Hand`), l = this.limbs[`${s}UpperLeg`]; for (let i = 0; i <= 8; i++) on.push([a.clone().lerp(b, i / 8), m.r[Math.round(i / 2)] * 0.85]); for (const [p, r] of this.balls(s)) on.push([p, r * 0.8]); on.push([g.at(`${s}LowerLeg`), l.r[4]]); }
    const deep = () => { let m = 0; for (const [p, r] of on) m = Math.max(m, this.fromHead(p, r, o)); return m; };
    let a = had * 0.93 ** (dt * 60); for (let i = 0; i < 6; i++) { put(a); const d = deep(); if (d < 0.004) break; a = Math.min(1.0, a + d / 0.16); }
    this.held.bow = had + (a - had) * (1 - 0.6 ** (dt * 60)); put(this.held.bow);
  }
  /** Shins and ankles that cross go past each other. */
  legs(dt) {
    const g = this.rig, P = {}; for (const [s] of SIDES) P[s] = ['UpperLeg', 'LowerLeg', 'Foot'].map((b) => g.at(s + b)); let most = 0; const way = new V(), p = new V(), q = new V();
    // From the middle of the thigh down; high up the thighs always touch.
    const spot = (s, i, out) => { const k = i < 5 ? 0 : 1, t = k ? (i - 5) / 6 : 0.45 + i * 0.11; out.lerpVectors(P[s][k], P[s][k + 1], t); const m = this.limbs[s + (k ? 'LowerLeg' : 'UpperLeg')], x = t * 4, j = Math.min(3, Math.floor(x)), at = (r) => r[j] + (r[j + 1] - r[j]) * (x - j); return [at(m.side), at(m.r) * (k ? 0.96 : 0.90)]; }, d = new V();
    // By the way they stand to each other: side by side they are thin, one before the other deep.
    for (let i = 0; i <= 11; i++) for (let j = 0; j <= 11; j++) { const a = spot('left', i, p), b = spot('right', j, q), l = d.subVectors(p, q).length(), x = Math.abs(d.x) / Math.max(l, 1e-6), z = Math.sqrt(1 - x * x), over = Math.hypot(a[0] * x, a[1] * z) + Math.hypot(b[0] * x, b[1] * z) - l; if (over > most) { most = over; way.copy(d); if (way.lengthSq() < 1e-6) way.set(1, 0, 0); } }
    // What touches at rest may touch.
    this.touch ??= most; most = Math.max(0, most - this.touch);
    const h = this.held.legs ??= new V(); way.y = 0; if (most) { if (way.dot(h) < 0) way.negate(); way.normalize().multiplyScalar(Math.min(0.070, most * 0.56)); } h.lerp(way, 1 - 0.84 ** (dt * 60)); if (h.lengthSq() < 1e-7) return;
    for (const [s, f] of SIDES) { const at = g.at(`${s}Foot`).addScaledVector(h, f), knee = g.at(`${s}LowerLeg`).addScaledVector(h, f * 1.3), t = g.turn(`${s}Foot`); g.foot(s, at, knee, t); }
  }
  reset() { this.held = {}; }
}

/** Skin that clothes cover is not drawn while a figure moves: deep folds of a trouser leg or a sleeve would let it through.
 *  Skin near an edge of the clothes stays. `on` false brings all of it back. */
export function covered(vrm, on = true) {
  let body; const worn = []; vrm.scene.traverse((o) => { if (!o.isSkinnedMesh) return; const n = [o.material].flat()[0].name; if (/^body/.test(n)) (body ??= []).push(o); else if (/^(top|trousers|socks|shoes|shoe_tops|undershorts|coat)(?!_skirt)/.test(n) && !/Outline/.test(o.name)) worn.push(o); });
  if (!body) return; const g = body[0].geometry, u = g.userData;
  if (on && !u.under) {
    // At rest, from the points as they were made.
    const C = 0.07, grid = new Map(), id = (x, y, z) => `${Math.floor(x / C)},${Math.floor(y / C)},${Math.floor(z / C)}`, put = (x, y, z) => { const k = id(x, y, z); let c = grid.get(k); if (!c) grid.set(k, c = []); c.push(x, y, z); };
    for (const o of new Set(worn.map((w) => w.geometry))) { const p = o.attributes.position.array, I = o.index.array; for (let t = 0; t < I.length; t += 3) { const [a, b, c] = [I[t] * 3, I[t + 1] * 3, I[t + 2] * 3]; for (const [x, y, z] of [[1, 0, 0], [0.5, 0.5, 0], [0, 0.5, 0.5], [0.5, 0, 0.5], [0.34, 0.33, 0.33]]) put(...[0, 1, 2].map((i) => p[a + i] * x + p[b + i] * y + p[c + i] * z)); } }
    const P = g.attributes.position.array, N = g.attributes.normal.array, n = P.length / 3, hid = new Uint8Array(n);
    for (let i = 0; i < n; i++) { const [x, y, z] = [P[i * 3], P[i * 3 + 1], P[i * 3 + 2]]; look: for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) for (let c = -1; c < 2; c++) { const q = grid.get(id(x + a * C, y + b * C, z + c * C)); if (q) for (let j = 0; j < q.length; j += 3) { const d = [q[j] - x, q[j + 1] - y, q[j + 2] - z], l = Math.hypot(...d), out = d[0] * N[i * 3] + d[1] * N[i * 3 + 1] + d[2] * N[i * 3 + 2]; if (out > -0.002 && (l < 0.042 ? out > l * 0.45 - 0.003 : l < 0.075 && out > l * 0.75)) { hid[i] = 1; break look; } } } }
    // Points in one place count as one; two rounds of neighbours of what shows stay, five on the arms, or one could look into an empty sleeve.
    const I = g.index.array, same = new Map(), of = new Int32Array(n); for (let i = 0; i < n; i++) { const k = `${Math.round(P[i * 3] * 2e4)},${Math.round(P[i * 3 + 1] * 2e4)},${Math.round(P[i * 3 + 2] * 2e4)}`; if (!same.has(k)) same.set(k, i); of[i] = same.get(k); } let h = new Uint8Array(n).fill(1); for (let i = 0; i < n; i++) if (!hid[i]) h[of[i]] = 0;
    for (let r = 0; r < 5; r++) { const w = h.slice(); for (let t = 0; t < I.length; t += 3) { const q = [of[I[t]], of[I[t + 1]], of[I[t + 2]]]; if (q.some((i) => !h[i])) for (const i of q) if (r < 2 || Math.abs(P[i * 3]) > 0.3) w[i] = 0; } h = w; }
    // Under trousers everything from ankle to waist is hidden, however deep the folds of a bent hip are.
    const legs = worn.find((w) => /^trousers/.test([w.material].flat()[0].name)); if (legs) { const p = legs.geometry.attributes.position; let lo = 9, hi = -9; for (let i = 0; i < p.count; i++) { lo = Math.min(lo, p.getY(i)); hi = Math.max(hi, p.getY(i)); } for (let i = 0; i < n; i++) { const y = P[i * 3 + 1]; if (y > lo + 0.05 && y < hi - 0.015) h[of[i]] = 1; } }
    u.all = g.index; const dead = (t) => h[of[I[t]]] && h[of[I[t + 1]]] && h[of[I[t + 2]]], next = I.slice(); for (let t = 0; t < I.length; t += 3) if (dead(t)) next[t + 1] = next[t + 2] = next[t]; u.under = new THREE.BufferAttribute(next, 1);
  }
  // Socks end just inside the hem: nobody sees the rest, and a leg that folds would let it through.
  const cut = worn.find((w) => /^trousers/.test([w.material].flat()[0].name)); if (cut) for (const w of worn) {
    if (!/^socks/.test([w.material].flat()[0].name)) continue; const q = w.geometry, d = q.userData; if (on && !d.under) { const p = cut.geometry.attributes.position; let lo = 9; for (let i = 0; i < p.count; i++) lo = Math.min(lo, p.getY(i)); const I = q.index.array, y = q.attributes.position, next = I.slice(); for (let t = 0; t < I.length; t += 3) if (Math.min(y.getY(I[t]), y.getY(I[t + 1]), y.getY(I[t + 2])) > lo + 0.045) next[t + 1] = next[t + 2] = next[t]; d.all = q.index; d.under = new THREE.BufferAttribute(next, 1); }
    if (d.under) q.setIndex(on ? d.under : d.all);
  }
  if (u.under) for (const b of body) b.geometry.setIndex(on ? u.under : u.all);
}
