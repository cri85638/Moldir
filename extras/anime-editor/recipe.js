// What was chosen, and the recipe it makes: a list of parts for the engine and the same as text.
import { BEACH, FORM, LIGHT, OVER, PARTS, PLACES, SWING, THINGS, TONE, TOON, WHOLE } from './catalog.js';

/** A copy that shares its texts, so that long strokes are kept only once however many steps back there are. */
export const copy = (x) => Array.isArray(x) ? x.map(copy) : x && typeof x === 'object' ? Object.fromEntries(Object.entries(x).map(([k, v]) => [k, copy(v)])) : x;
export const fresh = (base = 'girl') => ({ v: 2, name: '', base, state: {}, bare: false, assets: {}, pose: { turns: {}, faces: {} }, shot: {} });
export const adult = (doc) => MEASURES[doc.base].adult;

/** Who may wear a garment for the beach, and which of its kinds: suits are for grown-ups. */
export function wears(base, word, kind) {
  const [, , who] = BEACH[word] ?? [, , 'nobody'], grown = MEASURES[base].adult, her = ['girl', 'woman'].includes(base);
  if (!({ woman: base === 'woman', grown, her }[who] ?? who === null)) return false;
  if (word === 'trunks' && ['brief', 'boxer', 'jammer'].includes(kind)) return base === 'man';
  return !(word === 'pareo' && kind === 'dress') || grown;
}
/** What a garment for the beach is like until it is changed. */
export const usually = (word, kind) => { const all = MEASURES.all.beach[word]; return all[kind] ?? all[Object.keys(BEACH[word][1] ?? {})[0]] ?? Object.values(all)[0]; };
/** Which measures it has: those the engine takes and that change something. */
export const takes = (o) => { const skirt = ['skirt', 'pleated', 'tiers', 'sarong'].includes(o.kind), u = usually(o.word, o.kind); return u.takes.filter((k) => (['hem', 'flare'].includes(k) ? !(o.word === 'bikini_bottom' && !skirt) && !(o.word === 'trunks' && ['brief', 'boxer', 'jammer'].includes(o.kind)) : k !== 'ink' || !['plain', 'plaid'].includes(o.pattern ?? u.pattern))); };
/** Puts one on; what it cannot be worn with goes. */
export function put(s, o) {
  const b = (s.beach ??= {}), place = BEACH[o.word][3], off = (...all) => all.forEach((p) => delete b[p]), dress = o.word === 'pareo' && o.kind === 'dress';
  b[place] = o;
  if (place === 'suit') { if (b.top?.word !== 'crochet_dress') off('top'); if (WHOLE.includes(o.word)) off('low'); if (b.wrap?.kind === 'dress') off('wrap'); }
  if (place === 'low' && WHOLE.includes(b.suit?.word)) off('suit');
  if (place === 'low' && ['maxi_dress', 'crochet_dress'].includes(b.top?.word)) off('top');
  if (place === 'top') { off('wrap'); if (o.word !== 'crochet_dress') off('suit'); if (o.word === 'maxi_dress') off('low'); }
  if (dress) off('suit', 'top', 'low');
  if (place === 'layer') for (const x of ['jacket', 'cardigan', 'vest']) delete s.over?.[x];
  if (place === 'coat') delete s.over?.coat;
}

