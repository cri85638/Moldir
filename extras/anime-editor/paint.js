// Painting on the figure: layers over every piece, with brush, eraser, bucket, blur and stickers, on the figure or on the flat picture.
import { BLENDS, STICKERS, pieceName } from './catalog.js';
import { Stream, floats } from './engine.js';
import { adult, copy } from './recipe.js';
import { act, ask, base64, choose, colour, download, el, flag, hint, link, mini, part, pick, row, slider, text, tool } from './ui.js';
import { HAIRY } from './stage.js';

const TOOLS = [['choose', 'select', 'Elegir la pieza (V)', 'v'], ['brush', 'brush', 'Pincel (B)', 'b'], ['erase', 'erase', 'Borrador (E)', 'e'], ['bucket', 'bucket', 'Bote de pintura (G)', 'g'], ['blur', 'blur', 'Difuminar (R)', 'r'], ['sticker', 'sticker', 'Calcomanía (S)', 's'], ['take', 'pick', 'Tomar un color de la pieza (Alt)', 'i']];
const SKIN = ['body', 'face', 'neck', 'iris', 'eye_white', 'mouth', 'lash', 'brow'], STROKES = ['brush', 'erase', 'blur'], near = (x, k = 1e5) => Math.round(x * k) / k;

export class PaintDesk {
  constructor(app) {
    Object.assign(this, { app, kind: 'brush', on: '', at: -1, color: '#c8485e', recent: ['#c8485e', '#f2c14e', '#4a90d8', '#58b368', '#252a37', '#ffffff'], size: 0.018, share: 0.02, soft: 0.3, strength: 1, pressure: true, calm: 0, mirror: false, reach: 0.15, sticker: { shape: 'star', image: '', size: 0.07, share: 0.12, turn: 0, flip: false, color: null, second: null }, flat: false, net: true, zoom: 0, pan: [0, 0] });
    this.stream = new Stream(app.engine, (a, b) => a.phase === 'stick' || b.phase === 'stick' ? b : { ...a, ...b, phase: a.phase === 'start' ? 'start' : b.phase, part: a.part ?? b.part, rays: a.rays && b.rays ? [...a.rays, ...b.rays] : b.rays, uv: a.uv && b.uv ? [...a.uv, ...b.uv] : b.uv }, (r) => this.painted(r));
    this.ring = el('div', { style: 'position:absolute;pointer-events:none;border:1.5px solid #fff;box-shadow:0 0 0 1px #252a37;border-radius:50%;display:none;transform:translate(-50%,-50%)' }); document.querySelector('#stage').append(this.ring); this.sheet = document.createElement('canvas'); this.fingers = new Map(); this.flatten();
  }
  get all() { return this.app.state.paint ?? []; }
  get layer() { return this.all[this.at]?.on === this.on ? this.all[this.at] : null; }
  get own() { return this.all.map((l, i) => [l, i]).filter(([l]) => l.on === this.on); }
  /** Holes in clothes are for grown-ups; hair and accessories of anybody may have them. */
  cuts(on = this.on) { return adult(this.app.doc) || HAIRY(on) || /^(hat|headband|ears|horns|halo|headphones|wings|tail|glasses|choker|necklace|worn)/.test(on); }

