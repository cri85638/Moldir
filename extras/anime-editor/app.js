// The editor page: nine areas of tools round one figure. What is chosen goes into a recipe, the engine makes the figure from it.
import { AREAS, BASES, FACES, MOVES, PARTS, PEOPLE } from './catalog.js';
import { adult, calls, copy, decent, fresh, GROWN, moved, room, values } from './recipe.js';
import { $, act, colour, el, flag, hint, icon, link, measure, menu, part, pick, picks, tool } from './ui.js';
import { Engine } from './engine.js';
import { Stage } from './stage.js';
import { Live } from './live.js';
import { ends, skeleton } from './bones.js';
import { Store } from './store.js';
import { hairPages, HairDesk } from './hair.js';
import { paintPages, PaintDesk } from './paint.js';
import { photoPages, PhotoDesk } from './photo.js';
import { extraPages } from './extra.js';
import { beachPages } from './beach.js';
import { filePages } from './files.js';

const mobile = () => matchMedia('(max-width:820px)').matches;

class App {
  constructor() {
    this.doc = fresh(); this.store = new Store(); this.engine = new Engine(WORKER); this.stage = new Stage($('#view')); this.past = []; this.at = -1; this.dirty = false; this.area = AREAS[0]; this.page = AREAS[0].pages[0]; this.mode = ''; this.tool = null; this.known = new Set(); this.chain = Promise.resolve(); this.asked = 0;
    this.rig = skeleton(this.stage.scene, this.stage.cam, this.stage.canvas, this.stage.orbit, (what) => this.photo.rigged(what)); ends(MEASURES.man.hands.fist);
    this.stage.engine = this.engine; this.live = new Live(this.stage, this.rig, () => MEASURES[this.doc.base].hands.relaxed);
    this.hair = new HairDesk(this); this.paint = new PaintDesk(this); this.photo = new PhotoDesk(this);
    this.draws = { ...hairPages, ...paintPages, ...photoPages, ...extraPages, ...beachPages, ...filePages, dressing: () => this.dressing() };
    this.ready = new Promise((yes) => { this.isReady = yes; });
  }
  async start() {
    this.bars(); this.tabs(); this.pointers(); this.keys(); this.sizes();
    const saved = await this.store.load(); if (saved) this.doc = moved(saved); this.look = this.store.look(); this.adopt(); this.draw(); await this.assets(); this.commit(true); this.rebuild();
    let before = performance.now(); this.stage.renderer.setAnimationLoop(() => { const now = performance.now(), dt = Math.min((now - before) / 1000, 0.05); this.stage.shade.pace(now - before); before = now; this.tick(dt); });
  }
  tick(dt) {
    const s = this.stage; if (!this.photo.dragging) s.orbit.update(); if (this.live.vrm) { if (!this.live.still) this.live.pose(dt); this.rig.draw(); this.photo.tick(); } this.tool?.tick?.(); this.hair.strands?.prepare(s.cam); s.render(); this.photo.after();
  }