/** What only grown-ups wear, or go without. */
export const GROWN = ['none', 'swimsuit'];
/** Only grown-ups take their clothes off, down to a body of one plain colour, smooth as a doll's. */
export function decent(doc) {
  // The face of a child is for the bases that are not grown up.
  if (doc.state.head?.word && !MEASURES[doc.base].head[doc.state.head.word]) { delete doc.state.head.word; delete doc.state.head.much; }
  // Nor does everybody wear everything at the beach.
  for (const [p, o] of Object.entries(doc.state.beach ?? {})) if (!(BEACH[o.word]?.[3] === p) || !wears(doc.base, o.word, o.kind)) delete doc.state.beach[p];
  if (doc.state.beach && !Object.keys(doc.state.beach).length) delete doc.state.beach;
  if (adult(doc)) return doc;
  doc.bare = false; for (const p of ['top', 'bottom']) if (GROWN.includes(doc.state[p]?.word)) delete doc.state[p]; delete doc.state.tan_lines;
  return doc;
}
/** Brings what earlier editors saved to the present form. */
export function moved(old) {
  const doc = Object.assign(fresh(), copy(old)); if (!(doc.base in MEASURES) || doc.base === 'all') doc.base = 'girl'; doc.v = 2;
  const s = doc.state ??= {};
  // The colour of the eyes has had a part of its own since the third editor, and the stylized face is gone.
  if (s.eyes?.color) { (s.iris ??= {}).color ??= s.eyes.color; delete s.eyes.color; }
  for (const k of ['sleek', 'forward', 'maxilla']) delete s.head?.[k];
  if (s.extras) { for (const [k, on] of Object.entries(s.extras)) if (on) (s.worn ??= {})[k] ??= {}; delete s.extras; }
  // Words of other editors, or of none, are left out.
  for (const [p, rows] of Object.entries(PARTS)) if (s[p]?.word !== undefined && !rows.some(([k, , list]) => k === 'word' && s[p].word in list)) delete s[p].word;
  for (const [k, list] of [['worn', THINGS], ['over', OVER]]) for (const w of Object.keys(s[k] ?? {})) if (!(w in list)) delete s[k][w];
  doc.assets ??= {}; doc.pose = { turns: {}, faces: {}, ...doc.pose }; doc.shot ??= {};
  return decent(doc);
}