  adopt() { if (!this.layer) this.at = this.all.findLastIndex((l) => l.on === this.on); this.busy = false; }
  enter() { this.show(); this.seat(); this.fresh(); }
  /** The piece that is painted: the one of before, or the first that this figure has. */
  seat() { const there = this.app.stage.paintable().map(([n]) => n); if (!there.length || there.includes(this.on)) return false; this.on = ['top', 'skirt', 'trousers', 'body'].find((n) => there.includes(n)) ?? there[0]; this.at = this.own.at(-1)?.[1] ?? -1; return true; }
  leave() { this.cancel(); this.ring.style.display = 'none'; document.querySelector('#flat').classList.remove('on'); this.app.stage.solo = ''; this.app.stage.shown(); }
  fresh() { if (this.app.mode !== 'paint') return; if (this.seat() && this.app.page.id === 'pintar') this.app.draw(); this.lay(); if (this.layer) this.app.engine.ask({ do: 'paint', phase: 'ready', layer: this.at }).then((r) => this.app.patch(r).then(() => this.lay())).catch((e) => this.app.note(e.message, true)); }
  bar() {
    const set = (k) => () => { this.kind = k; this.app.foot(); this.app.draw(); this.out(); };
    return [el('div', { className: 'set' }, TOOLS.map(([k, i, t]) => tool(i, t, set(k), { on: this.kind === k }))), el('div', { className: 'set' }, tool('mirror', 'Pintar también del otro lado (X)', () => { this.mirror = !this.mirror; this.app.foot(); }, { on: this.mirror }), tool('flat', 'Ver la pieza extendida (U)', () => this.toggle(), { on: this.flat }))];
  }
  toggle() { this.flat = !this.flat; this.zoom = 0; this.out(); this.show(); this.app.foot(); this.app.draw(); this.lay(true); }
  show() { document.querySelector('#flat').classList.toggle('on', this.flat && this.app.mode === 'paint'); this.fit(); }
  key(k, e) {
    if (k === 'alt') { this.taking = true; return true; } if (e.ctrlKey || e.metaKey) return false; const t = TOOLS.find((t) => t[3] === k); if (t) { this.kind = t[0]; this.app.foot(); this.app.draw(); this.out(); return true; }
    if (k === '[' || k === ']') { this.wide((this.flat ? this.share : this.size) * (k === ']' ? 1.15 : 0.87)); this.app.draw(); return true; } if (k === 'x') { this.mirror = !this.mirror; this.app.foot(); return true; } if (k === 'u') { this.toggle(); return true; } if (k === 'escape') { this.cancel(); return true; } return false;
  }
  keyup(k) { if (k === 'alt') this.taking = false; }
  wide(x) { if (this.flat) this.share = near(Math.min(0.5, Math.max(0.001, x)), 1e4); else this.size = near(Math.min(0.25, Math.max(0.0008, x)), 1e4); }

  // Layers.
  add(on = this.on, more = {}) { if (!on) return; const n = this.all.filter((l) => l.on === on).length; this.app.edit((s) => { (s.paint ??= []).push({ on, name: `Capa ${n + 1}`, blend: 'normal', opacity: 1, ops: [], ...more }); }, { done: true }); this.on = on; this.at = this.all.length - 1; this.app.draw(); }
  choose(on) { this.on = on; this.at = this.own.at(-1)?.[1] ?? -1; this.fresh(); const s = this.app.stage; if (s.solo) { s.solo = SKIN.includes(on) ? '' : on; s.shown(); } this.zoom = 0; this.app.draw(); }
  shift(i, by) { const own = this.own.map(([, k]) => k), n = own.indexOf(i), to = own[n + by]; if (to === undefined) return; this.app.edit((s) => { [s.paint[i], s.paint[to]] = [s.paint[to], s.paint[i]]; }, { done: true }); this.at = to; this.app.draw(); }