  // The recipe and its history.
  get state() { return this.doc.state; }
  /** Changes the recipe; the figure follows. `commit` closes the change as one step back. */
  edit(change, { quiet, done } = {}) { change(this.doc.state, this.doc); this.dirty = true; if (!quiet) this.soon(); if (done) this.commit(); }
  soon(wait = 40) { clearTimeout(this.timer); this.pending = true; this.timer = setTimeout(() => this.rebuild(), wait); }
  /** Waits until the engine has everything that was chosen. */
  async settled() { if (this.pending) await this.rebuild(); while (this.busy) await this.busy; }
  commit(force) {
    if (!this.dirty && !force) return; this.dirty = false; this.past.splice(this.at + 1); this.past.push(copy(this.doc)); if (this.past.length > 160) this.past.shift(); this.at = this.past.length - 1; this.store.keep(this.doc); this.steps(); if (this.rough) this.soon(0);
  }
  go(by) { if (this.dirty) this.commit(); const to = this.at + by; if (to < 0 || to >= this.past.length) return; this.tool?.cancel?.(); this.at = to; this.doc = copy(this.past[to]); this.adopt(); this.store.keep(this.doc); this.steps(); this.draw(); this.rebuild(); }
  steps() { this.back.disabled = this.at <= 0; this.forth.disabled = this.at >= this.past.length - 1; this.title(); }
  /** Another character altogether. */
  async open(doc) { this.doc = moved(doc); this.stage.framed = ''; this.adopt(); await this.assets(); this.dirty = true; this.commit(); this.draw(); this.rebuild(); }
  adopt() { this.rig.turns = this.doc.pose.turns; this.live.faces = this.doc.pose.faces; this.photo.adopt(); this.hair.adopt(); this.paint.adopt(); }
  /** Pictures and objects the recipe speaks of, told to the engine once. */
  async assets() { for (const [id, data] of Object.entries(this.doc.assets)) if (!this.known.has(id)) { this.known.add(id); await this.engine.ask({ do: 'asset', name: id, data }); } }
  asset(id, data) { this.doc.assets[id] = data; return this.assets(); }

