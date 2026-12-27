// Hair by hand: locks drawn over the head, changed by their points or as a whole, and groups that grow from measures.
import * as THREE from 'three';
import { TransformControls } from 'three/examples/jsm/controls/TransformControls.js';
import { COMB, COMBS, FORM, SWING, ZONES } from './catalog.js';
import { Stream, floats, whole } from './engine.js';
import { act, choose, colour, el, flag, hint, link, measure, mini, more, part, pick, picks, row, slider, tool } from './ui.js';
import { fine } from './fine.js';
import { calls, copy, values } from './recipe.js';

const TOOLS = [['pick', 'select', 'Elegir mechones (V)', 'v'], ['draw', 'brush', 'Dibujar un mechón (B)', 'b'], ['retouch', 'retouch', 'Retocar: dibuja encima de un mechón (F)', 'f'], ['points', 'points', 'Mover sus puntos (C)', 'c'], ['move', 'move', 'Mover (W)', 'w'], ['turn', 'turn', 'Girar (E)', 'e'], ['size', 'size', 'Cambiar de tamaño (R)', 'r']];
const BLUE = 0x2a5fd4, START = { width: 0.05, thick: 0.34, section: 'leaf', twist: 0, root: 0.45, taper: 0.45, end: 0, wave: 0, curls: 0, fine: 1, layer: 2 };
const own = (f) => Object.fromEntries(Object.entries(f).filter(([k, v]) => v !== undefined && v !== null && v !== '' && START[k] !== v));

export class HairDesk {
  constructor(app) {
    Object.assign(this, { app, kind: 'draw', chosen: new Set(), group: 0, form: { ...START }, lift: 0.03, soft: 0.35, guide: true, lines: [], ghosts: new Map(), lifted: new Set(), strands: null, handles: [], held: -1 });
    const over = this.over = new THREE.Group(); app.stage.over.add(over);
    this.mark = new THREE.LineSegments(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({ color: BLUE, depthTest: false, transparent: true })); this.mark.renderOrder = 960; this.mark.frustumCulled = false;
    this.dots = new THREE.InstancedMesh(new THREE.SphereGeometry(1, 14, 10), new THREE.MeshBasicMaterial({ depthTest: false, transparent: true }), 40); this.dots.renderOrder = 970; this.dots.frustumCulled = false; this.dots.count = 0;
    this.net = new THREE.LineSegments(new THREE.BufferGeometry(), new THREE.LineBasicMaterial({ color: 0x7f9bd0, transparent: true, opacity: 0.35, depthWrite: false })); this.net.frustumCulled = false; this.net.visible = false; over.add(this.mark, this.dots, this.net); over.visible = false;
    this.proxy = new THREE.Object3D(); over.add(this.proxy); const g = this.gizmo = new TransformControls(app.stage.cam, app.stage.canvas), { orbit } = app.stage; g.setSize(0.7); g.getHelper().visible = false; app.stage.over.add(g.getHelper()); g.enabled = false;
    g.addEventListener('dragging-changed', (e) => { orbit.enabled = !e.value; if (e.value) this.grab(); else this.letGo(); }); g.addEventListener('objectChange', () => this.shift());
    this.stream = new Stream(app.engine, (a, b) => ({ ...b, start: a.start || b.start, rays: a.do === b.do && a.rays && b.rays ? [...a.rays, ...b.rays] : b.rays }), (r, q) => this.drawn(r, q));
  }
  get all() { return this.app.state.locks?.strands ?? []; }
  get groups() { return this.app.state.locks?.groups ?? []; }
  locks(s) { return (s.locks ??= {}); }
  /** Numbers of the locks that the engine has, in its order. */
  get there() { return this.all.map((t, i) => (t.off || this.lifted.has(i) ? -1 : i)).filter((i) => i >= 0); }
  part(t) { const { off, name, ...k } = t; return ['strand', 'free', k]; }