const garment = (p, w) => w === 'none' ? `no_${p}` : w;
const SUIT = ['neck', 'back', 'straps', 'legs', 'window', 'window_width', 'window_height', 'window_drop', 'seam'];
const SKIRTED = ['tunic', 'gown', 'tabard', 'kimono'];
/** Measures that do nothing for these words: they are not offered there. handoff/tools/taller/sirven.mjs asks the engine for them. */
const words = (t) => t.split(' '), TIED = words('temple_braids ram_horns long_braids crespine coazzone loop_braids'), CUT = words('bare tonsure bowl norman'), ROUND = words('buns crown temples horns nets bun loops');
const IDLE = {
  lashes: { band: ['natural'], wing: ['natural'], lower: ['natural'], long: words('natural wing liner line hook') },
  brows: { slit: words('natural soft straight flat arched high angled round thin thick bushy sharp fierce stern gentle worried long short tapered'), peak: words('flat dot slash'), corner: words('flat dot slash') },
  hair: { part: words('hime page'), layers: words('undercut slick shieldmaiden').concat(CUT), curl: words('undercut bare viking').concat(TIED), blunt: words('slick bare shieldmaiden viking suebian').concat(TIED), wave: words('bare viking').concat(TIED), curls: words('bare viking suebian').concat(TIED), ahoge: CUT, spiky: ['viking'] },
  tails: { length: ['none'], width: words('none crown'), y: words('none crown loops'), braided: ['none', ...ROUND], wrapped: ['none', ...ROUND], knotted: ['none', ...ROUND] },
  bangs: { length: ['none'], width: ['none'], sweep: ['none'] },
  top: { trim: words('shirt top dress') }, bottom: { flare: ['shorts'] },
};
/** How far a measure goes for what is worn, or null where it has none. */
export function room(v, p, k) {
  const w = v[p]?.word; if (IDLE[p]?.[k]?.includes(w ?? (p === 'brows' ? 'natural' : ''))) return null;
  // Hair that is tied up, cut short or without a fringe has nothing of some measures.
  const style = v.hair?.word, up = !['none', 'half_up'].includes(v.tails?.word);
  if (p === 'hair') { if (k === 'layers' && up) return null; if (k === 'part' && v.bangs.word === 'none') return null; if (k === 'metal' && !v.hair.fillet && v.tails.word !== 'nets') return null; if (k === 'pearls' && v.braids.word !== 'thin') return null; }
  if (p === 'sidelocks' && (['undercut', 'slick', 'shieldmaiden', 'viking', ...CUT].includes(style) || (k === 'width' && !(v.sidelocks.length > 0)))) return null;
  if (p === 'hairback' && k === 'width' && (up || CUT.includes(style))) return null;
  if (p === 'braids' && k === 'width' && w === 'none' && v.tails.word !== 'crown') return null;
  if (p === 'top') {
    const plain = ['top', 'dress'].includes(w), old = ['tunic', 'gown', 'tabard'].includes(w);
    if (w === 'none') return k === 'word' ? undefined : null;
    if (SUIT.includes(k)) return w === 'swimsuit' && (v.top.window || !/^window_/.test(k)) ? undefined : null; if (w === 'swimsuit') return ['word', 'color', 'trim'].includes(k) ? undefined : null;
    if (k === 'neckline') return plain ? undefined : null; if (k === 'bare') return plain || ['shirt', 'tshirt'].includes(w) ? undefined : null; if (['flare', 'pleats'].includes(k)) return w === 'dress' ? undefined : null;
    if (['pattern', 'ink'].includes(k)) return old || (k === 'ink' && v.top.pattern === 'plain') ? null : undefined; if (k === 'puff') return old || v.top.bare ? null : undefined; if (k === 'sleeves' && v.top.bare) return null;
    if (k === 'hem') return w === 'dress' ? [0.04, 0.51] : SKIRTED.includes(w) ? [0.03, 0.55] : [0.58, 0.74];
  }
  if (p === 'bottom') {
    if (['none', 'hose', 'wrap'].includes(w)) return k === 'word' || (['color', 'fabric'].includes(k) && w === 'hose') ? undefined : null;
    if (k === 'pleats') return w === 'skirt' ? undefined : null; if (k === 'hem' && w === 'pants') return null; if (k === 'ink' && ['plain', 'plaid'].includes(v.bottom.pattern)) return null;
  }
  if (p === 'shoes') { if (k === 'height') return w === 'boots' ? undefined : null; if (k === 'trim') return ['sandals', 'rubber_boots'].includes(w) || (w === 'boots' && v.shoes.height === 'knee') ? undefined : null; if (k === 'color' && w === 'barefoot') return null; }
  if (p === 'neckwear') { if (k === 'size' && w !== 'bow') return null; if (k === 'color' && w === 'none') return null; }
  if (p === 'tan_lines' && k === 'color' && w === 'none') return null;
  if (p === 'tails') { if (['back', 'mirror'].includes(k) && w !== 'side') return null; if (k === 'tie' && ['none', 'crown'].includes(w)) return null; }
  if (p === 'mouth' && k === 'full' && v.mouth.lips === 'none') return null;
  return undefined;
}
/** Skin that saw no sun, as the engine has it when no colour is asked for. */
const pale = (skin) => `#${[1, 0.95, 0.88].map((l, i) => Math.round(255 * (0.38 * parseInt(skin.slice(1 + 2 * i, 3 + 2 * i), 16) / 255 + 0.62 * l)).toString(16).padStart(2, '0')).join('')}`;
/** The measures in force: base, then shape of the eyes, style and garments, then single changes. */
export function values(doc) {
  const m = MEASURES[doc.base], v = copy(m.start), s = doc.state; v.limits = copy(m.limits); v.top.bare = false; v.top.flare = 1; v.top.pleats = false;
  // Shape before lashes, which a shape brings along.
  for (const p of ['body', 'head', 'hair', 'eyes', 'lashes', 'iris', 'brows']) for (const [part, keys] of Object.entries(m[p]?.[s[p]?.word] ?? {})) if (part === 'limits') Object.assign(v.limits, copy(keys)); else Object.assign(v[part], keys);
  for (const p of ['top', 'bottom', 'shoes']) {
    const w = s[p]?.word; if (!w || w === v[p].word) continue;
    const g = m.wear[w === 'barefoot' ? w : garment(p, w)]; if (!g) continue; Object.assign(v[p], g[p], { word: w });
    if (p === 'top') { Object.assign(v.neckwear, g.neckwear); if (['tunic', 'gown', 'kimono', 'dress', 'swimsuit'].includes(w)) for (const q of ['bottom', 'socks', 'shoes']) Object.assign(v[q], g[q]); if (w === 'dress') v.top.hem = 0.4; }
  }
  if (v.shoes.word === 'none') v.shoes.word = 'barefoot';
  for (const [p, keys] of Object.entries(s)) if (v[p] && !Array.isArray(keys)) Object.assign(v[p], keys);
  if (!s.tan_lines?.color) v.tan_lines.color = pale(v.body.skin);
  return v;
}