  // Hands.
  words(kind = this.kind) {
    const f = this.flat ? { flat: true } : {}, m = this.mirror ? { mirror: true } : {}, size = this.flat ? this.share : this.size;
    if (kind === 'sticker') { const s = this.sticker, w = { size: this.flat ? s.share : s.size, ...(s.turn ? { turn: s.turn } : {}), ...(s.flip ? { flip: true } : {}), ...(this.strength < 1 ? { opacity: this.strength } : {}), ...f, ...m }; return s.image ? ['sticker', null, { image: `@${s.image}`, ...w }] : ['sticker', s.shape, { ...w, ...(s.color ? { color: s.color } : {}), ...(s.second ? { second: s.second } : {}) }]; }
    if (kind === 'bucket') return ['bucket', null, { color: this.color, reach: this.reach, ...(this.strength < 1 ? { opacity: this.strength } : {}) }];
    return [kind, null, { size, soft: this.soft, ...(this.strength < 1 ? { opacity: this.strength } : {}), ...(kind === 'brush' ? { color: this.color } : {}), ...f, ...m }];
  }
  place(e) { if (this.flat) { const p = this.uv(e); return p && { uv: [[...p, this.press(e)]] }; } return { rays: [this.app.stage.ray(e.clientX, e.clientY, this.press(e))] }; }
  press(e) { return this.pressure && e.pointerType === 'pen' ? Math.max(0.02, near(e.pressure, 100)) : 1; }
  hits(e) { return this.flat ? Boolean(this.uv(e)) : Boolean(this.app.stage.hit(e.clientX, e.clientY, this.on)); }
  down(e) {
    const kind = this.taking || e.altKey ? 'take' : this.kind; if (kind === 'choose' || !this.on || !this.hits(e)) return false; this.now = kind; if (kind === 'take') { this.take(e); this.busy = true; return true; }
    if (!this.layer) this.add(); if (this.layer.hidden) { this.app.note('La capa está oculta: muéstrala para pintar en ella', true); return false; } this.busy = true; this.soft_ = [e.clientX, e.clientY]; this.part = this.words(kind); this.layer_ = this.at;
    this.open = this.app.settled().then(() => { if (STROKES.includes(kind)) this.send({ phase: 'start', part: this.part, ...this.place(e) }); else if (kind === 'sticker') this.send({ phase: 'stick', part: this.part, ...this.place(e) }); }); if (kind === 'brush') this.used(this.color); return true;
  }
  move(list, e) {
    if (!this.busy || this.fingers.size > 1) return; if (this.now === 'take') { this.take(e); return; } const calm = this.calm, pts = list.map((p) => { const s = this.soft_; s[0] += (p.clientX - s[0]) * (1 - calm); s[1] += (p.clientY - s[1]) * (1 - calm); return { clientX: s[0], clientY: s[1], pressure: p.pressure, pointerType: p.pointerType }; });
    const all = pts.map((p) => this.place(p)).filter(Boolean); if (!all.length) return; const key = this.flat ? 'uv' : 'rays', put = STROKES.includes(this.now) ? { phase: 'move', [key]: all.flatMap((a) => a[key]) } : this.now === 'sticker' ? { phase: 'stick', part: this.part, ...all.at(-1) } : null;
    if (put) this.open.then(() => { if (this.busy) this.send(put); }); this.hover(e);
  }
  async up(e) {
    if (!this.busy) return; const kind = this.now, at = this.place(e), layer = this.layer_, base = this.part; if (kind === 'take') { this.busy = false; return; } await this.open; await this.stream.idle; this.busy = false;
    try {
      const q = { do: 'paint', layer, ...(STROKES.includes(kind) ? { phase: 'end' } : { phase: kind === 'bucket' ? 'pour' : 'stuck', part: base, ...at }) }, r = await this.app.engine.ask(q); await this.app.patch(r); this.lay(); const [, word, keys] = base, { image, ...rest } = keys, ops = (r.said.points ?? []).map((points) => ({ do: kind, points, ...rest }));
      if (r.said.at) ops.push({ do: kind, ...(word ? { word } : {}), ...(image ? { image: image.slice(1) } : {}), at: r.said.at, ...rest }); if (!ops.length) return; this.app.edit((s) => { s.paint[layer].ops.push(...ops); }, { quiet: true, done: true }); this.app.soon(700); this.count();
    } catch (x) { this.app.note(x.message, true); }
  }
  cancel() { if (!this.busy) return; this.busy = false; const layer = this.layer_; this.open?.then(() => this.stream.idle).then(() => this.app.engine.ask({ do: 'paint', phase: 'cancel', layer })).then((r) => this.app.patch(r)).then(() => this.lay()).catch(() => {}); }
  send(q) { this.stream.push({ do: 'paint', layer: this.layer_, ...q }).catch((e) => { this.busy = false; this.app.note(e.message, true); }); }
  painted(r) { this.app.patch(r).then(() => this.lay(false, r.said.area)); }
  async take(e) { const p = this.place(e); if (!p) return; const r = await this.app.engine.ask({ do: 'colour', ...(p.uv ? { on: this.on, uv: p.uv[0] } : { ray: p.rays[0] }) }); if (r.said.colour) { this.color = r.said.colour; if (this.sticker.color) this.sticker.color = r.said.colour; this.app.draw(); } }
  tap(e) { if (this.flat || this.busy) return; const h = this.app.stage.hit(e.clientX, e.clientY); if (h && h.name !== this.on) { this.choose(h.name); this.app.note(`Ahora pintas en: ${pieceName(h.name)}`); } }
  used(c) { this.recent = [c, ...this.recent.filter((x) => x !== c)].slice(0, 14); }
  hover(e) {
    this.last = e; if (this.fingers.size > 1 || e.pointerType === 'touch' && !this.busy) { this.out(); return; } const kind = this.now && this.busy ? this.now : this.kind, box = this.app.stage.canvas.getBoundingClientRect(); let r = 0; const s = this.sticker, size = kind === 'sticker' ? (this.flat ? s.share : s.size) : this.flat ? this.share : this.size;
    if ([...STROKES, 'sticker'].includes(kind)) { if (this.flat) r = this.uv(e) ? size * this.scale : 0; else { const h = this.app.stage.hit(e.clientX, e.clientY, this.on); r = h ? size / this.app.stage.grain(h.point) : 0; } }
    this.ring.style.display = r ? 'block' : 'none'; if (!r) return; Object.assign(this.ring.style, { left: `${e.clientX - box.left}px`, top: `${e.clientY - box.top}px`, width: `${Math.max(4, r)}px`, height: `${Math.max(4, r)}px`, borderRadius: kind === 'sticker' ? '4px' : '50%' });
  }
  out() { this.ring.style.display = 'none'; }