  adopt() { this.chosen.clear(); this.held = -1; this.clear(); }
  enter() { this.over.visible = true; this.app.soon(0); this.netted(); this.pose(); }
  leave() { this.cancel(); this.over.visible = false; this.hook(false); }
  /** The figure has come back from the engine. */
  async fresh() {
    if (!this.lifted.size) this.clear(); if (this.app.mode !== 'hair') return;
    try { const r = await this.app.engine.ask({ do: 'strands' }); const map = this.there; this.lines = r.said.strands.map((l) => ({ ...l, at: l.group ? l.number : map[l.number] ?? -1, line: floats(r.data, l.line).slice() })); } catch { this.lines = []; }
    this.pose(); if (this.guide) this.netted();
  }
  bar() {
    const g = this, set = (k) => () => { g.kind = k; g.app.foot(); g.pose(); g.app.draw(); };
    return [el('div', { className: 'set' }, TOOLS.map(([k, i, t]) => tool(i, t, set(k), { on: g.kind === k }))), el('div', { className: 'set' }, tool('mirror', 'Dibujar también del otro lado (X)', () => { g.form.mirror = !g.form.mirror; g.app.foot(); g.app.draw(); }, { on: g.form.mirror }), tool('guide', 'Ver la guía sobre la que se dibuja', () => { g.guide = !g.guide; g.netted(); g.app.foot(); }, { on: g.guide }))];
  }
  key(k, e) {
    const t = TOOLS.find((t) => t[3] === k); if ((e.ctrlKey || e.metaKey) && k === 'a') { this.all.forEach((_, i) => this.chosen.add(i)); this.pose(); this.app.draw(); return true; } if ((e.ctrlKey || e.metaKey) && k === 'd') { this.twin(false); return true; } if (e.ctrlKey || e.metaKey) return false;
    if (t) { this.kind = t[0]; this.app.foot(); this.pose(); this.app.draw(); return true; } if (k === 'delete' || k === 'backspace') { this.remove(); return true; } if (k === 'escape') { this.cancel(); this.chosen.clear(); this.pose(); this.app.draw(); return true; } if (k === 'x') { this.form.mirror = !this.form.mirror; this.app.foot(); return true; }
    if (k === '[' || k === ']') { this.change('width', +Math.min(0.2, Math.max(0.003, (this.now('width') ?? 0.05) * (k === ']' ? 1.12 : 0.89))).toFixed(4), true); this.app.draw(); return true; } return false;
  }

