// Clothes with a life of their own. Every garment is a net of points that is carried by the body, but not glued to it:
// it lags, swings, falls when the body tilts and lies on the legs. It never goes further from its cut than there is
// cloth for, nor nearer to the skin than what is worn under it. What is sewn on (lapels, flaps, buttons) rides along.
// On the page only: a .vrm holds the cut of the clothes, not their movement.
import * as THREE from 'three';

const V = THREE.Vector3;
const PART = { leftUpperLeg: 1, leftLowerLeg: 2, rightUpperLeg: 3, rightLowerLeg: 4, leftUpperArm: 5, leftLowerArm: 6, rightUpperArm: 7, rightLowerArm: 8 };
const smooth = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };

export class Cloth {
  constructor(vrm, solid, rig) {
    this.vrm = vrm; this.solid = solid; this.rig = rig; this.on = true; this.nets = []; this.riders = []; this.wind = new V(); this.cost = 0; this.slow = 0; this.late = 0; this.steady = false; // steady: as good as it gets, however long it takes
    this.group = new THREE.Group(); this.group.matrixAutoUpdate = false; (vrm.scene.parent ?? vrm.scene).add(this.group);
    this.frame_ = 0; const parts = {}, name = (o) => [o.material].flat()[0].name.replace(/ \(Outline\)/, ''); vrm.scene.traverse((o) => { if (o.isSkinnedMesh) parts[name(o)] ??= o; });
    const R = rig.rest, k = (rig.leg[0] + rig.leg[1]) / 0.82, hip = R.hips.y, neck = R.neck.y, knee = R.leftLowerLeg.y, foot = R.leftFoot.y, sx = R.leftUpperArm.x, wx = R.leftHand.x; this.k = k;
    // How far each kind of garment may leave its cut, by the place at rest, in metres.
    const arm = (x) => smooth(sx + 0.02, sx + 0.14, Math.abs(x)), ROOM = {
      trousers: (p) => k * (0.010 * smooth(hip - 0.06, hip - 0.18, p.y) + 0.018 * smooth(hip - 0.16, knee + 0.06, p.y) + 0.022 * smooth(knee - 0.02, foot + 0.02, p.y) + 0.030 * Math.exp(-(((p.y - knee) / 0.075) ** 2))),
      skirt: (p) => k * 0.115 * smooth(hip + 0.04, hip - 0.24, p.y),
      top: (p) => k * (Math.abs(p.x) > sx + 0.015 ? 0.004 + 0.020 * arm(p.x) + 0.012 * smooth(wx - 0.12, wx, Math.abs(p.x)) : 0.004 + 0.012 * smooth(neck - 0.12, neck - 0.24, p.y) + 0.020 * smooth(hip + 0.24, hip + 0.10, p.y) + 0.062 * smooth(hip + 0.10, hip - 0.04, p.y)) * smooth(neck - 0.03, neck - 0.10, p.y),
      coat_skirt: (p) => k * 0.20 * smooth(hip + 0.06, hip - 0.30, p.y),
      tie: null, scarf: null, scarf_end: null, bow: null, belt_end: null,
    };
    this.vest = Boolean(parts.lapel); for (const [n, room] of Object.entries(ROOM)) if (parts[n]) this.net(n, parts[n], room, parts);
    for (const n of ['lapel', 'flaps', 'buttons']) { const top = this.nets.find((c) => c.name === 'top'); if (parts[n] && top) this.ride(n, parts[n], top); }
    // Two balls stand for the seat, as far back as the trousers reach there.
    const low = parts.trousers?.geometry.attributes.position; if (low) { const y = R.leftUpperLeg.y - 0.012 * k, q = 0.082 * k; let back = 9; for (let i = 0; i < low.count; i++) if (Math.abs(low.getY(i) - y) < 0.05 * k && low.getX(i) > 0.03 * k && low.getX(i) < 0.10 * k) back = Math.min(back, low.getZ(i)); if (back < 9) this.seat = [1, -1].map((s) => [s * 0.062 * k - R.hips.x, y - R.hips.y, back + q - R.hips.z, q]); }
    this.back = 0; this.below = []; this.tuck(this.nets.find((c) => c.name === 'trousers'), parts.top?.geometry.attributes.position);
    this.reset();
  }
  /** Seen from outside the garment on top wins where two lie close: trousers are drawn a little further back, but only as far down as it reaches, or stockings and legs would show through them. */
  tuck(legs, over) {
    if (!legs || !over) return; let hem = 9; for (let i = 0; i < over.count; i++) hem = Math.min(hem, over.getY(i)); hem -= 0.05 * this.k;
    const g = legs.mesh.geometry, I = g.index.array, y = legs.src.geometry.attributes.position, high = [], low = []; for (let t = 0; t < I.length; t += 3) { const q = [I[t], I[t + 1], I[t + 2]]; (q.some((i) => y.getY(i) > hem) ? high : low).push(...q); }
    const kinds = g.groups.map((q) => q.materialIndex); g.setIndex(new THREE.BufferAttribute(I.constructor.from([...high, ...low]), 1)); g.clearGroups(); for (const m of kinds) { g.addGroup(0, high.length, m); if (low.length) g.addGroup(high.length, low.length, m); }
    for (const m of [legs.mesh.material].flat()) { m.polygonOffset = true; m.polygonOffsetFactor = 0; m.polygonOffsetUnits = 0; this.below.push(m); }
    legs.mesh.onBeforeRender = (r, s, c, geo, m, group) => { m.polygonOffsetUnits = group?.start === 0 ? this.back : 0; };
  }
  /** How far away the figure is seen from. */
  seen(far) { this.back = 0.013 * 0.05 / (far * far) * 2 ** 24; }
  /** One garment: its points without the seams of its picture, the threads between them and how free each is. */
  net(name, src, room, parts) {
    const g = src.geometry, pos = g.attributes.position, idx = g.index.array, n = pos.count, first = new Map(), of = new Uint32Array(n), ids = [];
    // The hems of two legs may touch at rest: they stay two.
    const limb = src.skeleton.bones.map((b) => [1, -1].find((f) => ['UpperLeg', 'LowerLeg', 'Foot'].some((q) => this.vrm.humanoid.getRawBoneNode((f > 0 ? 'left' : 'right') + q) === b)) ?? 0), SI = g.attributes.skinIndex, SW = g.attributes.skinWeight, legOf = (i) => { let k = 0; for (let e = 0; e < 4; e++) k += SW.getComponent(i, e) * limb[SI.getComponent(i, e)]; return k > 0.6 ? 1 : k < -0.6 ? -1 : 0; };
    for (let i = 0; i < n; i++) { const q = `${name === 'trousers' ? legOf(i) : 0},${Math.round(pos.getX(i) * 2e4)},${Math.round(pos.getY(i) * 2e4)},${Math.round(pos.getZ(i) * 2e4)}`; let a = first.get(q); if (a === undefined) { a = ids.length; first.set(q, a); ids.push(i); } of[i] = a; }
    const m = ids.length, rest = new Float32Array(3 * m); ids.forEach((i, a) => { rest[3 * a] = pos.getX(i); rest[3 * a + 1] = pos.getY(i); rest[3 * a + 2] = pos.getZ(i); });
    const gr = g.groups[0], from = gr?.start ?? 0, to = gr ? from + gr.count : idx.length, tri = [], seen = new Map(), len = (a, b) => Math.hypot(rest[3 * a] - rest[3 * b], rest[3 * a + 1] - rest[3 * b + 1], rest[3 * a + 2] - rest[3 * b + 2]);
    for (let t = from; t < to; t += 3) { const [a, b, c] = [of[idx[t]], of[idx[t + 1]], of[idx[t + 2]]]; if (a === b || b === c || a === c) continue; tri.push(a, b, c); for (const [p, q, o] of [[a, b, c], [b, c, a], [c, a, b]]) { const key = p < q ? p * m + q : q * m + p, s = seen.get(key); if (s) s[2] = o; else seen.set(key, [p, q, -1, o]); } }
    // Threads along the edges, and softer ones across them against folding flat.
    let top = -9; for (let a = 0; a < m; a++) top = Math.max(top, rest[3 * a + 1]);
    const free = new Float32Array(m), v = new V(); for (let a = 0; a < m; a++) { v.fromArray(rest, 3 * a); free[a] = room ? room(v) : (name === 'tie' && parts.lapel ? 0.020 : 0.085) * this.k * smooth(0.035, 0.24, top - v.y); }
    const E = [], B = [], slack = (p, q) => free[p] >= 0.0035 || free[q] >= 0.0035; for (const [p, q, o, w] of seen.values()) { if (slack(p, q)) E.push([p, q, len(p, q)]); if (o >= 0 && o !== w && slack(o, w) && free[o] > 0.012) B.push([o, w, len(o, w)]); }
    // The hem as a line: each point of it with the two beside it.
    const hem = new Map(); for (const [p, q, o] of seen.values()) if (o < 0) for (const [i, j] of [[p, q], [q, p]]) (hem.get(i) ?? hem.set(i, []).get(i)).push(j); const rim = Uint32Array.from([...hem].filter(([i, l]) => l.length === 2 && (free[i] > 0.018 || rest[3 * i + 1] < this.rig.rest.leftUpperLeg.y + 0.10 * this.k) && [i, ...l].every((j) => hem.get(j)?.length === 2)).flatMap(([i, l]) => [i, ...l]));
    const bones = src.skeleton.bones, inv = src.skeleton.boneInverses, J = g.attributes.skinIndex, W = g.attributes.skinWeight, si = new Uint16Array(4 * m), sw = new Float32Array(4 * m); ids.forEach((i, a) => { for (let e = 0; e < 4; e++) { si[4 * a + e] = J.getComponent(i, e); sw[4 * a + e] = W.getComponent(i, e); } });
    const out = this.under(name, rest, m, parts), geo = new THREE.BufferGeometry(); for (const [k, at] of Object.entries(g.attributes)) if (!/^skin/.test(k)) geo.setAttribute(k, k === 'position' || k === 'normal' ? new THREE.BufferAttribute(new Float32Array(at.array), 3) : at); geo.setIndex(g.index); g.groups.forEach((q) => geo.addGroup(q.start, q.count, q.materialIndex));
    const mesh = new THREE.Mesh(geo, src.material); mesh.frustumCulled = false; mesh.renderOrder = src.renderOrder; mesh.castShadow = src.castShadow; mesh.receiveShadow = src.receiveShadow; this.group.add(mesh); src.visible = false; src.userData.moves = mesh;
    // The front of a jacket goes up with the thigh it hangs before, the back stays with the seat.
    if (name === 'top') { const R = this.rig.rest, k = this.k, leg = [1, -1].map((f) => bones.indexOf(this.vrm.humanoid.getRawBoneNode(f > 0 ? 'leftUpperLeg' : 'rightUpperLeg'))); for (let a = 0; a < m; a++) { const x = rest[3 * a], y = rest[3 * a + 1], w = 0.94 * smooth(R.leftUpperLeg.y + 0.085 * k, R.leftUpperLeg.y - 0.005 * k, y) * smooth(-0.035 * k, 0.125 * k, rest[3 * a + 2] - R.spine.z); if (w < 0.02 || Math.abs(x) > R.leftUpperArm.x + 0.03 * k) continue; const l = smooth(-0.025 * k, 0.025 * k, x), old = [0, 1, 2, 3].map((e) => [si[4 * a + e], sw[4 * a + e] * (1 - w)]).sort((p, q) => q[1] - p[1]).slice(0, 2), all = [...old, [leg[0], w * l], [leg[1], w * (1 - l)]], sum = all.reduce((t, e) => t + e[1], 0); all.forEach((e, q) => { si[4 * a + q] = e[0]; sw[4 * a + q] = e[1] / sum; }); } }
    const used = new Set(); for (let i = 0; i < 4 * m; i++) if (sw[i] > 0) used.add(si[i]);
    this.nets.push({ name, src, mesh, of, m, rim, tri: new Uint32Array(tri), rest, free, si, sw, bones, inv, used: [...used], bind: src.bindMatrix, out: out.dir, gap: out.gap, part: this.sorted(name, rest, m, si, sw, bones), lap: Uint8Array.from({ length: m }, (_, i) => name === 'top' && out.dir[3 * i + 2] > 0.15 && Math.abs(rest[3 * i]) < 0.15 * this.k ? 1 : 0),
      ea: Uint32Array.from(E.map((e) => e[0])), eb: Uint32Array.from(E.map((e) => e[1])), el: Float32Array.from(E.map((e) => e[2])), ba: Uint32Array.from(B.map((e) => e[0])), bb: Uint32Array.from(B.map((e) => e[1])), bl: Float32Array.from(B.map((e) => e[2])),
      x: new Float32Array(3 * m), p: new Float32Array(3 * m), s: new Float32Array(3 * m), o: new Float32Array(3 * m), nrm: new Float32Array(3 * m), up: new Float32Array(3 * m), mats: new Float32Array(16 * bones.length) });
  }
  /** Which limb a point of trousers or sleeves belongs to, 0 for the trunk and the joints themselves. */
  sorted(name, rest, m, si, sw, bones) {
    if (!/^(trousers|top)$/.test(name)) return null; const R = this.rig.rest, k = this.k, out = new Uint8Array(m), side = new Map(); for (const [b, f] of [['left', 1], ['right', -1]]) for (const q of name === 'top' ? ['UpperArm', 'LowerArm', 'Hand'] : ['UpperLeg', 'LowerLeg', 'Foot']) side.set(this.vrm.humanoid.getRawBoneNode(b + q), f); const sides = bones.map((b) => side.get(b) ?? 0);
    for (let i = 0; i < m; i++) { let own = 0; for (let e = 0; e < 4; e++) own += sw[4 * i + e] * sides[si[4 * i + e]]; const x = rest[3 * i], y = rest[3 * i + 1], l = name === 'trousers' ? own > 0 : x > 0; if (name === 'trousers') { const d = y - R.leftLowerLeg.y; if (Math.abs(own) > 0.6 && y < R.leftUpperLeg.y - 0.09 * k && Math.abs(d) > 0.012 * k) out[i] = d > 0 ? (l ? 1 : 3) : (l ? 2 : 4); } else { const d = Math.abs(x) - R.leftLowerArm.x; if (Math.abs(own) > 0.6 && Math.abs(x) > R.leftUpperArm.x + 0.05 * k && Math.abs(d) > 0.010 * k) out[i] = d < 0 ? (l ? 5 : 7) : (l ? 6 : 8); } } return out;
  }
  /** What lies under each point: which way it is off, and how much air is between. */
  under(name, rest, m, parts) {
    const C = 0.05, faces = [], tri = new THREE.Triangle(), at = new V(), hit = new V(), grid = new Map(), id = (x, y, z) => (Math.floor(x / C) + 512) * 1048576 + (Math.floor(y / C) + 512) * 1024 + Math.floor(z / C) + 512, mine = { top: ['body', 'shirt', 'trousers', 'skirt'], trousers: ['body', 'socks', 'shoes'], tie: ['shirt', 'top', 'body'] }[name] ?? ['body', 'top', 'shirt', 'trousers', 'undershorts'];
    for (const n of mine) { const g = parts[n]?.geometry; if (!g) continue; const p = g.attributes.position.array, I = g.index.array, end = g.groups[0]?.count ?? I.length; for (let t = 0; t < end; t += 3) { const a = I[t] * 3, b = I[t + 1] * 3, c = I[t + 2] * 3; for (const [x, y, z] of [[1, 0, 0], [0.5, 0.5, 0], [0, 0.5, 0.5], [0.5, 0, 0.5], [0.34, 0.33, 0.33]]) { const q = [0, 1, 2].map((i) => p[a + i] * x + p[b + i] * y + p[c + i] * z), k = id(...q); let l = grid.get(k); if (!l) grid.set(k, l = []); l.push(...q, faces.length / 9); } faces.push(p[a], p[a + 1], p[a + 2], p[b], p[b + 1], p[b + 2], p[c], p[c + 1], p[c + 2]); } }
    const dir = new Float32Array(3 * m), gap = new Float32Array(m), sx = this.rig.rest.leftUpperArm, wx = this.rig.rest.leftHand;
    for (let i = 0; i < m; i++) {
      const x = rest[3 * i], y = rest[3 * i + 1], z = rest[3 * i + 2]; let best = 0.05, b = null; const tries = []; for (let a = -1; a < 2; a++) for (let c = -1; c < 2; c++) for (let e = -1; e < 2; e++) { const l = grid.get(id(x + a * C, y + c * C, z + e * C)); if (l) for (let j = 0; j < l.length; j += 4) { const d = Math.hypot(l[j] - x, l[j + 1] - y, l[j + 2] - z); if (d < best) { best = d; b = l[j + 3]; } if (d < best + 0.02) tries.push(d, l[j + 3]); } }
      // How near the faces themselves come, not only the places tried on them.
      at.set(x, y, z); const had = best; for (let j = 0, seen = new Set(); j < tries.length; j += 2) { const f = tries[j + 1]; if (tries[j] > had + 0.02 || seen.has(f)) continue; seen.add(f); tri.a.fromArray(faces, 9 * f); tri.b.fromArray(faces, 9 * f + 3); tri.c.fromArray(faces, 9 * f + 6); tri.closestPointToPoint(at, hit); const d = hit.distanceTo(at); if (d <= best) { best = d; dir[3 * i] = x - hit.x; dir[3 * i + 1] = y - hit.y; dir[3 * i + 2] = z - hit.z; } }
      // Away from the line through trunk, leg or arm: steadier than the nearest place alone.
      const ax = Math.abs(x) > sx.x + 0.02 && y > this.rig.rest.leftUpperArm.y - 0.14 ? [0, y - sx.y - (wx.y - sx.y) * Math.min(1, (Math.abs(x) - sx.x) / (wx.x - sx.x)), z - sx.z] : y < this.rig.rest.leftUpperLeg.y - 0.05 && name === 'trousers' ? [x - Math.sign(x) * this.rig.rest.leftUpperLeg.x, 0, z - this.rig.rest.leftLowerLeg.z] : [x, 0, z - this.rig.rest.spine.z];
      const l = Math.hypot(...ax) || 1, d = Math.hypot(dir[3 * i], dir[3 * i + 1], dir[3 * i + 2]), near = b === null || d < 0.004 ? 0 : 0.35 / d; for (let e = 0; e < 3; e++) dir[3 * i + e] = ax[e] / l + dir[3 * i + e] * near; const q = Math.hypot(dir[3 * i], dir[3 * i + 1], dir[3 * i + 2]) || 1; for (let e = 0; e < 3; e++) dir[3 * i + e] /= q; gap[i] = name === 'tie' ? 0 : Math.max(0, (b === null ? 0.05 : best) - (name === 'trousers' ? 0.014 : 0.0055)); if (/skirt/.test(name)) gap[i] = Math.min(gap[i], 0.006); // it never falls in towards the legs
    }
    return { dir, gap };
  }
  /** Something sewn on: every point keeps its place over the nearest face of the garment. */
  ride(name, src, net) {
    const g = src.geometry, pos = g.attributes.position, n = pos.count, face = new Uint32Array(n), w = new Float32Array(3 * n), off = new Float32Array(n), R = net.rest, T = net.tri, a = new V(), b = new V(), c = new V(), p = new V(), q = new V(), t = new THREE.Triangle(), bar = new V(), nor = new V(), v = new V(), C = 0.04, grid = new Map(), id = (v) => `${Math.floor(v.x / C)},${Math.floor(v.y / C)},${Math.floor(v.z / C)}`;
    for (let i = 0; i < T.length; i += 3) { a.fromArray(R, 3 * T[i]); b.fromArray(R, 3 * T[i + 1]); c.fromArray(R, 3 * T[i + 2]); q.copy(a).add(b).add(c).divideScalar(3); const k = id(q); (grid.get(k) ?? grid.set(k, []).get(k)).push(i); }
    for (let i = 0; i < n; i++) { p.fromBufferAttribute(pos, i); let best = 9; for (let x = -1; x < 2; x++) for (let y = -1; y < 2; y++) for (let z = -1; z < 2; z++) for (const f of grid.get(id(q.set(p.x + x * C, p.y + y * C, p.z + z * C))) ?? []) { t.set(a.fromArray(R, 3 * T[f]), b.fromArray(R, 3 * T[f + 1]), c.fromArray(R, 3 * T[f + 2])); t.closestPointToPoint(p, q); t.getNormal(nor); const d = q.distanceTo(p) + (v.subVectors(p, q).dot(nor) < -0.0005 ? 0.006 : 0); if (d < best) { best = d; t.getBarycoord(q, bar); face[i] = f; w.set([bar.x, bar.y, bar.z], 3 * i); off[i] = q.sub(p).dot(nor) * -1; } } }
    const geo = new THREE.BufferGeometry(); for (const [k, at] of Object.entries(g.attributes)) if (!/^skin/.test(k)) geo.setAttribute(k, k === 'position' || k === 'normal' ? new THREE.BufferAttribute(new Float32Array(at.array), 3) : at); geo.setIndex(g.index); g.groups.forEach((q) => geo.addGroup(q.start, q.count, q.materialIndex));
    const mesh = new THREE.Mesh(geo, src.material); mesh.frustumCulled = false; mesh.renderOrder = src.renderOrder; mesh.castShadow = src.castShadow; mesh.receiveShadow = src.receiveShadow; this.group.add(mesh); src.visible = false; src.userData.moves = mesh; const r = { name, src, mesh, net, face, w, off, n }; if (name === 'buttons') this.stiff(r); this.riders.push(r);
  }
  /** Buttons keep their form: each one moves as a whole with the face under its middle. */
  stiff(r) {
    const pos = r.src.geometry.attributes.position, I = r.src.geometry.index.array, n = r.n, of = Array.from({ length: n }, (_, i) => i), root = (i) => { while (of[i] !== i) i = of[i] = of[of[i]]; return i; }; for (let t = 0; t < I.length; t += 3) { of[root(I[t + 1])] = root(I[t]); of[root(I[t + 2])] = root(I[t]); }
    // Points in one place belong together.
    const at = new Map(); for (let i = 0; i < n; i++) { const k = [0, 1, 2].map((e) => Math.round(pos.array[3 * i + e] * 2e4)).join(); if (at.has(k)) of[root(i)] = root(at.get(k)); else at.set(k, i); }
    const sets = new Map(); for (let i = 0; i < n; i++) { const k = root(i); (sets.get(k) ?? sets.set(k, []).get(k)).push(i); } const R = r.net.rest, T = r.net.tri, F = new THREE.Matrix4(), v = new V();
    r.whole = [...sets.values()].map((ids) => { const c = new V(); for (const i of ids) c.add(v.fromBufferAttribute(pos, i)); c.divideScalar(ids.length); let f = 0, best = 9; for (let t = 0; t < T.length; t += 3) { const d = Math.hypot(...[0, 1, 2].map((e) => (R[3 * T[t] + e] + R[3 * T[t + 1] + e] + R[3 * T[t + 2] + e]) / 3 - c.getComponent(e))); if (d < best) { best = d; f = t; } } this.frame(R, r.net.rest0 ??= this.normals(R, T, r.net.m), T, f, c, F).invert(); return { f, c: F.near, ids, own: ids.flatMap((i) => v.fromBufferAttribute(pos, i).applyMatrix4(F).toArray()) }; });
  }
  /** A place on face `f`, as near to `c` as it goes (or at the shares `c` holds), with the smooth way out of the cloth. */
  frame(x, nrm, T, f, c, out) {
    const at = (k, y) => new V().fromArray(y, 3 * T[f + k]), P = [0, 1, 2].map((k) => at(k, x)); if (!c.isVector4) { const t = new THREE.Triangle(...P), q = t.closestPointToPoint(c, new V()), b = t.getBarycoord(q, new V()); c = out.near = new THREE.Vector4(b.x, b.y, b.z, 0); }
    const w = [c.x, c.y, c.z], o = new V(), n = new V(); P.forEach((p, k) => { o.addScaledVector(p, w[k]); n.addScaledVector(at(k, nrm).normalize(), w[k]); }); n.normalize(); const up = new V(0, 1, 0).applyQuaternion(this.rig.turn('chest')), u = up.addScaledVector(n, -up.dot(n)).normalize(); return out.makeBasis(u, n.clone().cross(u), n).setPosition(o);
  }
  normals(x, tri, m) { const out = new Float32Array(3 * m), a = new V(), b = new V(), c = new V(); for (let t = 0; t < tri.length; t += 3) { a.fromArray(x, 3 * tri[t]); b.fromArray(x, 3 * tri[t + 1]).sub(a); c.fromArray(x, 3 * tri[t + 2]).sub(a); b.cross(c); for (let k = 0; k < 3; k++) { const i = 3 * tri[t + k]; out[i] += b.x; out[i + 1] += b.y; out[i + 2] += b.z; } } return out; }
  /** Where the body carries every point now, which way is off the body there, and which way was down at rest. */
  carry(c) {
    const M = new THREE.Matrix4(), e = c.mats; for (const b of c.used) { M.multiplyMatrices(c.bones[b].matrixWorld, c.inv[b]).multiply(c.bind); M.toArray(e, 16 * b); }
    const { rest, si, sw, s, o, up, out, m } = c; for (let i = 0; i < m; i++) { const x = rest[3 * i], y = rest[3 * i + 1], z = rest[3 * i + 2], dx = out[3 * i], dy = out[3 * i + 1], dz = out[3 * i + 2]; let X = 0, Y = 0, Z = 0, A = 0, B = 0, C = 0, D = 0, E = 0, F = 0; for (let j = 4 * i; j < 4 * i + 4; j++) { const w = sw[j]; if (!w) continue; const q = 16 * si[j]; X += w * (e[q] * x + e[q + 4] * y + e[q + 8] * z + e[q + 12]); Y += w * (e[q + 1] * x + e[q + 5] * y + e[q + 9] * z + e[q + 13]); Z += w * (e[q + 2] * x + e[q + 6] * y + e[q + 10] * z + e[q + 14]); A += w * (e[q] * dx + e[q + 4] * dy + e[q + 8] * dz); B += w * (e[q + 1] * dx + e[q + 5] * dy + e[q + 9] * dz); C += w * (e[q + 2] * dx + e[q + 6] * dy + e[q + 10] * dz); D += w * e[q + 4]; E += w * e[q + 5]; F += w * e[q + 6]; } s[3 * i] = X; s[3 * i + 1] = Y; s[3 * i + 2] = Z; const l = Math.hypot(A, B, C) || 1; o[3 * i] = A / l; o[3 * i + 1] = B / l; o[3 * i + 2] = C / l; up[3 * i] = D; up[3 * i + 1] = E; up[3 * i + 2] = F; }
  }
  /** The legs, as lines with a thickness, that tops and skirts lie on. */
  legs() { this.tight = this.raised = false; const g = this.rig, L = this.solid.limbs, out = []; for (const s of ['left', 'right']) for (const [b, to] of [['UpperLeg', 'LowerLeg'], ['LowerLeg', 'Foot']]) { const a = g.at(s + b), c = g.at(s + to), r = L[s + b].r, up = b === 'UpperLeg'; /* a raised thigh is broad where it leaves the hip */ const knee = smooth(0.75, -0.2, g.at(s + 'LowerLeg').sub(g.at(s + 'UpperLeg')).normalize().dot(g.at(s + 'Foot').sub(g.at(s + 'LowerLeg')).normalize())), bent = up ? smooth(0.80, 0.0, c.clone().sub(a).normalize().dot(new V(0, -1, 0).applyQuaternion(g.turn('spine')))) : 0; if (bent > 0.35) this.raised = true; if (up && c.clone().sub(a).normalize().dot(new V(0, 1, 0).applyQuaternion(g.turn('spine'))) > 9) this.tight = true; out.push([a.x, a.y, a.z, c.x - a.x, c.y - a.y, c.z - a.z, (c.x - a.x) ** 2 + (c.y - a.y) ** 2 + (c.z - a.z) ** 2, r[0] * (1 + 0.55 * bent), r[4] * (1 + 0.06 * bent), 0, knee]); } const m = g.n('hips').matrixWorld, v = new V(); for (const [x, y, z, q] of this.seat ?? []) { v.set(x, y, z).applyMatrix4(m); out.push([v.x, v.y, v.z, 0, 0, 0, 1, q, q, 1, 1]); } return out; }
  /** Hands and forearms, as [x, y, z, along x, y, z, its square, radius, radius, side], and a ball round each arm's end. */
  arms() {
    const g = this.rig, out = []; for (const [s, f] of [['left', 1], ['right', -1]]) {
      const a = g.at(s + 'LowerArm'), b = g.at(s + 'Hand'), r = this.solid.limbs[s + 'LowerArm'].r, line = (a, b, r, q) => out.push([a.x, a.y, a.z, b.x - a.x, b.y - a.y, b.z - a.z, Math.max(1e-9, a.distanceToSquared(b)), r, q, f]);
      line(a, b, r[1], r[4]); const k = this.solid.balls(s); for (let i = 0; i < 5; i++) line(k[i][0], k[i][0], k[i][1] + 0.002, k[i][1] + 0.002); for (let i = 5; i < k.length; i += 6) { line(k[i + 1][0], k[i + 2][0], k[i][1] + 0.001, k[i][1] + 0.001); line(k[i + 2][0], k[i + 4][0], k[i][1] + 0.001, k[i][1] + 0.001); }
    } return out;
  }
  /** Where two parts of one garment press on each other both are flattened: planes between thigh and calf, upper arm
   *  and forearm, and from leg to leg. Each is [parts on this side, parts on the other, a place, the way across, reach]. */
  planes() {
    const g = this.rig, out = [], L = this.solid.limbs, fold = (s, a, b, c, r) => { const k = g.at(s + b), u = g.at(s + a).sub(k).normalize(), v = g.at(s + c).sub(k).normalize(); if (u.dot(v) < 0.05) return; out.push([s + a, s + b, k, u.clone().sub(v).normalize(), r, u.add(v).normalize()]); };
    for (const s of ['left', 'right']) { fold(s, 'UpperLeg', 'LowerLeg', 'Foot', 9); fold(s, 'UpperArm', 'LowerArm', 'Hand', 9); }
    const p = new V(), q = new V(); for (const [a, a2] of [['UpperLeg', 'LowerLeg'], ['LowerLeg', 'Foot']]) for (const [b, b2] of [['UpperLeg', 'LowerLeg'], ['LowerLeg', 'Foot']]) {
      const A = g.at('left' + a), B = g.at('left' + a2), C = g.at('right' + b), D = g.at('right' + b2); let best = 9, at = null; for (let i = 2; i <= 10; i++) for (let j = 2; j <= 10; j++) { p.lerpVectors(A, B, i / 10); q.lerpVectors(C, D, j / 10); const l = p.distanceTo(q), ra = L['left' + a].r[Math.round(i / 2.5)], rb = L['right' + b].r[Math.round(j / 2.5)]; if (l - ra - rb < best) { best = l - ra - rb; at = [p.clone(), q.clone(), ra, rb]; } }
      if (best < 0.012) { const [u, v, ra, rb] = at, n = u.clone().sub(v).normalize(); out.push(['left' + a, 'right' + b, v.clone().lerp(u, rb / (ra + rb)), n, 0.24 * this.k, null]); }
    } return out;
  }
  /** The trunk as it was measured, dressed: where a sleeve lies in it, it is laid against it. */
  side(c, x) {
    const { part, m, rest } = c, R = this.rig.rest, sx = R.leftUpperArm.x, k = this.k, T = this.solid.trunk.map((t) => ({ t, M: this.rig.n(t.b).matrixWorld.elements, I: new THREE.Matrix4().copy(this.rig.n(t.b).matrixWorld).invert().elements }));
    for (let i = 0, e = 0; i < m; i++, e += 3) {
      if (part[i] < 5) continue; const own = smooth(sx + 0.05 * k, sx + 0.11 * k, Math.abs(rest[e])); if (!own) continue; let X = x[e], Y = x[e + 1], Z = x[e + 2], most = 0, bx = 0, by = 0, bz = 0;
      for (const { t, M, I } of T) { const qy = I[1] * X + I[5] * Y + I[9] * Z + I[13], h = (qy - t.lo) / t.step; if (h < -0.4 || h > 9.4) continue; const qx = I[0] * X + I[4] * Y + I[8] * Z + I[12], qz = I[2] * X + I[6] * Y + I[10] * Z + I[14], l = Math.hypot(qx, qz); if (l > 0.3 || l < 1e-4) continue; const N = t.map[0].length, a = (Math.atan2(qx, qz) / (2 * Math.PI) + 1) * N, a0 = Math.floor(a), f = a - a0, hh = Math.min(8.999, Math.max(0, h)), j = Math.floor(hh), w = hh - j, at = (j) => t.map[j][a0 % N] * (1 - f) + t.map[j][(a0 + 1) % N] * f, deep = at(j) * (1 - w) + at(j + 1) * w - 0.002 - l; if (deep > most) { most = deep; const g = deep / l; bx = (M[0] * qx + M[8] * qz) * g; by = (M[1] * qx + M[9] * qz) * g; bz = (M[2] * qx + M[10] * qz) * g; } }
      if (most) { x[e] += bx * own; x[e + 1] += by * own; x[e + 2] += bz * own; }
    }
  }
  press(c, x, kind = 0) {
    const { part, m } = c; if (!part) return; for (const [a, b, k, n, reach, into] of this.flat ?? []) { if (kind && (kind === 1) !== !into) continue; const A = PART[a], B = PART[b]; for (let i = 0, e = 0; i < m; i++, e += 3) { const w = part[i]; if (w !== A && w !== B) continue; const dx = x[e] - k.x, dy = x[e + 1] - k.y, dz = x[e + 2] - k.z; if (into && dx * into.x + dy * into.y + dz * into.z < 0.004) continue; const far = Math.sqrt(dx * dx + dy * dy + dz * dz); if (far > reach) continue; const d = (dx * n.x + dy * n.y + dz * n.z) * (w === A ? 1 : -1) - 0.0016; if (d >= 0) continue; const q = (into ? -d : Math.min(-d, 0.016)) * (w === A ? 1 : -1) * (reach > 5 ? 1 : 1 - smooth(0.7, 1, far / reach)); x[e] += n.x * q; x[e + 1] += n.y * q; x[e + 2] += n.z * q; } }
  }
  /** After vrm.update: everything goes on by `dt`. */
  step(dt) {
    this.frame_++; const t0 = performance.now(), n = dt > 0.021 && this.slow < 40 ? 2 : 1, h = Math.min(dt, 1 / 30) / n; 
    // Legs and arms are in their places now, not only once the picture is drawn.
    this.vrm.humanoid.getRawBoneNode('hips').updateWorldMatrix(true, true); if (this.on && dt > 0) this.rig.refresh(); const legs = this.limbs = this.on ? this.legs() : [], arms = this.on ? this.arms() : [], hands = this.on ? ['left', 'right'].map((s) => this.rig.at(s + 'LowerArm').lerp(this.rig.at(s + 'Hand'), 0.8)) : []; this.flat = this.on ? this.planes() : [];
    for (const c of this.nets) {
      this.carry(c); if (!this.on || dt <= 0) { c.x.set(c.s); c.p.set(c.s); this.show(c); continue; }
      const { x, p, s, o, up, free, gap, m } = c; c.lies = !/trousers|tie/.test(c.name); const from = c.was ?? (c.was = Float32Array.from(s)), own = c.name === 'trousers' ? 0.86 : 1, lies = c.name !== 'tie', lap = this.tight, calm = c.name === 'skirt', // a skirt swings, it does not fly up
        drag = Math.exp(-2.6 * h), G = 7.5 * h * h, wind = this.wind;
      for (let it = 1; it <= n; it++) {
        const u = it / n;
        for (let i = 0, a = 0; i < m; i++, a += 3) {
          const f = free[i], sx = from[a] + (s[a] - from[a]) * u, sy = from[a + 1] + (s[a + 1] - from[a + 1]) * u, sz = from[a + 2] + (s[a + 2] - from[a + 2]) * u;
          if (f < 0.0035) { x[a] = p[a] = sx; x[a + 1] = p[a + 1] = sy; x[a + 2] = p[a + 2] = sz; continue; }
          const vx = (x[a] - p[a]) * drag, vy = (x[a + 1] - p[a + 1]) * drag, vz = (x[a + 2] - p[a + 2]) * drag; p[a] = x[a]; p[a + 1] = x[a + 1]; p[a + 2] = x[a + 2];
          // Back to its cut: tight cloth at once, a hem slowly. Weight pulls where the body has tilted.
          const back = 1 - Math.exp(-h * (3.5 + 0.16 / f)), w = Math.min(1, f / 0.03) * h * h; x[a] += vx + (sx - x[a]) * back + G * up[a] + wind.x * w; x[a + 1] += vy + (sy - x[a + 1]) * back + G * (up[a + 1] - 1) + wind.y * w; x[a + 2] += vz + (sz - x[a + 2]) * back + G * up[a + 2] + wind.z * w;
        }
        for (let r = 0, R = this.slow > 40 ? 2 : 3; r < R; r++) {
          const last = r === R - 1;
          this.pull(x, free, c.ea, c.eb, c.el, 0.85); if (r === 0) this.pull(x, free, c.ba, c.bb, c.bl, 0.18);
          for (let i = 0, a = 0; i < m; i++, a += 3) {
            const f = free[i]; if (f < 0.0035) continue; let X = x[a], Y = x[a + 1], Z = x[a + 2];
            const sx = from[a] + (s[a] - from[a]) * u, sy = from[a + 1] + (s[a + 1] - from[a + 1]) * u, sz = from[a + 2] + (s[a + 2] - from[a + 2]) * u; let dx = X - sx, dy = Y - sy, dz = Z - sz;
            // Not through what is worn under it, and not further than there is cloth for.
            const inn = dx * o[a] + dy * o[a + 1] + dz * o[a + 2] + gap[i]; if (inn < 0) { dx -= inn * o[a]; dy -= inn * o[a + 1]; dz -= inn * o[a + 2]; } if (calm) dy = Math.min(dy, 0.025); const l = Math.hypot(dx, dy, dz); if (l > f) { const q = f / l; dx *= q; dy *= q; dz *= q; }
            X = sx + dx; Y = sy + dy; Z = sz + dz;
            // Legs and seat come first: the cloth goes round them, wherever that is.
            if (!last) { x[a] = X; x[a + 1] = Y; x[a + 2] = Z; continue; }
            if (lies && f > 0.018 && !(lap && c.lap[i])) for (const L of legs) { if (own < 1 && (L[9] || L[10] < 0.05)) continue; const dx = X - L[0], dy = Y - L[1], dz = Z - L[2], t = Math.min(1, Math.max(0, (dx * L[3] + dy * L[4] + dz * L[5]) / L[6])), R = (own < 1 ? own * L[10] : calm ? 1.09 : 1) * (L[7] + (L[8] - L[7]) * t), ex = dx - t * L[3], ey = dy - t * L[4], ez = dz - t * L[5], l = Math.hypot(ex, ey, ez); if (l < R && l > 1e-5) {
              const q = R / l - 1; X += ex * q; Y += ey * q; Z += ez * q; } }
            // A hand or an arm on the cloth presses it in, as far as there is air under it.
            for (let e = 0; e < 2; e++) { const H = hands[e], ux = X - H.x, uy = Y - H.y, uz = Z - H.z; if (ux * ux + uy * uy + uz * uz > 0.048) continue; const far = c.part?.[i] ?? 0; if (e ? far > 6 : far === 5 || far === 6) continue; for (const L of arms) { if (L[9] !== (e ? -1 : 1)) continue; const dx = X - L[0], dy = Y - L[1], dz = Z - L[2], t = Math.min(1, Math.max(0, (dx * L[3] + dy * L[4] + dz * L[5]) / L[6])), R = L[7] + (L[8] - L[7]) * t, ex = dx - t * L[3], ey = dy - t * L[4], ez = dz - t * L[5], l2 = ex * ex + ey * ey + ez * ez; if (l2 >= R * R) continue;
              const b = ex * o[a] + ey * o[a + 1] + ez * o[a + 2], q = b + Math.sqrt(Math.max(0, b * b - l2 + R * R)), room = (X - sx) * o[a] + (Y - sy) * o[a + 1] + (Z - sz) * o[a + 2] + gap[i], go = Math.max(0, Math.min(q, room)); X -= o[a] * go; Y -= o[a + 1] * go; Z -= o[a + 2] * go; } }
            x[a] = X; x[a + 1] = Y; x[a + 2] = Z;
          }
        }
      }
      if (c.name === 'tie' && this.vest) { for (let i = 0, a = 0; i < m; i++, a += 3) { const q = (x[a] - s[a]) * o[a] + (x[a + 1] - s[a + 1]) * o[a + 1] + (x[a + 2] - s[a + 2]) * o[a + 2] - 0.003; if (q > 0) { x[a] -= q * o[a]; x[a + 1] -= q * o[a + 1]; x[a + 2] -= q * o[a + 2]; } } }
      if (lies && own === 1) { const b = this.lower(c); if (b && this.slow < 40) this.over(c, b, c.x); }
      this.press(c, c.x); from.set(s); this.show(c);
    }
    for (const r of this.riders) this.sit(r); this.cost += (performance.now() - t0 - this.cost) * 0.05; if (!this.steady) { this.slow = this.cost > 9 ? Math.min(80, this.slow + 1) : Math.max(0, this.slow - 0.2); this.late = this.cost > 24 ? this.late + 1 : 0; if (this.late > 240) this.on = false; } // a very small machine: clothes go with the body
  }
  /** Evens out the line of a hem, so that it runs in one sweep from the seat over the thigh. */
  trim(c, x) { const { rim } = c, y = c.edge ??= new Float32Array(rim.length); for (let r = 0; r < 8; r++) { for (let e = 0; e < rim.length; e += 3) for (let k = 0; k < 3; k++) y[e + k] = 0.5 * x[3 * rim[e] + k] + 0.25 * (x[3 * rim[e + 1] + k] + x[3 * rim[e + 2] + k]); for (let e = 0; e < rim.length; e += 3) for (let k = 0; k < 3; k++) x[3 * rim[e] + k] = y[e + k]; } }
  /** A skirt as it is seen: how far each point has been moved is evened out over its neighbours, so that pleats stay
   *  and nothing crumples where the two legs push against each other; after that it is laid over the legs once more. */
  settle(c) {
    const { s, ea, eb, free, m } = c, x = c.seen_ ??= new Float32Array(3 * m), d = c.moved ??= new Float32Array(3 * m), sum = c.sums ??= new Float32Array(3 * m), n = c.ends ??= (() => { const n = new Float32Array(m); for (let e = 0; e < ea.length; e++) { n[ea[e]]++; n[eb[e]]++; } return n; })(); x.set(c.x);
    for (let r = 0; r < 3; r++) {
      for (let i = 0; i < d.length; i++) d[i] = x[i] - s[i];
      for (let q = 0; q < 4; q++) { sum.fill(0); for (let e = 0; e < ea.length; e++) { const a = 3 * ea[e], b = 3 * eb[e]; for (let k = 0; k < 3; k++) { sum[a + k] += d[b + k]; sum[b + k] += d[a + k]; } } for (let i = 0, a = 0; i < m; i++, a += 3) if (n[i] && free[i] >= 0.0035) for (let k = 0; k < 3; k++) d[a + k] = 0.4 * d[a + k] + 0.6 * sum[a + k] / n[i]; }
      for (let i = 0, a = 0; i < m; i++, a += 3) { let X = s[a] + d[a], Y = s[a + 1] + d[a + 1], Z = s[a + 2] + d[a + 2]; if (free[i] > 0.012) for (const L of this.limbs) { const dx = X - L[0], dy = Y - L[1], dz = Z - L[2], t = Math.min(1, Math.max(0, (dx * L[3] + dy * L[4] + dz * L[5]) / L[6])), R = 1.09 * (L[7] + (L[8] - L[7]) * t), ex = dx - t * L[3], ey = dy - t * L[4], ez = dz - t * L[5], l = Math.hypot(ex, ey, ez); if (l < R && l > 1e-5) { const q = R / l - 1; X += ex * q; Y += ey * q; Z += ez * q; } } x[a] = X; x[a + 1] = Y; x[a + 2] = Z; }
    } return x;
  }
  /** What a top hangs over. */
  lower(c) { return this.nets.find((b) => b.name === 'trousers' || (b.name === 'skirt' && c.name === 'top')); }
  /** One garment lies over another: no point of `c` is left under the faces of `b`. */
  over(c, b, x) {
    const C = 0.04, head = b.head ??= new Int32Array(4096), fresh = b.done !== this.frame_, T = b.tri, nt = T.length / 3, next = b.next ??= new Int32Array(nt), M = b.mid ??= new Float32Array(6 * nt), B = b.look, h = (x, y, z) => ((Math.imul(x, 73856093) ^ Math.imul(y, 19349663) ^ Math.imul(z, 83492791)) >>> 0) & 4095, { p, free, m } = c;
    if (fresh) { b.done = this.frame_; head.fill(-1); } for (let t = 0; fresh && t < nt; t++) {
      const i = 3 * T[3 * t], j = 3 * T[3 * t + 1], k = 3 * T[3 * t + 2], ux = B[j] - B[i], uy = B[j + 1] - B[i + 1], uz = B[j + 2] - B[i + 2], vx = B[k] - B[i], vy = B[k + 1] - B[i + 1], vz = B[k + 2] - B[i + 2], nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx, l = Math.sqrt(nx * nx + ny * ny + nz * nz) || 1, a = 6 * t;
      M[a] = (B[i] + B[j] + B[k]) / 3; M[a + 1] = (B[i + 1] + B[j + 1] + B[k + 1]) / 3; M[a + 2] = (B[i + 2] + B[j + 2] + B[k + 2]) / 3; M[a + 3] = nx / l; M[a + 4] = ny / l; M[a + 5] = nz / l; const q = h(Math.floor(M[a] / C), Math.floor(M[a + 1] / C), Math.floor(M[a + 2] / C)); next[t] = head[q]; head[q] = t;
    }
    const low = this.rig.rest.leftUpperLeg.y + 0.13 * this.k, lap = this.tight; // the front of a jacket stays between belly and thighs drawn up to it
    for (let i = 0, a = 0; i < m; i++, a += 3) {
      // Over a raised thigh even the part that fits close to the hip is lifted.
      if ((free[i] < 0.018 && !(this.raised && c.rest[a + 1] < low && c.part?.[i] === 0)) || (lap && c.lap[i])) continue; const X = x[a], Y = x[a + 1], Z = x[a + 2], ix = Math.floor(X / C), iy = Math.floor(Y / C), iz = Math.floor(Z / C); let W = 0, D = 0, A = 0, B = 0, E = 0, best = 9;
      // All faces near by have a say, the nearest the most: so an edge lies in one line.
      for (let u = -1; u < 2; u++) for (let v = -1; v < 2; v++) for (let w = -1; w < 2; w++) for (let j = head[h(ix + u, iy + v, iz + w)]; j >= 0; j = next[j]) { const e = 6 * j, dx = X - M[e], dy = Y - M[e + 1], dz = Z - M[e + 2], d = dx * dx + dy * dy + dz * dz; if (d > 0.0056) continue; const q = 1 / (d + 0.00002) ** 2; if (d < best) best = d; W += q; D += q * (dx * M[e + 3] + dy * M[e + 4] + dz * M[e + 5]); A += q * M[e + 3]; B += q * M[e + 4]; E += q * M[e + 5]; }
      if (!W) continue; const d = D / W; if (d > 0.006) continue; const l = Math.sqrt(A * A + B * B + E * E) || 1, s = 0.006 - d; A *= s / l; B *= s / l; E *= s / l; x[a] += A; x[a + 1] += B; x[a + 2] += E; if (x === c.x) { p[a] += A; p[a + 1] += B; p[a + 2] += E; }
    }
  }
  pull(x, free, ea, eb, el, k) { for (let e = 0; e < el.length; e++) { const i = ea[e], j = eb[e], a = 3 * i, b = 3 * j, wi = free[i] < 0.0035 ? 0 : 1, wj = free[j] < 0.0035 ? 0 : 1, w = wi + wj; if (!w) continue; const dx = x[b] - x[a], dy = x[b + 1] - x[a + 1], dz = x[b + 2] - x[a + 2], l = Math.sqrt(dx * dx + dy * dy + dz * dz) || 1e-9, q = k * (l - el[e]) / l / w; x[a] += dx * q * wi; x[a + 1] += dy * q * wi; x[a + 2] += dz * q * wi; x[b] -= dx * q * wj; x[b + 1] -= dy * q * wj; x[b + 2] -= dz * q * wj; } }
  /** What is seen: the net a little evened out where it is loose, so that folds are round. */
  show(c) {
    const { tri, nrm, of, mesh, ea, eb, free, m } = c, even = c.even ??= { sum: new Float32Array(3 * m), n: new Float32Array(m), y: new Float32Array(3 * m), off: new Float32Array(3 * m) }, { sum, n, y, off } = even, trunk = c.name === 'top', wide = this.rig.rest.leftUpperArm.x + 0.015 * this.k; let x = c.x;
    const pleats = /skirt/.test(c.name), round = () => { sum.fill(0); n.fill(0); for (let e = 0; e < ea.length; e++) { const a = 3 * ea[e], b = 3 * eb[e]; for (let i = 0; i < 3; i++) { sum[a + i] += x[b + i]; sum[b + i] += x[a + i]; } n[ea[e]]++; n[eb[e]]++; }
      // On the trunk it is evened out how far each point has gone, not where it is: rows of the net that lie close together, as along a stripe, would run into each other.
      if (trunk) { off.fill(0); for (let e = 0; e < ea.length; e++) { const a = 3 * ea[e], b = 3 * eb[e]; for (let i = 0; i < 3; i++) { off[a + i] += c.s[b + i]; off[b + i] += c.s[a + i]; } } }
      for (let i = 0, a = 0; i < m; i++, a += 3) { const k = n[i] ? 0.45 * Math.min(1, free[i] / 0.022) / n[i] : 0, l = 1 - k * n[i], own = trunk && Math.abs(c.rest[a]) < wide; for (let e = 0; e < 3; e++) y[a + e] = x[a + e] * l + sum[a + e] * k + (own ? k * (n[i] * c.s[a + e] - off[a + e]) : 0); } x = c.seen_ ??= new Float32Array(3 * m); x.set(y); };
    if (!pleats) { round(); round(); } else if (this.on && this.limbs?.length) x = this.settle(c);
    // Neither rounding it off nor the other leg may sink it into what it covers.
    if (this.on) this.press(c, x, 1);
    if (this.on && c.name !== 'tie') { const { s, o, gap } = c; for (let i = 0, a = 0; i < m; i++, a += 3) { if (free[i] < 0.0035) continue; const d = (x[a] - s[a]) * o[a] + (x[a + 1] - s[a + 1]) * o[a + 1] + (x[a + 2] - s[a + 2]) * o[a + 2] + gap[i]; if (d < 0) { x[a] -= d * o[a]; x[a + 1] -= d * o[a + 1]; x[a + 2] -= d * o[a + 2]; } } }
    c.look = x; if (this.on) { this.press(c, x, 2); if (c.name === 'top') this.side(c, x); }
    // Over raised thighs it is laid down twice, evened out in between.
    if (c.lies) { const b = this.lower(c); if (b?.look) { this.over(c, b, x); if (this.raised && !pleats && this.slow < 40) { for (let r = 0; r < (this.slow > 10 ? 1 : 2); r++) { round(); this.trim(c, x); c.look = x; this.over(c, b, x); } } } } this.draw(c, x);
  }
  draw(c, x) {
    const { tri, nrm, of, mesh } = c; nrm.fill(0); for (let t = 0; t < tri.length; t += 3) { const a = 3 * tri[t], b = 3 * tri[t + 1], d = 3 * tri[t + 2], ux = x[b] - x[a], uy = x[b + 1] - x[a + 1], uz = x[b + 2] - x[a + 2], vx = x[d] - x[a], vy = x[d + 1] - x[a + 1], vz = x[d + 2] - x[a + 2], nx = uy * vz - uz * vy, ny = uz * vx - ux * vz, nz = ux * vy - uy * vx; for (const i of [a, b, d]) { nrm[i] += nx; nrm[i + 1] += ny; nrm[i + 2] += nz; } }
    const P = mesh.geometry.attributes.position, N = mesh.geometry.attributes.normal, pa = P.array, na = N.array; for (let i = 0; i < of.length; i++) { const a = 3 * of[i], b = 3 * i, l = Math.sqrt(nrm[a] ** 2 + nrm[a + 1] ** 2 + nrm[a + 2] ** 2) || 1; pa[b] = x[a]; pa[b + 1] = x[a + 1]; pa[b + 2] = x[a + 2]; na[b] = nrm[a] / l; na[b + 1] = nrm[a + 1] / l; na[b + 2] = nrm[a + 2] / l; } P.needsUpdate = N.needsUpdate = true;
  }
  sit(r) {
    if (r.whole) { const F = new THREE.Matrix4(), v = new V(), P = r.mesh.geometry.attributes.position; for (const w of r.whole) { this.frame(r.net.look, r.net.nrm, r.net.tri, w.f, w.c, F); w.ids.forEach((i, k) => { v.fromArray(w.own, 3 * k).applyMatrix4(F); P.setXYZ(i, v.x, v.y, v.z); }); } P.needsUpdate = true; r.mesh.geometry.computeVertexNormals(); return; }
    const { net, face, w, off, n, mesh } = r, { tri, nrm } = net, x = net.look, P = mesh.geometry.attributes.position, pa = P.array; for (let i = 0; i < n; i++) { const f = face[i], a = 3 * tri[f], b = 3 * tri[f + 1], d = 3 * tri[f + 2], u = w[3 * i], v = w[3 * i + 1], t = w[3 * i + 2], la = Math.hypot(nrm[a], nrm[a + 1], nrm[a + 2]) || 1, lb = Math.hypot(nrm[b], nrm[b + 1], nrm[b + 2]) || 1, ld = Math.hypot(nrm[d], nrm[d + 1], nrm[d + 2]) || 1; let nx = 0, ny = 0, nz = 0; nx = nrm[a] / la * u + nrm[b] / lb * v + nrm[d] / ld * t; ny = nrm[a + 1] / la * u + nrm[b + 1] / lb * v + nrm[d + 1] / ld * t; nz = nrm[a + 2] / la * u + nrm[b + 2] / lb * v + nrm[d + 2] / ld * t; const q = off[i] / (Math.hypot(nx, ny, nz) || 1); pa[3 * i] = x[a] * u + x[b] * v + x[d] * t + nx * q; pa[3 * i + 1] = x[a + 1] * u + x[b + 1] * v + x[d + 1] * t + ny * q; pa[3 * i + 2] = x[a + 2] * u + x[b + 2] * v + x[d + 2] * t + nz * q; }
    P.needsUpdate = true; r.mesh.geometry.computeVertexNormals();
  }
  /** Lies as it is cut, at rest. */
  reset() { this.vrm.scene.updateMatrixWorld(true); for (const c of this.nets) { this.carry(c); c.x.set(c.s); c.p.set(c.s); c.was = Float32Array.from(c.s); this.show(c); } for (const r of this.riders) this.sit(r); }
  /** The garments as part of the figure again. */
  drop() {
    // Trousers stand where they are again: they were only pushed back under the top.
    for (const m of this.below) { m.polygonOffset = false; m.polygonOffsetUnits = 0; } this.below = [];
    this.group.removeFromParent(); for (const c of [...this.nets, ...this.riders]) { c.src.visible = true; delete c.src.userData.moves; c.mesh.geometry.dispose(); } }
}