  // The flat picture.
  flatten() {
    const box = document.querySelector('#flat'), c = this.plain = el('canvas', { 'data-tool': '1' }); box.append(c); c.addEventListener('wheel', (e) => { e.preventDefault(); this.zoomed(e.deltaY < 0 ? 1.15 : 0.87, e.clientX, e.clientY); }, { passive: false }); let pull = null; const held = this.fingers;
    c.addEventListener('pointerdown', (e) => { if (held.size < 2 && (e.button || this.app.space || !this.uv(e))) { pull = [e.clientX, e.clientY]; c.setPointerCapture(e.pointerId); } }); c.addEventListener('pointermove', (e) => { if (!pull) return; this.pan[0] += e.clientX - pull[0]; this.pan[1] += e.clientY - pull[1]; pull = [e.clientX, e.clientY]; this.redraw(); }); for (const n of ['pointerup', 'pointercancel']) c.addEventListener(n, () => { pull = null; });
    // Two fingers move the sheet and bring it closer; the stage lets go of the stroke of the first by itself.
    document.addEventListener('pointerdown', (e) => { if (e.target !== c || e.pointerType !== 'touch') return; held.set(e.pointerId, [e.clientX, e.clientY]); if (held.size > 1) pull = null; }, true);
    document.addEventListener('pointermove', (e) => {
      if (!held.has(e.pointerId)) return; const two = held.size === 2, middle = () => { const [a, b] = held.values(); return [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2, Math.hypot(a[0] - b[0], a[1] - b[1])]; }, was = two && middle(); held.set(e.pointerId, [e.clientX, e.clientY]);
      if (two) { const now = middle(); this.pan[0] += now[0] - was[0]; this.pan[1] += now[1] - was[1]; this.zoomed(now[2] / Math.max(was[2], 1), now[0], now[1]); }
    }, true); for (const n of ['pointerup', 'pointercancel']) document.addEventListener(n, (e) => held.delete(e.pointerId), true);
  }
  get scale() { return this.sheet.width * this.zoom; }
  fit() { const c = this.plain, b = c.parentElement.getBoundingClientRect(), k = Math.min(devicePixelRatio, 2); if (!b.width) return; c.width = b.width * k; c.height = b.height * k; this.redraw(); }
  zoomed(k, x, y) { const b = this.plain.getBoundingClientRect(), p = [x - b.left, y - b.top], z = Math.min(16, Math.max(0.05, this.zoom * k)), r = z / this.zoom; this.pan = [p[0] - (p[0] - this.pan[0]) * r, p[1] - (p[1] - this.pan[1]) * r]; this.zoom = z; this.redraw(); }
  uv(e) { const b = this.plain.getBoundingClientRect(), u = (e.clientX - b.left - this.pan[0]) / (this.sheet.width * this.zoom), v = (e.clientY - b.top - this.pan[1]) / (this.sheet.height * this.zoom); return u >= 0 && u <= 1 && v >= 0 && v <= 1 ? [near(u, 1e4), near(1 - v, 1e4)] : null; }
  /** Takes over what has changed: a stretch, or all of it. */
  lay(all, area) {
    if (!this.flat || this.app.mode !== 'paint' || !this.on) return; const i = this.app.stage.pixels(this.on); if (!i) return; const { width: w, height: h, data } = i, c = this.sheet, whole = all || !area || c.width !== w || c.height !== h || this.laid !== this.on;
    if (c.width !== w || c.height !== h) { c.width = w; c.height = h; } const g = c.getContext('2d'); if (whole) g.putImageData(new ImageData(new Uint8ClampedArray(data.buffer, data.byteOffset, data.length), w, h), 0, 0); else { const [x0, y0, x1, y1] = area; g.putImageData(new ImageData(new Uint8ClampedArray(data.buffer, data.byteOffset, data.length), w, h), 0, 0, x0, y0, x1 - x0, y1 - y0); }
    if (this.laid !== this.on || whole) this.lines(); if (!this.zoom || this.laid !== this.on) { const b = this.plain.getBoundingClientRect(); this.zoom = Math.min((b.width - 100) / w, (b.height - 130) / h); this.pan = [(b.width - w * this.zoom) / 2, (b.height - h * this.zoom) / 2]; } this.laid = this.on; this.redraw();
  }
  async lines() { const on = this.on, r = await this.app.engine.ask({ do: 'net', on }).catch(() => null); if (!r || on !== this.on) return; const p = floats(r.data, r.said.lines), way = new Path2D(); for (let i = 0; i < p.length; i += 4) { way.moveTo(p[i], p[i + 1]); way.lineTo(p[i + 2], p[i + 3]); } this.web = way; this.redraw(); }
  redraw() {
    const c = this.plain, g = c.getContext('2d'), k = Math.min(devicePixelRatio, 2); g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, c.width, c.height); if (!this.zoom) return; const w = this.sheet.width * this.zoom, h = this.sheet.height * this.zoom; g.setTransform(k, 0, 0, k, this.pan[0] * k, this.pan[1] * k);
    g.fillStyle = '#fff'; g.fillRect(0, 0, w, h); g.fillStyle = '#dfe5f0'; for (let y = 0; y < h; y += 12) for (let x = (y / 12 % 2) * 12; x < w; x += 24) g.fillRect(x, y, Math.min(12, w - x), Math.min(12, h - y));
    g.imageSmoothingEnabled = this.zoom < 2; g.drawImage(this.sheet, 0, 0, w, h); if (this.net && this.web) { g.scale(w, h); g.lineWidth = 0.7 / w; g.strokeStyle = '#2a5fd466'; g.stroke(this.web); }
  }
  count() { const n = document.querySelector('#strokes'); if (n && this.layer) n.textContent = this.said(this.layer); }
  said(l) { const n = l.ops.length; return n ? `${n} ${n === 1 ? 'trazo' : 'trazos'}` : 'Vacía'; }

  // Pictures in and out.
  async bring(whole) {
    const f = await ask('image/png,image/jpeg,image/webp'); if (!f) return; let i; try { i = await createImageBitmap(f); } catch { this.app.note('Ese archivo no es una imagen que se pueda abrir', true); return; } const most = whole ? 1024 : 512, k = Math.min(1, most / Math.max(i.width, i.height)), c = el('canvas', { width: Math.max(1, Math.round(i.width * k)), height: Math.max(1, Math.round(i.height * k)) }); c.getContext('2d').drawImage(i, 0, 0, c.width, c.height);
    const id = `img${Date.now().toString(36)}`; await this.app.asset(id, await base64(await new Promise((y) => c.toBlob(y, 'image/png')))); return id;
  }
  async lay_picture() { const id = await this.bring(true); if (!id) return; this.add(this.on, { name: 'Imagen', ops: [{ do: 'sticker', image: id, at: [0.5, 0.5], size: 1, flat: true }] }); }
  save(net) { const i = this.app.stage.pixels(this.on); if (!i) return; const c = el('canvas', { width: i.width, height: i.height }), g = c.getContext('2d'); if (net) { g.fillStyle = '#fff'; g.fillRect(0, 0, c.width, c.height); if (this.web) { g.scale(c.width, c.height); g.lineWidth = 0.8 / c.width; g.strokeStyle = '#252a37'; g.stroke(this.web); } } else g.putImageData(new ImageData(new Uint8ClampedArray(i.data.buffer, i.data.byteOffset, i.data.length), i.width, i.height), 0, 0); c.toBlob((b) => download(b, `${this.on}${net ? '-guia' : ''}.png`)); }
}