  // On the stage.
  near(e) { const s = this.app.stage, { top, chin } = s.size, h = top - chin, p = s.onPage(new THREE.Vector3(0, chin + 0.55 * h, 0)), q = s.grain(new THREE.Vector3(0, chin, 0)), x = Math.abs(e.clientX - p[0]) * q / h, y = (p[1] - e.clientY) * q / h; return x < 0.95 && y < 0.95 && y > -3.4 && (y > -0.9 || x < 0.75); }
  down(e) {
    const { app } = this; if (this.kind === 'draw') { if (!this.near(e)) return false; this.busy = 'draw'; this.last = null; this.stream.push({ do: 'draw', start: true, rays: [app.stage.ray(e.clientX, e.clientY)], lift: this.lift, part: ['strand', 'free', this.args()] }); return true; }
    if (this.kind === 'retouch') { if (!this.near(e)) return false; this.busy = 'retouch'; this.way = [app.stage.ray(e.clientX, e.clientY)]; this.aim(); return true; }
    if (this.kind === 'points') { const i = this.handle(e); if (i < 0) return false; this.held = i; this.busy = 'points'; this.from = copy(this.all[this.one]); this.lift_([this.one]); this.pose(); return true; }
    return false;
  }
  move(list) {
    const s = this.app.stage, rays = list.map((e) => s.ray(e.clientX, e.clientY)); if (this.busy === 'draw') this.stream.push({ do: 'draw', rays, lift: this.lift, part: ['strand', 'free', this.args()] });
    if (this.busy === 'retouch') { this.way.push(...rays); if (this.way.length > 90) this.way = this.way.filter((_, i, a) => i % 2 === 0 || i === a.length - 1); if (this.from) this.stream.push({ do: 'lock', part: this.part(this.from), change: { retouch: this.way } }); }
    if (this.busy === 'points') this.stream.push({ do: 'lock', part: this.part(this.from), change: { handle: this.held, ray: rays.at(-1), soft: this.soft } });
  }
  async up() {
    const was = this.busy; this.busy = ''; if (!was) return; await this.stream.idle; const r = this.last; this.last = null;
    if (was === 'draw') { if (!r?.said.points) { this.clear(); return; } this.app.edit((s) => { ((this.locks(s).strands) ??= []).push({ ...this.args(), points: r.said.points }); }, { done: true }); this.chosen = new Set([this.all.length - 1]); this.app.draw(); return; }
    if (r?.said.points && this.from) { const i = this.at; this.app.edit(() => { this.all[i].points = r.said.points; }); this.lifted.clear(); this.app.commit(); } else { this.lifted.clear(); this.app.soon(0); } this.from = null; this.app.draw();
  }
  cancel() { this.busy = ''; this.last = null; this.from = null; if (this.lifted.size) { this.lifted.clear(); this.app.soon(0); } this.clear(); }
  async tap(e) {
    if (this.kind === 'draw' || this.kind === 'retouch') return; const r = await this.app.engine.ask({ do: 'strand', ray: this.app.stage.ray(e.clientX, e.clientY), slack: 4 * this.app.stage.grain(this.app.stage.orbit.target) }), s = r.said;
    if (s.group) { this.group = s.number; this.app.visit(this.app.area, 'grupos'); return; } const i = s.number === undefined ? -1 : this.there[s.number], many = e.shiftKey || e.ctrlKey || e.metaKey || this.many;
    if (i < 0) { if (!many) this.chosen.clear(); } else if (many) { if (!this.chosen.delete(i)) this.chosen.add(i); } else this.chosen = new Set([i]); this.held = -1; this.pose(); this.app.draw(); document.querySelector('.item.on')?.scrollIntoView({ block: 'nearest' });
  }
  get one() { return this.chosen.size === 1 ? [...this.chosen][0] : -1; }
  /** The lock a stroke is meant for: the chosen one, or the one it starts on. */
  async aim() { this.from = null; let i = this.one; if (i < 0) { const r = await this.app.engine.ask({ do: 'strand', ray: this.way[0], slack: 0.02 }); i = r.said.group === false ? this.there[r.said.number] : -1; } if (i < 0 || this.busy !== 'retouch') return; this.at = i; this.chosen = new Set([i]); this.from = copy(this.all[i]); this.lift_([i]); }
  handle(e) { let best = -1, least = 20; this.handles.forEach((p, i) => { const [x, y] = this.app.stage.onPage(new THREE.Vector3(...p)), d = Math.hypot(x - e.clientX, y - e.clientY); if (d < least) { least = d; best = i; } }); return best; }
  /** Takes locks out of the hair while they are changed; what is drawn in their place follows the hand. */
  lift_(list) { this.at = list[0]; this.lifted = new Set(list); for (const i of list) this.app.engine.ask({ do: 'lock', part: this.part(this.all[i]) }).then((r) => { if (this.lifted.has(i) && !this.ghosts.has(i)) this.ghost(i, r); }); this.app.soon(0); }
  drawn(r, q) { if (!this.busy && !this.dragging) return; this.last = r; if (!r.said.pos) return; this.ghost(q.do === 'draw' ? 'new' : this.at, r); if (q.do === 'lock') this.dotted(r.said.handles); }
  /** One lock as it will look, drawn at once. */
  ghost(id, { said, data }) {
    if (!said.pos) return; let m = this.ghosts.get(id);
    if (!m) { const like = [(this.app.stage.loose?.children[0] ?? this.app.stage.meshes.find((x) => x.name === 'hair')?.mesh)?.material ?? []].flat(); m = new THREE.Mesh(new THREE.BufferGeometry(), like.map((x) => x.clone())); m.frustumCulled = false; this.ghosts.set(id, m); this.app.stage.scene.add(m); }
    const c = id === 'new' ? this.form.color : this.all[id]?.color; for (const x of m.material) if (!x.isOutline) { if (c) { x.map = x.shadeMultiplyTexture = null; x.color.set(c); x.needsUpdate = true; } }
    const g = m.geometry; g.setAttribute('position', new THREE.BufferAttribute(floats(data, said.pos).slice(), 3)); g.setAttribute('normal', new THREE.BufferAttribute(floats(data, said.nrm).slice(), 3)); g.setAttribute('uv', new THREE.BufferAttribute(floats(data, said.uv).slice(), 2)); g.setIndex(new THREE.BufferAttribute(whole(data, said.index).slice(), 1)); if (!g.groups.length) m.material.forEach((_, i) => g.addGroup(0, Infinity, i));
  }
  clear() { for (const m of this.ghosts.values()) { m.geometry.dispose(); m.material.forEach((x) => x.dispose()); m.removeFromParent(); } this.ghosts.clear(); }