  /** Makes the figure from the recipe. One at a time; what changed meanwhile is made next. While a control is
   *  still held large pictures are drafts; they are finished when it is let go, or when the hand rests. */
  async rebuild(fine) {
    clearTimeout(this.timer); clearTimeout(this.rest); if (this.busy) { this.again = true; return this.busy; } this.pending = false; const draft = this.dirty && !fine;
    const slow = setTimeout(() => this.note('Actualizando…'), 260);
    this.busy = (async () => { const sent = copy(this.doc); try { await this.show(await this.engine.ask({ do: 'make', base: sent.base, parts: calls(sent, this.hair.lifted), hair: this.mode === 'hair', draft })); this.rough = draft; this.good = sent; this.refusals = 0; } catch (e) { this.refused(e, sent); } })();
    await this.busy; clearTimeout(slow); this.busy = null; if (this.again) { this.again = false; return this.rebuild(); } if (this.rough) { if (this.dirty) this.rest = setTimeout(() => this.rebuild(true), 700); else return this.rebuild(true); }
  }
  /** What the engine refuses is taken back, so that nobody is left with a character that cannot be shown. */
  refused(e, sent) {
    this.refusals = (this.refusals ?? 0) + 1; if (this.refusals > 2) { this.note(e.message, true); return; } const first = !this.good, why = e.message.replace(/ \(usage: .*$/s, '');
    // What was kept from the last visit is not lost: it waits in the closet.
    if (first) { this.store.hangUp({ id: `c${Date.now()}`, kind: 'all', name: sent.name || 'Recuperado', picture: '', data: sent }); this.past = []; this.at = -1; this.doc = fresh(sent.base); }
    else { if (!this.dirty && this.at > 0) { this.past.splice(this.at); this.at = this.past.length - 1; } this.doc = copy(this.good); }
    this.dirty = false; this.pending = false; this.adopt(); if (first) this.commit(true); else { this.store.keep(this.doc); this.steps(); } this.draw(); this.again = true; this.sorry = first ? `Lo guardado no se pudo abrir y quedó en el clóset (${why})` : `No se pudo aplicar, así que lo deshice (${why})`;
  }
  /** Answers are shown in the order they were given. */
  show(r) {
    const run = async () => {
      const all = await this.stage.apply(r), v = values(this.doc), h = v.body.height, s = this.stage; s.size = { top: h, chin: h - h / v.body.heads };
      if (all) { this.hair.dispose(); this.live.wear(s.vrm); if (!s.framed) s.frame(this.area.view); this.hair.comb(); }
      else if (r.said.kind !== 'same') this.live.details?.take(); if (r.said.kind !== 'same') this.hair.dyed(); this.note(this.sorry ?? this.advice(r.said.warn ?? []), Boolean(this.sorry)); this.sorry = null; this.tool?.fresh?.(r.said.kind); this.paint.fresh(); this.photo.fresh(all); if (r.said.kind !== 'same') this.weave(); this.isReady();
    };
    this.chain = this.chain.then(run, run); return this.chain;
  }
  /** The maps of the clothes take longer than the figure, so they come when nothing is being changed. */
  weave() { clearTimeout(this.loom); clearTimeout(this.calm); this.loom = setTimeout(async () => { if (this.busy || this.pending || this.rough) { this.weave(); return; } try { const r = await this.engine.ask({ do: 'weave', known: [...this.stage.pictures.keys()].filter((k) => k[0] === 'w') }); this.chain = this.chain.then(() => this.stage.woven(r)); if (!mobile()) { clearTimeout(this.calm); this.calm = setTimeout(() => this.photo.dark.folds(), 1600); } } catch { /* The figure is there without them. */ } }, 320); }
  patch(r) { this.chain = this.chain.then(() => this.stage.patch(r)); return this.chain; }
  /** The engine's remarks on proportions, in the page's language. */
  advice(all) { const w = all.join(' '); return /legs are/.test(w) ? 'Piernas fuera de lo habitual para esa cantidad de cabezas' : /heads tall/.test(w) ? 'Lo habitual son 6 a 7.5 cabezas' : /startled/.test(w) ? 'Ojos más altos que anchos: la mirada se ve asustada' : ''; }
  note(t, bad) { const n = $('#note'); n.textContent = t ?? ''; n.className = bad ? 'bad' : ''; clearTimeout(this.quiet); if (t && !bad) this.quiet = setTimeout(() => { n.textContent = ''; }, 6000); }

  // The nine areas.
  tabs() { $('#tabs').replaceChildren(...AREAS.map((a) => { const b = el('button', { type: 'button', className: `tab${a.name.length > 8 ? ' long' : ''}`, role: 'tab', title: a.name, 'aria-label': a.name, onclick: () => this.visit(a) }, icon(a.icon), a.name); b.dataset.area = a.id; return b; })); }
  visit(area, page) {
    if (typeof area === 'string') area = AREAS.find((a) => a.id === area); if (typeof page === 'string') page = area.pages.find((p) => p.id === page); const moved = area !== this.area; area.last = page ?? area.last ?? area.pages[0]; this.area = area; this.page = area.last; if (this.page.id !== 'ajuste' && this.stage.tension) { this.stage.strain(false); if (this.live.cloth) this.live.cloth.tension = false; }
    this.setMode(this.page.mode ?? ''); if (moved) { this.photo.lit(); this.stage.frame(area.view); } this.photo.show(); this.draw(true);
  }
  setMode(mode) {
    if (mode === this.mode) return; const was = this.mode; this.tool?.leave?.(); this.mode = mode; this.tool = mode === 'hair' ? this.hair : mode === 'paint' ? this.paint : null; this.stage.arms = Boolean(mode); this.live.freeze(Boolean(mode));
    const { ROTATE, PAN, DOLLY } = { ROTATE: 0, DOLLY: 1, PAN: 2 }; this.stage.orbit.mouseButtons = mode ? { LEFT: ROTATE, MIDDLE: PAN, RIGHT: ROTATE } : { LEFT: ROTATE, MIDDLE: DOLLY, RIGHT: PAN };
    // The hair that was worked on goes back on its bones.
    if (was === 'hair' && this.stage.loose) this.engine.ask({ do: 'again', known: true }).then((r) => this.show(r));
    // Tools work on the hair as it is in the file; fine strands are combed again afterwards.
    if (this.look?.on && (mode || !(was === 'hair' && this.stage.loose))) this.hair.comb();
    this.tool?.enter?.(); this.foot();
  }
  draw(fresh) {
    this.panel ??= $('#panel'); const top = this.panel.scrollTop; document.querySelectorAll('.tab').forEach((t) => { const on = t.dataset.area === this.area.id; t.classList.toggle('on', on); t.setAttribute('aria-selected', String(on)); });
    $('#pages').replaceChildren(...(this.area.pages.length > 1 ? this.area.pages : []).map((p) => el('button', { type: 'button', className: `page${p === this.page ? ' on' : ''}`, textContent: p.name, onclick: () => this.visit(this.area, p) }))); $('#pages').style.display = this.area.pages.length > 1 ? '' : 'none';
    if (fresh) document.querySelector('.page.on')?.scrollIntoView({ block: 'nearest', inline: 'center' });
    this.v = values(this.doc); this.panel.replaceChildren(...[this.page.draw ? this.draws[this.page.draw](this) : [], (this.page.blocks ?? []).map((b) => this.block(b))].flat(9).filter(Boolean)); this.panel.scrollTop = fresh ? 0 : top;
  }
  /** All measures of a part. */
  block({ part: p, title }) {
    if (p === 'tan_lines' && !adult(this.doc)) return '';
    const { v } = this, own = this.state[p] ?? {}, last = p === 'body' && this.base();
    const rows = PARTS[p].map((r) => {
      const [k, label, low] = r, limits = v.limits[p]?.[k], free = room(v, p, k), way = free === null || limits === undefined ? free : limits; if (way === null) return '';
      if (k === 'word') return this.words(p, label, low);
      const set = (x) => this.edit((s) => { const o = (s[p] ??= {}); if (x === undefined || (x === null && k !== 'shadow' && k !== 'lips')) delete o[k]; else o[k] = x === null ? 'none' : x; });
      return measure(r, { value: p === 'eyes' && k === 'shadow' ? own[k] ?? 'none' : v[p][k], own: k in own, room: way, input: set, done: () => { this.commit(); if (['pattern', 'height', 'bare', 'window'].includes(k) || low === 'maybe') this.draw(); }, reset: () => { set(undefined); this.commit(); this.draw(); } });
    });
    const said = p === 'head' && hint('Cada tipo trae sus pestañas y sus cejas; los de gente normal, también ojos, nariz y boca. Lo que elijas después en otra parte manda.');
    return [last || '', part(title, Object.keys(own).length ? [link('Restablecer', () => { this.edit((s) => { delete s[p]; }, { done: true }); this.draw(); })] : null, rows, said)];
  }
  base() { return part('Base', null, el('div', { className: 'picks' }, Object.entries(BASES).map(([b, t]) => pick(t, b === this.doc.base, () => this.rebase(b)))), hint('El cuerpo aprobado del que parte el personaje. Al cambiarlo se conservan pelo, ropa y accesorios.')); }
  rebase(b) { this.edit((s, d) => { d.base = b; for (const p of ['body', 'head', 'eyes', 'lashes', 'iris', 'brows', 'nose', 'mouth']) delete s[p]; decent(d); }, { done: true }); this.stage.framed = ''; this.draw(); }
  /** Shapes, styles and garments to choose from. */
  words(p, label, options) {
    const { v, doc } = this, M = MEASURES[doc.base], now = ['eyes', 'iris', 'brows', 'body'].includes(p) ? this.state[p]?.word ?? '' : p === 'hair' ? this.state.hair?.word ?? (['girl', 'woman'].includes(doc.base) ? 'bob' : 'short') : v[p].word;
    const there = Object.fromEntries(Object.entries(options).filter(([w]) => ['body', 'head'].includes(p) ? !w || M[p][w] : !GROWN.includes(w) || !['top', 'bottom'].includes(p) || adult(doc))); if (!Object.keys(there).length) return '';
    // A colour is shown as it lies in the iris: dark above, light below.
    const look = p === 'iris' ? (w) => ({ className: 'dyed', style: `border-bottom-color:${M.iris[w].iris.color}` }) : undefined;
    return picks(label, there, now, (w) => { if (['bangs', 'tails', 'braids', 'neckwear'].includes(p)) this.edit((s) => { (s[p] ??= {}).word = w; }, { done: true }); else this.choose(p, w); this.draw(); }, look);
  }
  /** A new shape, style or garment brings its own measures: single changes to them are dropped. */
  choose(p, w) {
    if (p === 'head' && w in PEOPLE) return this.person(w);
    const drop = { hair: ['bangs', 'sidelocks', 'hairback', 'tails', 'braids', 'dye', 'locks'], top: w === 'swimsuit' ? ['neckwear', 'bottom', 'socks'] : ['neckwear'], eyes: ['lashes'] }[p] ?? [], kept = { body: ['skin'], head: ['width', 'depth', 'crown', 'cheeks', 'jaw', 'chin', 'point', 'ears', 'elf', 'blush', 'hatch'], hair: ['color', 'tips', 'metal', 'ahoge', 'seed'], eyes: ['gap', 'y'], lashes: ['color'], brows: ['color'], iris: ['left', 'pupil', 'light'] }[p] ?? [];
    this.edit((s) => { if (p === 'head') this.unfreckled(s); const keep = Object.fromEntries(Object.entries(s[p] ?? {}).filter(([k]) => kept.includes(k))); drop.forEach((d) => delete s[d]); for (const place of { top: ['suit', 'top', ...(s.beach?.wrap?.kind === 'dress' ? ['wrap'] : [])], bottom: ['low', 'wrap'] }[p] ?? []) delete s.beach?.[place]; if (s.beach && !Object.keys(s.beach).length) delete s.beach; s[p] = w ? { ...keep, word: w } : keep; }, { done: true });
  }
  /** The freckles that came with a face go with it, unless they were changed. */
  unfreckled(s) {
    if (s.head?.word !== 'sunny' || !s.marks) return;
    s.marks = s.marks.filter((m) => m.word !== 'freckles' || Object.keys(m).length > 1); if (!s.marks.length) delete s.marks;
  }
  /** A whole face takes the place of what was chosen for eyes, brows, nose and mouth, but not of their colours. */
  person(w) {
    const only = (o, keys) => Object.fromEntries(Object.entries(o ?? {}).filter(([k]) => keys.includes(k)));
    this.edit((s) => {
      this.unfreckled(s); s.head = { ...only(s.head, ['depth', 'crown', 'ears', 'elf', 'blush', 'hatch']), word: w };
      for (const [p, keys] of Object.entries({ eyes: [], lashes: ['color'], brows: ['color'], nose: [], mouth: ['lips'] })) { const kept = only(s[p], keys); if (Object.keys(kept).length) s[p] = kept; else delete s[p]; }
      if (w === 'sunny' && !s.marks?.some((m) => m.word === 'freckles')) (s.marks ??= []).push({ word: 'freckles' });
    }, { done: true });
  }
  /** Everything off or on at once; what was chosen is kept. */
  dressing() {
    if (!adult(this.doc)) return part('Vestuario', null, hint('Las prendas se pueden quitar en Mujer y Hombre.'));
    const off = this.doc.bare, set = (x) => { this.edit((_, d) => { d.bare = x; }, { done: true }); this.draw(); }; return part('Vestuario', null, el('div', { className: 'picks' }, pick('Con ropa', !off, () => set(false)), pick('Sin ropa', off, () => set(true))));
  }

  // The bars on the stage.
  bars() {
    const s = this.stage; this.back = tool('undo', 'Deshacer (Ctrl+Z)', () => this.go(-1), { off: true }); this.forth = tool('redo', 'Rehacer (Ctrl+Mayús+Z)', () => this.go(1), { off: true }); this.face = tool('face', 'Personaje', null, { word: 'Personaje' });
    $('#head').replaceChildren(menu(this.face, (d, shut) => this.people(d, shut)), el('div', { className: 'set' }, this.back, this.forth));
    const view = (v, t) => tool('', t, () => s.frame(v), { word: t }), look = tool('eye', 'Te mira', () => { this.live.wish.follow = !this.live.wish.follow; look.classList.toggle('on', this.live.wish.follow); this.live.watch(); });
    const wire = tool('guide', 'Ver la malla', () => { s.wire = !s.wire; wire.classList.toggle('on', s.wire); s.dress(); this.hair.comb(); });
    $('#views').replaceChildren(el('div', { className: 'set' }, ...[['all', 'body', 'Cuerpo entero'], ['face', 'face', 'Cara'], ['back', 'orbit', 'Por detrás']].map(([v, i, t]) => tool(i, t, () => s.frame(v)))), look, wire); this.foot();
  }
  title() { const w = this.face.querySelector('.word'); if (w) w.textContent = this.doc.name || BASES[this.doc.base]; }
  people(d, shut) {
    const go = (doc) => { shut(); this.open(doc); };
    d.append(el('input', { className: 'field', value: this.doc.name, placeholder: 'Nombre del personaje', maxLength: 40, onchange: (e) => { this.edit((_, x) => { x.name = e.target.value.trim(); }, { quiet: true, done: true }); this.title(); } }), el('p', { className: 'hint', textContent: 'Empezar de nuevo' }), el('div', { className: 'picks' }, Object.entries(BASES).map(([b, t]) => pick(t, false, () => go(fresh(b))))), el('p', { className: 'hint', textContent: 'Ejemplos' }), el('div', { className: 'picks' }, Object.entries(CAST).map(([n, c]) => pick(n, false, () => go({ ...copy(c), name: n })))));
  }
  /** What stands at the foot of the stage: the tools of a mode, or moves and faces to try. */
  foot() {
    const f = $('#foot'), l = this.live; if (this.tool?.bar) { f.replaceChildren(...this.tool.bar()); return; }
    const a = tool('play', 'Movimiento', null, { word: MOVES[l.move] ?? 'Movimiento', on: Boolean(l.busy) }), b = tool('face', 'Expresión', null, { word: 'Expresión', on: Object.keys(l.faces).length > 0 });
    f.replaceChildren(menu(a, (d) => d.append(el('div', { className: 'picks' }, Object.entries(MOVES).map(([k, t]) => pick(t, l.move === k && !l.film, () => { l.start(k); this.foot(); })))), { up: true }),
      menu(b, (d) => d.append(el('div', { className: 'picks' }, pick('Normal', !Object.keys(l.faces).length, () => this.wear({})), Object.entries(FACES).filter(([k]) => !/^(aa|ih|ou|ee|oh|blink.*)$/.test(k)).map(([k, t]) => pick(t, l.faces[k] === 1, () => this.wear({ [k]: 1 }))))), { up: true }),
      tool('shake', 'Sacudir: arrastra al personaje', () => { l.shake = !l.shake; this.stage.orbit.enableRotate = !l.shake; this.note(l.shake ? 'Arrastra al personaje para sacudirlo' : ''); this.foot(); }, { on: l.shake }));
  }
  wear(faces) { this.doc.pose.faces = this.live.faces = faces; this.dirty = true; this.commit(); this.foot(); if (this.page.draw === 'mix') this.draw(); }

  // Hands on the stage.
  pointers() {
    const stage = $('#stage'), c = this.stage.canvas; let first = null; const own = (e) => e.target === c || e.target.dataset?.tool;
    stage.addEventListener('pointerdown', (e) => {
      if (this.handing || !own(e) || !this.tool || this.live.shake) return;
      if (first && e.pointerId !== first.pointerId) { this.tool.cancel(); const f = first; first = null; if (f.target === c) { this.handing = true; c.dispatchEvent(new PointerEvent('pointerdown', { pointerId: f.pointerId, pointerType: f.pointerType, clientX: f.clientX, clientY: f.clientY, pageX: f.pageX, pageY: f.pageY, button: 0, buttons: 1, isPrimary: true, bubbles: false })); this.handing = false; } return; }
      if (e.button !== 0 || !e.isPrimary || this.space) return;
      if (this.tool.down(e)) { e.stopPropagation(); first = e; c.setPointerCapture?.(e.pointerId); }
    }, true);
    stage.addEventListener('pointermove', (e) => { if (first?.pointerId === e.pointerId) { e.stopPropagation(); first = Object.assign(e, {}); this.tool?.move(e.getCoalescedEvents?.().length ? e.getCoalescedEvents() : [e], e); } else if (own(e) && !e.buttons) this.tool?.hover?.(e); }, true);
    for (const n of ['pointerup', 'pointercancel']) stage.addEventListener(n, (e) => { if (first?.pointerId !== e.pointerId) return; first = null; if (n === 'pointerup') this.tool?.up(e); else this.tool?.cancel(); }, true);
    // A tap that turned nothing is for the tool, if it takes one.
    let tap = null; c.addEventListener('pointerdown', (e) => { tap = e.isPrimary && e.button === 0 ? [e.clientX, e.clientY, performance.now()] : null; }); c.addEventListener('pointerup', (e) => { if (tap && Math.hypot(e.clientX - tap[0], e.clientY - tap[1]) < 6 && performance.now() - tap[2] < 600 && !this.hair.dragging) this.tool?.tap?.(e); tap = null; });
    stage.addEventListener('pointerleave', () => this.tool?.out?.()); stage.addEventListener('contextmenu', (e) => e.preventDefault());
  }
  keys() {
    addEventListener('keydown', (e) => {
      if (e.target.matches?.('input:not([type=range]):not([type=checkbox]):not([type=color]),textarea,select')) return; const k = e.key.toLowerCase(), ctrl = e.ctrlKey || e.metaKey;
      if (ctrl && k === 'z') { e.preventDefault(); this.go(e.shiftKey ? 1 : -1); return; } if (ctrl && k === 'y') { e.preventDefault(); this.go(1); return; } if (ctrl && k === 's') { e.preventDefault(); this.draws.saveProject(this); return; }
      if (k === ' ' && !e.target.matches?.('button,summary')) { this.space = true; e.preventDefault(); return; }
      if (this.tool?.key?.(k, e)) { e.preventDefault(); return; } if (ctrl || e.altKey) return;
      if (k >= '1' && k <= '9') this.visit(AREAS[k - 1]);
    });
    addEventListener('keyup', (e) => { if (e.key === ' ') this.space = false; this.tool?.keyup?.(e.key.toLowerCase()); }); addEventListener('blur', () => { this.space = false; });
  }
  /** The holes on the edge of the sheet make it wider or higher. */
  sizes() {
    const h = $('#pegs'), root = document.documentElement, fit = () => { this.stage.fit(); this.paint.fit(); this.photo.fit(); }, keep = this.store.size(); if (keep.wide) root.style.setProperty('--wide', `${keep.wide}px`); if (keep.tall) root.style.setProperty('--tall', `${keep.tall}dvh`);
    const set = (e) => { if (mobile()) { keep.tall = Math.round(Math.min(82, Math.max(18, 100 - e.clientY / innerHeight * 100))); root.style.setProperty('--tall', `${keep.tall}dvh`); } else { keep.wide = Math.round(Math.min(innerWidth * 0.6, Math.max(300, innerWidth - e.clientX))); root.style.setProperty('--wide', `${keep.wide}px`); } };
    h.addEventListener('pointerdown', (e) => { h.setPointerCapture(e.pointerId); h.onpointermove = set; h.onpointerup = () => { h.onpointermove = h.onpointerup = null; this.store.size(keep); }; });
    h.addEventListener('keydown', (e) => { const by = { ArrowLeft: 24, ArrowRight: -24, ArrowUp: 24, ArrowDown: -24 }[e.key]; if (!by) return; if (mobile()) { keep.tall = Math.min(82, Math.max(18, (keep.tall ?? 50) + by / 6)); root.style.setProperty('--tall', `${keep.tall}dvh`); } else { keep.wide = Math.min(innerWidth * 0.6, Math.max(300, (keep.wide ?? 410) + by)); root.style.setProperty('--wide', `${keep.wide}px`); } this.store.size(keep); });
    new ResizeObserver(() => { fit(); if (!['', 'own'].includes(this.stage.framed)) this.stage.frame(this.stage.framed); }).observe($('#stage')); fit();
    this.stage.orbit.addEventListener('start', () => { this.stage.framed = 'own'; });
  }
}
window.editor = new App();
window.editor.start();