const only = (keys, ok) => Object.fromEntries(Object.entries(keys).filter(([k, v]) => ok.includes(k) && v !== undefined));
const set = (keys) => Object.fromEntries(Object.entries(keys).filter(([, v]) => v !== undefined && v !== null && v !== ''));
/** Text for one measure of a stroke, a lock and the like: never more digits than count. */
const near = (x) => typeof x === 'number' ? +x.toFixed(5) : typeof x === 'string' ? x.replaceAll('"', "'").replaceAll('\\', '/') : x;

/** The recipe as [name, word, measures], in the order the engine takes them. */
export function calls(doc, lifted) {
  const { state: s } = doc, v = values(doc), out = [], put = (kind, word, keys = {}) => out.push([kind, word || null, Object.fromEntries(Object.entries(set(keys)).map(([k, x]) => [k, near(x)]))]);
  // Hair first: its colour also tints brows and lashes, which may have their own.
  for (const p of ['body', 'tan_lines', 'head', 'nose', 'mouth', 'hair', 'bangs', 'sidelocks', 'hairback', 'tails', 'braids', 'eyes', 'lashes', 'iris', 'brows']) {
    const { word, ...keys } = s[p] ?? {}; if (word || Object.keys(keys).length) put(p, word, keys);
  }
  for (const m of s.marks ?? []) put('mark', m.word, only(m, ['x', 'y', 'size', 'turn', 'color', 'both']));
  const l = s.locks ?? {};
  if (l.own === false) put('hair', null, { own: false });
  for (const d of s.dye ?? []) put('dye', null, d);
  for (const [i, t] of (l.strands ?? []).entries()) if (!t.off && !lifted?.has(i)) put('strand', 'free', only(t, ['points', ...FORM.map((f) => f[0]), 'follow']));
  for (const { word, off, ...keys } of l.groups ?? []) if (!off) put('strands', word, keys);
  for (const [zone, keys] of Object.entries(l.swing ?? {})) if (Object.keys(keys).length) put('swing', zone, only(keys, SWING.map((r) => r[0])));
  for (const p of ['top', 'bottom', 'shoes', 'neckwear']) {
    const { word, ...own } = s[p] ?? {}; if (!word && !Object.keys(own).length) continue;
    const w = word ?? v[p].word, keys = Object.fromEntries(Object.entries(own).filter(([k]) => room(v, p, k) !== null));
    if (w === 'none' || w === 'barefoot') { put('wear', p === 'neckwear' ? 'no_neckwear' : w === 'barefoot' ? w : garment(p, w)); continue; }
    if (p === 'bottom' && w === 'wrap') continue;
    if (p === 'top') { if (keys.bare) keys.sleeves = 'none'; delete keys.bare; if (w === 'swimsuit') { if ('window' in keys) keys.pattern = keys.window ? 'window' : 'plain'; delete keys.window; } }
    put('wear', w, keys);
  }
  if (Object.keys(s.socks ?? {}).length) put('wear', 'socks', s.socks);
  for (const p of Object.keys(PLACES)) { const o = s.beach?.[p]; if (o) put('wear', o.word, only(o, ['kind', ...takes(o)])); }
  for (const [w, keys] of Object.entries(s.over ?? {})) put('wear', w, w === 'belt' ? only(keys, ['color']) : keys);
  for (const t of s.trims ?? []) put('wear', t.word, only(t, ['at', 'color', 'size']));
  for (const [w, k] of Object.entries(s.worn ?? {})) {
    if (!THINGS[w]) continue; const [, kinds, second, more] = THINGS[w], old = ['glasses', 'hair_bow', 'cat_ears'].includes(w);
    put('wear', w, only(k, [...(kinds ? ['kind'] : []), ...(w === 'cat_ears' ? [] : ['color']), ...(second ? ['trim'] : []), 'size', ...(['side', 'brow'].includes(more) ? ['at'] : more === 'height' ? ['height'] : []), ...(w === 'gloves' ? [] : ['move', 'turn', 'bone'])].filter((x) => !(old && x === 'kind'))));
  }
  if (doc.bare && adult(doc)) for (const w of ['no_top', 'no_bottom', 'barefoot']) put('wear', w);
  for (const p of s.props ?? []) if (!p.off) put('prop', p.bone, only(p, ['file', 'at', 'turn', 'size']));
  for (const [on, k] of Object.entries(s.tones ?? {})) if (Object.keys(k).length) put('tone', on, only(k, TONE.map((r) => r[0])));
  const names = new Set();
  for (const p of s.paint ?? []) {
    // A name said twice would be the same layer.
    const name = p.name && !names.has(p.on + p.name) ? p.name.replaceAll('"', "'") : ''; names.add(p.on + p.name);
    put('layer', p.on, { name, ...(p.blend && p.blend !== 'normal' ? { blend: p.blend } : {}), ...(p.opacity < 1 ? { opacity: p.opacity } : {}), ...(p.locked ? { locked: true } : {}), ...(p.hidden ? { hidden: true } : {}) });
    for (const { do: kind, word, image, ...keys } of p.ops) put(kind, word, image ? { ...keys, image: doc.assets[image] } : keys);
  }
  for (const [on, k] of Object.entries(s.toon ?? {})) if (Object.keys(k).length) put('toon', on, only(k, TOON.map((r) => r[0])));
  for (const [n, k] of Object.entries(s.faces ?? {})) put('expression', n, k);
  if (Object.keys(s.file ?? {}).length) put('file', null, s.file);
  return out;
}