  // What shows which locks are chosen.
  pose() {
    if (this.app.mode !== 'hair') return; const on = this.app.page.id === 'grupos' ? this.lines.filter((l) => l.group && l.at === this.group) : this.lines.filter((l) => !l.group && this.chosen.has(l.at)), p = [];
    for (const { line } of on) for (let i = 3; i < line.length; i += 3) p.push(...line.slice(i - 3, i + 3)); this.mark.geometry.dispose(); this.mark.geometry = new THREE.BufferGeometry(); this.mark.geometry.setAttribute('position', new THREE.Float32BufferAttribute(p, 3));
    const i = this.one; if (this.kind === 'points' && i >= 0 && this.all[i] && !this.busy) this.app.engine.ask({ do: 'lock', part: this.part(this.all[i]) }).then((r) => { if (this.one === i && this.kind === 'points') this.dotted(r.said.handles); }).catch(() => {}); else if (this.kind !== 'points') this.dotted([]);
    this.hook(['move', 'turn', 'size'].includes(this.kind) && this.chosen.size > 0 && this.app.page.id === 'mano');
  }
  dotted(all) { this.handles = all; const m = new THREE.Matrix4(), c = new THREE.Color(), n = Math.min(40, all.length); this.dots.count = n; for (let i = 0; i < n; i++) { const p = new THREE.Vector3(...all[i]), r = 5 * this.app.stage.grain(p); this.dots.setMatrixAt(i, m.makeScale(r, r, r).setPosition(p)); this.dots.setColorAt(i, c.set(i === this.held ? 0xcf3b2b : i ? BLUE : 0x7f9bd0)); } this.dots.instanceMatrix.needsUpdate = true; if (this.dots.instanceColor) this.dots.instanceColor.needsUpdate = true; }
  tick() { if (this.handles.length) this.dotted(this.handles); }
  async netted() {
    this.net.visible = this.guide && this.app.mode === 'hair'; if (!this.net.visible) return; let r; try { r = await this.app.engine.ask({ do: 'guide', lift: this.lift, low: -0.35 }); } catch { return; }
    const p = floats(r.data, r.said.pos), out = [], W = 37, H = 21, at = (j, i) => p.slice(3 * (j * W + i), 3 * (j * W + i) + 3); for (let j = 0; j < H; j += 2) for (let i = 0; i < W - 1; i++) if (j) out.push(...at(j, i), ...at(j, i + 1)); for (let i = 0; i < W - 1; i += 3) for (let j = 0; j < H - 1; j++) out.push(...at(j, i), ...at(j + 1, i));
    this.net.geometry.dispose(); this.net.geometry = new THREE.BufferGeometry(); this.net.geometry.setAttribute('position', new THREE.Float32BufferAttribute(out, 3));
  }
  /** Arrows and rings for whole locks. */
  hook(on) {
    const g = this.gizmo; if (this.dragging) return; g.detach(); g.enabled = on; g.getHelper().visible = on; if (!on) return; const all = this.lines.filter((l) => !l.group && this.chosen.has(l.at)); if (!all.length) { g.getHelper().visible = false; g.enabled = false; return; }
    // Turned about their roots, moved from there as well.
    const mid = new THREE.Vector3(); all.forEach((l) => mid.add(new THREE.Vector3(...l.line.slice(0, 3)))); this.proxy.position.copy(mid.divideScalar(all.length)); this.proxy.quaternion.identity(); this.proxy.scale.set(1, 1, 1); this.proxy.updateMatrixWorld(true); g.setMode({ move: 'translate', turn: 'rotate', size: 'scale' }[this.kind]); g.setSpace('world'); g.attach(this.proxy);
  }
  grab() { this.dragging = true; this.home = this.proxy.matrixWorld.clone().invert(); this.froms = [...this.chosen].map((i) => [i, copy(this.all[i])]); this.new = new Map(); this.lift_([...this.chosen]); }
  async shift() {
    if (!this.dragging || this.moving) { this.later = true; return; } this.moving = true; this.later = false; if (this.kind === 'size') { const s = this.proxy.scale, k = Math.max(0.05, Math.abs([s.x, s.y, s.z].reduce((a, b) => (Math.abs(b - 1) > Math.abs(a - 1) ? b : a), 1))); this.proxy.scale.set(k, k, k); }
    this.proxy.updateMatrixWorld(true); const m = this.proxy.matrixWorld.clone().multiply(this.home).toArray();
    try { await Promise.all(this.froms.map(async ([i, t]) => { const r = await this.app.engine.ask({ do: 'lock', part: this.part(t), change: { matrix: m } }); this.new.set(i, r.said); if (this.dragging) this.ghost(i, r); })); } catch { /* too far away: it stays where it was */ }
    this.moving = false; if (this.later) await this.shift();
  }
  async letGo() { await this.shift(); while (this.moving) await new Promise((y) => setTimeout(y, 8)); this.dragging = false; const all = this.new; this.app.edit(() => { for (const [i, s] of all) { this.all[i].points = s.points; if (this.kind === 'size') this.all[i].width = s.width; } }); this.lifted.clear(); this.app.commit(); this.app.draw(); }