const swatch = (d, c, now, set) => pick('', c === now, () => set(c), { style: `background:${c};width:28px;min-height:26px;padding:0`, title: c });
/** What a sticker looks like, drawn by the page for the list only. */
const thumb = (app, name) => { const box = app.paint.thumbs ??= new Map(); let i = box.get(name); if (!i) { i = el('img', { alt: '' }); box.set(name, i); app.engine.ask({ do: 'stamp', word: name, size: 68 }).then((r) => { const c = el('canvas', { width: 68, height: 68 }); c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(r.data), 68, 68), 0, 0); i.src = c.toDataURL(); }).catch(() => {}); } return i.cloneNode ? i : i; };

export const paintPages = {
  paint(app) {
    const d = app.paint, s = app.stage, l = d.layer, kind = d.kind, there = s.paintable(), stroke = STROKES.includes(kind), set = (k, x) => { d[k] = x; }, blends = Object.fromEntries(Object.entries(BLENDS).filter(([b]) => b !== 'cut' || d.cuts()));
    const change = (k, x, done) => app.edit(() => { d.layer[k] = x; }, { done }), colours = [colour({ label: 'Color', value: d.color, input: (c) => { d.color = c; }, done: () => app.draw() }), el('div', { className: 'picks' }, d.recent.map((c) => swatch(d, c, d.color, (x) => { d.color = x; app.draw(); })))];
    const size = (label, k, share) => d.flat ? slider({ label, low: 0.1, high: k === 'share' ? 30 : 100, step: 0.1, unit: '%', value: share * 100, input: (x) => { if (k === 'share') d.share = x / 100; else d.sticker.share = x / 100; } }) : slider({ label, low: 0.8, high: k === 'share' ? 120 : 400, step: 0.1, unit: ' mm', value: (k === 'share' ? d.size : d.sticker.size) * 1000, input: (x) => { if (k === 'share') d.size = near(x / 1000); else d.sticker.size = near(x / 1000); } });
    const st = d.sticker, tools = kind === 'sticker' ? part('Calcomanía', [link('Usar mi imagen', async () => { const id = await d.bring(); if (id) { st.image = id; app.draw(); } })], st.image ? row(el('img', { src: `data:image/png;base64,${app.doc.assets[st.image]}`, style: 'height:56px;border:1px solid var(--edge);border-radius:5px;background:#fff', alt: 'Tu imagen' }), act('Volver a las figuras', () => { st.image = ''; app.draw(); })) : el('div', { className: 'picks' }, Object.entries(STICKERS).map(([w, t]) => pick(t, st.shape === w, () => { st.shape = w; app.draw(); }, { className: 'shape', title: t, kid: thumb(app, w) }))), size('Tamaño', 'sticker', st.share), slider({ label: 'Giro', low: -180, high: 180, step: 1, unit: '°', value: st.turn, input: (x) => { st.turn = x; } }), slider({ label: 'Opacidad', low: 0.05, high: 1, step: 0.01, value: d.strength, input: (x) => set('strength', x) }), flag({ label: 'Voltear', value: st.flip, input: (x) => { st.flip = x; } }), st.image ? '' : [flag({ label: 'Colores propios', value: Boolean(st.color), input: (x) => { [st.color, st.second] = x ? [d.color, '#ffffff'] : [null, null]; app.draw(); } }), st.color ? [colour({ label: 'Color', value: st.color, input: (c) => { st.color = c; } }), colour({ label: 'Segundo color', value: st.second, input: (c) => { st.second = c; } })] : ''])
      : kind === 'bucket' ? part('Bote de pintura', null, colours, slider({ label: 'Tolerancia', low: 0, high: 1, step: 0.01, value: d.reach, input: (x) => set('reach', x) }), slider({ label: 'Opacidad', low: 0.05, high: 1, step: 0.01, value: d.strength, input: (x) => set('strength', x) }), row(act('Llenar toda la pieza', () => { if (!d.layer) d.add(); app.edit((x) => { x.paint[d.at].ops.push({ do: 'bucket', color: d.color, ...(d.strength < 1 ? { opacity: d.strength } : {}) }); }, { done: true }); app.draw(); }, { ic: 'bucket' })))
        : stroke ? part({ brush: 'Pincel', erase: 'Borrador', blur: 'Difuminar' }[kind], null, kind === 'brush' ? colours : '', size('Tamaño', 'share', d.share), slider({ label: 'Borde suave', low: 0, high: 1, step: 0.01, value: d.soft, input: (x) => set('soft', x) }), slider({ label: 'Opacidad', low: 0.02, high: 1, step: 0.01, value: d.strength, input: (x) => set('strength', x) }), slider({ label: 'Pulso firme', low: 0, high: 0.9, step: 0.05, value: d.calm, input: (x) => set('calm', x) }), flag({ label: 'La presión del lápiz cambia el grosor', value: d.pressure, input: (x) => set('pressure', x) }))
          : part(kind === 'take' ? 'Tomar color' : 'Elegir pieza', null, hint(kind === 'take' ? 'Toca el personaje para usar el color de ese punto.' : 'Toca una parte del personaje para pintar en ella.'), kind === 'take' ? colours : '');
    return [part('Pieza', [mini(s.solo ? 'eye' : 'hidden', s.solo ? 'Ver todo el personaje' : 'Ver solo esta pieza', () => { s.solo = s.solo ? '' : d.on; s.shown(); app.draw(); }, { off: SKIN.includes(d.on) && !s.solo, on: Boolean(s.solo) })], choose('', d.on ? Object.fromEntries(there) : { '': 'Elige una pieza', ...Object.fromEntries(there) }, d.on, (n) => d.choose(n))), tools,
      d.on ? part(`Capas de ${pieceName(d.on).toLowerCase()}`, [act('Nueva', () => d.add(), { ic: 'plus' })], d.own.length ? el('div', { className: 'list' }, d.own.toReversed().map(([x, i]) => el('div', { className: `item${i === d.at ? ' on' : ''}${x.hidden ? ' off' : ''}` }, el('button', { type: 'button', className: 'name', textContent: x.name || 'Sin nombre', onclick: () => { d.at = i; app.draw(); d.fresh(); } }), mini('up', 'Subir', () => d.shift(i, 1)), mini('down', 'Bajar', () => d.shift(i, -1)), mini(x.locked ? 'lock' : 'open', x.locked ? 'Liberar la transparencia' : 'Bloquear la transparencia: solo se pinta sobre lo ya pintado', () => { app.edit(() => { x.locked = !x.locked; }, { done: true }); app.draw(); }, { on: x.locked }), mini(x.hidden ? 'hidden' : 'eye', x.hidden ? 'Mostrar' : 'Ocultar', () => { app.edit(() => { x.hidden = !x.hidden; }, { done: true }); app.draw(); }), mini('trash', 'Eliminar', () => { app.edit((y) => { y.paint.splice(i, 1); }, { done: true }); d.at = d.own.at(-1)?.[1] ?? -1; app.draw(); })))) : hint('Todavía no hay capas. Al dar la primera pincelada se crea una.'),
        l ? [text('Nombre', l.name, (x) => { change('name', x, true); app.draw(); }, { long: 40 }), choose('Fusión', blends, l.blend, (x) => { change('blend', x, true); app.draw(); }), slider({ label: 'Opacidad', low: 0, high: 1, step: 0.01, value: l.opacity, input: (x) => change('opacity', x), done: () => app.commit() }), el('p', { className: 'hint', id: 'strokes', textContent: d.said(l) }), row(act('Duplicar', () => { app.edit((y) => { y.paint.splice(d.at + 1, 0, { ...copy(l), name: `${l.name} copia` }); }, { done: true }); d.at++; app.draw(); }, { ic: 'copy' }), act('Vaciar', () => { app.edit(() => { l.ops = []; }, { done: true }); app.draw(); }, { off: !l.ops.length }))] : '') : '',
      d.on ? part('Imagen de la pieza', null, flag({ label: 'Ver la guía de la malla en plano', value: d.net, input: (x) => { d.net = x; d.redraw(); } }), row(act('Importar imagen como capa', () => d.lay_picture(), { ic: 'load' }), act('Guardar textura', () => d.save(), { ic: 'save' }), act('Guardar guía', async () => { await d.lines(); d.save(true); }, { ic: 'flat' }))) : ''];
  },
};