const lit = (x) => typeof x === 'string' ? `"${near(x)}"` : Array.isArray(x) ? `(${x.map(lit).join(', ')})` : typeof x === 'number' ? String(+x.toFixed(5)) : String(x);
/** The studio as the language has it. A picture behind the figure, the wind and the frame stay on the page. */
export function studio({ behind, a, b, light = {}, glow = {}, lens }) {
  const out = {}, l = { ...LIGHT, ...light }; if (behind === 'clear') out.background = 'clear'; if (behind === 'plain') out.background = a; if (behind === 'two') out.background = `${a} ${b}`;
  if (l.side !== LIGHT.side || l.high !== LIGHT.high) out.light = [l.side, l.high]; if (l.color !== LIGHT.color) out.light_color = l.color; for (const k of ['strength', 'fill']) if (l[k] !== 1) out[k] = l[k];
  if (glow.strength) Object.assign(out, { bloom: glow.strength, bloom_from: glow.from }); if (lens && lens !== 22) out.lens = lens; return out;
}
/** The recipe in Sculta's language, with the pose and the studio if they are asked for. */
export function recipe(doc, { pose = false, turned = [] } = {}) {
  const say = ([kind, word, keys]) => kind === 'prop' ? `prop(${lit(word)}, load(${lit(keys.file)})${Object.entries(keys).filter(([k]) => k !== 'file').map(([k, v]) => `, ${k}=${lit(v)}`).join('')})` : `${kind}(${[...(word ? [lit(word)] : []), ...Object.entries(keys).map(([k, v]) => `${k}=${lit(v)}`)].join(', ')})`;
  const parts = calls(doc).map(say); let end = '';
  if (pose) { const p = studio(doc.shot ?? {}); if (Object.keys(p).length) parts.push(say(['photo', null, p])); for (const [bone, [x, y, z]] of turned) parts.push(`joint(${lit(bone)}, x=${lit(x)}, y=${lit(y)}, z=${lit(z)})`); const f = Object.entries(doc.pose.faces).filter(([, k]) => k > 0.01).map(([n, k]) => k < 0.99 ? `${n}:${+k.toFixed(2)}` : n).join(' '); end = `, pose="t"${f ? `, face="${f}"` : ''}`; }
  return `personaje = character("${doc.base}", [${parts.length ? `\n  ${parts.join(',\n  ')}\n` : ''}]${end})`;
}