  // Measures.
  args() { return own(this.form); }
  now(k) { const i = [...this.chosen][0]; return i !== undefined && k === 'width' && widths(this.all[i]) || (i === undefined ? this.form : { ...START, ...this.all[i] })[k]; }
  change(k, x, done) { if (!this.chosen.size) { if (x === undefined || x === null) delete this.form[k]; else this.form[k] = x; return; } this.app.edit(() => { for (const i of this.chosen) { if (['width', 'root', 'taper', 'end'].includes(k)) this.outline(this.all[i], i, k, x ?? START[k]); if (x === undefined || x === null || x === '' || (x === START[k])) delete this.all[i][k]; else this.all[i][k] = x; } }, { done }); }
  /** A lock that has a width of its own at every point keeps its outline as it grows wider; where that narrows is a matter of the measures again as soon as somebody changes them. */
  outline(t, i, k, x) {
    const most = widths(t); if (!most) return; const bare = (q) => q.split(',').slice(0, 3).join(',');
    if (k !== 'width') { t.width = most; t.points = t.points.split(' ').map(bare).join(' '); return; }
    // While somebody pulls at it the first outline counts, so that nothing is lost on the way.
    let r = (this.first ??= new Map()).get(i); if (r?.now !== t.points) this.first.set(i, r = { from: t.points.split(' ').map((q) => [bare(q), +(q.split(',')[3] ?? most)]), most }); t.points = r.now = r.from.map(([p, w]) => `${p},${+(w * x / r.most).toFixed(5)}`).join(' ');
  }
  /** Does something to every chosen lock: a change the engine knows, one after the other. */
  async each(change, more) { const list = [...this.chosen], got = await Promise.all(list.map((i) => this.app.engine.ask({ do: 'lock', part: this.part(this.all[i]), change }))); this.app.edit(() => list.forEach((i, n) => { this.all[i].points = got[n].said.points; more?.(this.all[i]); }), { done: true }); this.app.draw(); }
  async twin(flip) {
    const list = [...this.chosen]; if (!list.length) return; const got = await Promise.all(list.map((i) => this.app.engine.ask({ do: 'lock', part: this.part(this.all[i]), change: flip ? { flip: true } : { matrix: new THREE.Matrix4().makeTranslation(0.012, 0, 0.004).toArray() } })));
    this.app.edit(() => { const n = this.all.length; list.forEach((i, k) => this.all.push({ ...copy(this.all[i]), points: got[k].said.points, ...(flip ? { mirror: undefined } : {}) })); this.chosen = new Set(list.map((_, k) => n + k)); }, { done: true }); this.app.draw();
  }
  remove() { if (this.app.page.id === 'grupos') { this.app.edit(() => this.groups.splice(this.group, 1), { done: true }); this.group = 0; } else { if (!this.chosen.size) return; this.app.edit((s) => { s.locks.strands = this.all.filter((_, i) => !this.chosen.has(i)); }, { done: true }); this.chosen.clear(); } this.held = -1; this.pose(); this.app.draw(); }
  async loosen(group) {
    const r = await this.app.engine.ask(group === undefined ? { do: 'loosen' } : { do: 'loosen', group: this.groups.slice(0, group).filter((g) => !g.off).length }), n = this.all.length;
    this.app.edit((s) => { const l = this.locks(s); (l.strands ??= []).push(...r.said.strands); if (group === undefined) l.own = false; else l.groups.splice(group, 1); }, { done: true }); this.chosen = new Set(group === undefined ? [] : r.said.strands.map((_, i) => n + i)); this.kind = 'pick'; this.app.foot(); return r.said.strands.length;
  }

  // Fine hair, on the page only.
  comb() { this.dispose(); const { stage, look } = this.app; if (!look.on || stage.wire || !stage.vrm || this.app.mode) return; const { color, tips } = values(this.app.doc).hair; const was = stage.meshes.filter((m) => m.mesh.visible).map((m) => m.mesh); try { this.strands = fine(stage.renderer, stage.scene, stage.vrm, { ...look, color, tips }); stage.under = new Set(was.filter((m) => !m.visible)); } catch (e) { console.warn(e); look.on = false; } }
  dyed() { const { color, tips } = values(this.app.doc).hair; this.strands?.set({ color, tips }); }
  dispose() { if (!this.strands) return; this.strands.dispose(); this.strands = null; this.app.stage.under = null; this.app.stage.shown(); }
}

/** The widest place of a lock with widths of its own, or 0. */
const widths = (t) => Math.max(0, ...(t?.points ?? '').split(' ').map((q) => +(q.split(',')[3] ?? 0)));
const forms = (app, h, rows) => rows.map((r) => { const [k] = r, value = h.now(k), base = START[k]; if (k === 'zone' && !h.chosen.size) return ''; return measure(r, { value: value ?? base ?? (k === 'zone' ? '' : undefined), own: value !== undefined && value !== base, input: (x) => h.change(k, k === 'layer' ? +x : x), done: () => { app.commit(); if (['color', 'tips', 'section', 'layer', 'zone', 'mirror'].includes(k)) { app.draw(); app.foot(); } }, reset: base === undefined ? undefined : () => { h.change(k, base, true); app.draw(); } }); });
const listed = (app, h, all, on, name, chosen) => el('div', { className: `list${all.length > 7 ? ' long' : ''}` }, all.map((t, i) => el('div', { className: `item${on(i) ? ' on' : ''}${t.off ? ' off' : ''}` }, el('span', { className: 'dot', style: `background:${t.color ?? app.v.hair.color}` }), el('button', { type: 'button', className: 'name', textContent: name(t, i), onclick: (e) => chosen(i, e) }), mini(t.off ? 'hidden' : 'eye', t.off ? 'Mostrar' : 'Ocultar', () => { app.edit(() => { if (t.off) delete t.off; else t.off = true; }, { done: true }); app.draw(); }), mini('trash', 'Eliminar', () => { app.edit(() => all.splice(i, 1), { done: true }); h.chosen.clear(); h.group = 0; h.held = -1; app.draw(); }))));

export const hairPages = {
  /** Anime or fine hair, with its own controls. */
  finish(app) {
    const { look, hair } = app, keep = () => app.store.look(look), set = (on) => { look.on = on; keep(); app.note(on ? 'Peinando…' : ''); app.draw(); setTimeout(() => { hair.comb(); app.note(''); }, 30); };
    const slide = (k, label, low, high) => slider({ label, low, high, step: 0.05, value: look[k], input: (x) => { look[k] = x; hair.strands?.set(look); keep(); } });
    return part('Acabado', null, el('div', { className: 'picks' }, pick('Anime', !look.on, () => set(false)), pick('Pelo fino', look.on, () => set(true))), look.on ? [slide('toon', 'Más anime', 0, 1), slide('airy', 'Transparencia', 0.5, 2), slide('shine', 'Brillo', 0, 2), hint('El pelo fino se ve aquí. El archivo se descarga con el acabado anime.')] : '');
  },
  locks(app) {
    const h = app.hair, n = h.chosen.size, all = h.all, l = app.state.locks ?? {}, some = n > 0;
    const pickOne = (i, e) => { if (e.shiftKey && h.last_ !== undefined) for (let k = Math.min(i, h.last_); k <= Math.max(i, h.last_); k++) h.chosen.add(k); else if (e.ctrlKey || e.metaKey || h.many) { if (!h.chosen.delete(i)) h.chosen.add(i); } else h.chosen = new Set([i]); h.last_ = i; h.held = -1; h.pose(); app.draw(); };
    const say = async () => { app.note('Separando mechones…'); const k = await h.loosen(); app.note(`${k} mechones listos para editar uno a uno`); app.draw(); };
    return [
      part('Mechones', all.length ? [link(n === all.length ? 'Ninguno' : 'Elegir todos', () => { h.chosen = new Set(n === all.length ? [] : all.map((_, i) => i)); h.pose(); app.draw(); })] : null,
        all.length ? listed(app, h, all, (i) => h.chosen.has(i), (t, i) => t.name ?? `Mechón ${i + 1}`, pickOne) : hint('Elige el pincel y dibuja sobre la cabeza, de la raíz a la punta. Fuera del personaje, arrastrar gira la vista.'),
        all.length ? flag({ label: 'Elegir varios al tocar', value: h.many, input: (x) => { h.many = x; } }) : '', flag({ label: 'Ver el peinado de base', value: l.own !== false, input: (x) => { app.edit((s) => { h.locks(s).own = x; }, { done: true }); } }),
        l.own !== false ? row(act('Convertir el peinado en mechones', say, { ic: 'points', title: 'Cada mechón del peinado pasa a poder editarse' })) : ''),
      some ? part(n === 1 ? 'El mechón elegido' : `${n} mechones elegidos`, null, row(act('Suavizar', () => h.each({ smooth: 0.8 })), act('Voltear', () => h.each({ flip: true })), act('Alargar', () => h.each({ longer: 1.12 })), act('Acortar', () => h.each({ longer: 0.89 })), act('Despegar', () => h.each({ lift: 0.02 })), act('Acercar', () => h.each({ lift: -0.02 }))), row(act('Duplicar', () => h.twin(false), { ic: 'copy' }), act('Copia en espejo', () => h.twin(true), { ic: 'mirror' }), act('Eliminar', () => h.remove(), { ic: 'trash', bad: true })),
        h.kind === 'points' && n === 1 ? [slider({ label: 'Arrastre suave', low: 0, high: 1, step: 0.05, value: h.soft, input: (x) => { h.soft = x; } }), h.held >= 0 ? [slider({ label: `Grosor en el punto ${h.held + 1}`, low: 0.002, high: 0.2, step: 0.001, value: +(all[h.one]?.points.split(' ')[h.held]?.split(',')[3] ?? h.now('width')), input: (x) => { h.pinch = x; }, done: () => h.each({ handle: h.held, width: h.pinch }) }), row(act('Quitar este punto', () => { const k = h.held; h.held = -1; h.each({ handle: k, remove: true }); }))] : hint('Arrastra los puntos azules. Toca uno para cambiar su grosor.'), row(act('Añadir puntos', () => h.each({ insert: 0.5 })), act('Menos puntos', () => h.each({ count: Math.max(3, (all[h.one]?.points.split(' ').length ?? 6) - 2) })))] : '')
        : part('Pincel', null, slider({ label: 'Distancia a la cabeza', low: -0.02, high: 0.4, step: 0.005, value: h.lift, input: (x) => { h.lift = x; clearTimeout(h.wait); h.wait = setTimeout(() => h.netted(), 80); } })),
      part('Forma', null, forms(app, h, FORM.slice(0, 4)), more('Más medidas', h.wide_, forms(app, h, FORM.slice(4)))),
    ];
  },
  combs(app) {
    const h = app.hair, all = h.groups, g = all[h.group], usual = g && MEASURES.all.combs[g.word], set = (k, x) => app.edit(() => { if (x === undefined || x === null || x === '') delete g[k]; else g[k] = x; }), rows = g && [...COMB, ...FORM.filter(([k]) => k !== 'zone')];
    const one = (r) => { const [k] = r, value = g[k] ?? usual[k]; return measure(r, { value, own: k in g, input: (x) => set(k, k === 'layer' ? +x : x), done: () => { app.commit(); if (['color', 'tips', 'section', 'layer', 'mirror'].includes(k)) app.draw(); }, reset: () => { set(k); app.commit(); app.draw(); } }); };
    return [part('Grupos de mechones', null, hint('Cada grupo hace crecer varios mechones a partir de unas medidas. Añade los que quieras.'), row(Object.entries(COMBS).map(([w, t]) => act(t, () => { app.edit((s) => { ((h.locks(s).groups) ??= []).push({ word: w, seed: 1 + all.length }); }, { done: true }); h.group = h.groups.length - 1; app.draw(); }, { ic: 'plus' }))),
      all.length ? listed(app, h, all, (i) => i === h.group, (t, i) => `${COMBS[t.word]}, grupo ${i + 1}`, (i) => { h.group = i; h.pose(); app.draw(); }) : '', flag({ label: 'Ver el peinado de base', value: app.state.locks?.own !== false, input: (x) => app.edit((s) => { h.locks(s).own = x; }, { done: true }) })),
      g ? [part(`${COMBS[g.word]}, grupo ${h.group + 1}`, [link('Restablecer', () => { app.edit(() => { all[h.group] = { word: g.word }; }, { done: true }); app.draw(); })], rows.slice(0, 5).map(one), more('Colocación y caída', true, rows.slice(5, 12).map(one)), more('Forma de los mechones', false, rows.slice(12).map(one)), row(act('Separar en mechones sueltos', async () => { await h.loosen(h.group); app.visit(app.area, 'mano'); }, { ic: 'points' }), act('Duplicar', () => { app.edit(() => all.push({ ...copy(g), seed: (g.seed ?? 1) + 1 }), { done: true }); h.group = all.length - 1; app.draw(); }, { ic: 'copy' })))] : ''];
  },
  dye(app) {
    const all = app.state.dye ?? [], put = (fn, done) => app.edit((s) => { fn(s.dye ??= []); if (!s.dye.length) delete s.dye; }, { done });
    return part('Tinte por franjas', all.length ? [link('Quitar todo', () => { app.edit((s) => { delete s.dye; }, { done: true }); app.draw(); })] : null, hint('El pelo pasa de su color al de cada franja, de arriba hacia abajo. La altura se cuenta en cabezas desde la barbilla.'), all.map((d, i) => el('div', { className: 'part' }, el('div', { className: 'title' }, el('h3', { textContent: `Franja ${i + 1}` }), mini('trash', 'Quitar', () => { put((a) => a.splice(i, 1), true); app.draw(); })), slider({ label: 'Desde la altura', low: -3.5, high: 1.1, step: 0.02, value: d.y, input: (y) => put((a) => { a[i].y = y; }), done: () => app.commit() }), colour({ label: 'Color', value: d.color, input: (c) => put((a) => { a[i].color = c; }), done: () => app.commit() }))), all.length < 12 ? row(act('Añadir una franja', () => { put((a) => a.push({ y: +((a.at(-1)?.y ?? 0.8) - 0.4).toFixed(2), color: a.length % 2 ? '#6a8ad8' : '#e87898' }), true); app.draw(); }, { ic: 'plus' })) : '');
  },
  swing(app) {
    const h = app.hair, zone = h.zone ?? 'all', all = app.state.locks?.swing ?? {}, now = all[zone] ?? {}, set = (k, x) => app.edit((s) => { const w = (h.locks(s).swing ??= {}), o = (w[zone] ??= {}); if (x === undefined) delete o[k]; else o[k] = x; if (!Object.keys(o).length) delete w[zone]; });
    const tries = { girar: 'Girar', cabeza: 'Mover la cabeza', correr: 'Correr', viento: 'Viento' };
    return part('Rebote del pelo', Object.keys(now).length ? [link('Restablecer', () => { app.edit((s) => { delete s.locks.swing[zone]; }, { done: true }); app.draw(); })] : null, picks('Zona', Object.fromEntries(Object.entries(ZONES).map(([k, t]) => [k, all[k] ? `${t} *` : t])), zone, (z) => { h.zone = z; app.draw(); }), SWING.map(([k, label, low, high, step, usual]) => slider({ label, low, high, step, value: now[k] ?? usual, own: k in now, input: (x) => set(k, x), done: () => app.commit(), reset: () => { set(k); app.commit(); app.draw(); } })), hint('Lo que no cambies conserva el valor de cada zona. Pruébalo con un movimiento:'), el('div', { className: 'picks' }, pick('Quieta', !app.live.move, () => { app.live.start(''); app.foot(); app.draw(); }), Object.entries(tries).map(([k, t]) => pick(t, app.live.move === k, () => { app.live.start(k); app.foot(); app.draw(); }))));
  },
};
