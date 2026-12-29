// The page of clothes for the beach: whole outfits, bikinis put together, and every garment with its kinds and measures.
import { BEACH, BIKINIS, FABRICS, OUTFITS, PATTERNS, PLACES } from './catalog.js';
import { copy, put, takes, usually, wears } from './recipe.js';
import { el, hint, link, measure, mini, part, pick, picks } from './ui.js';

const ROWS = { color: ['color', 'Color'], trim: ['trim', 'Detalles'], fabric: ['fabric', 'Tela', FABRICS], pattern: ['pattern', 'Estampado', PATTERNS], ink: ['ink', 'Color del estampado'], fit: ['fit', 'Holgura', 0.7, 1.6, 0.02], flare: ['flare', 'Vuelo', 0.4, 2, 0.02] };
/** How high the hem may stand, by what it is the hem of. */
const HEMS = { bikini_bottom: [0.42, 0.53], trunks: [0.3, 0.51], shorts: [0.36, 0.51], pants: [0.04, 0.3], tank: [0.55, 0.7], maxi_dress: [0.04, 0.4], crochet_dress: [0.2, 0.51], pareo: [0.06, 0.44], camp_shirt: [0.52, 0.72], beach_shirt: [0.52, 0.72], life_vest: [0.6, 0.72] };
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

export const beachPages = {
  beach(app) {
    const { base } = app.doc, on = app.state.beach ?? {}, there = (place) => Object.entries(BEACH).filter(([w, b]) => b[3] === place && wears(base, w)), now = (f) => { app.edit(f, { done: true }); app.draw(); };
    const ready = Object.entries(OUTFITS).filter(([, [b]]) => b === base), dress = ([, all]) => now((s) => { for (const p of ['top', 'bottom', 'socks', 'neckwear', 'over', 'trims', 'beach']) delete s[p]; Object.assign(s, copy(all)); });
    return [
      part('Conjuntos listos', null, el('div', { className: 'picks' }, ready.map(([t, o]) => pick(t, same(on, o[1].beach), () => dress(o)))), hint('De un toque; luego cambias lo que quieras.')),
      base === 'woman' ? part('Bikinis ya armados', null, el('div', { className: 'picks' }, Object.entries(BIKINIS).map(([t, b]) => pick(t, same(on.suit, b.suit) && same(on.low, b.low), () => now((s) => { const c = copy(b); for (const p of ['top', 'wrap']) delete s.beach?.[p]; put(s, c.suit); put(s, c.low); }))))) : '',
      part('Prenda por prenda', Object.keys(on).length ? [link('Quitar todo', () => now((s) => { delete s.beach; }))] : null,
        Object.entries(PLACES).map(([p, t]) => { const all = there(p); return all.length ? picks(t, { '': 'Nada', ...Object.fromEntries(all.map(([w, b]) => [w, b[0]])) }, on[p]?.word ?? '', (w) => now((s) => { if (w) put(s, { word: w, ...(BEACH[w][1] ? { kind: Object.keys(BEACH[w][1])[0] } : {}) }); else { delete s.beach?.[p]; if (s.beach && !Object.keys(s.beach).length) delete s.beach; } })) : ''; }),
        hint(MEASURES[base].adult ? 'Lo que se pone aquí va en lugar de lo que llevaba arriba o abajo. El calzado, los sombreros y los accesorios de playa están en sus páginas.' : 'Va con la ropa que ya lleva. El calzado, los sombreros y los accesorios de playa están en sus páginas.')),
      Object.keys(PLACES).filter((p) => on[p]).map((p) => {
        const o = on[p], [t, kinds] = BEACH[o.word], u = usually(o.word, o.kind), set = (k, x) => app.edit((s) => { if (x === undefined || x === null) delete s.beach[p][k]; else s.beach[p][k] = x; });
        const row = (k) => { const r = k === 'hem' ? ['hem', 'Borde', ...(HEMS[o.word] ?? [0.12, 0.5]), 0.005] : ROWS[k]; return measure(r, { value: o[k] ?? u[k] ?? (k === 'ink' ? '#ffffff' : undefined), own: k in o, input: (x) => set(k, x), done: () => { app.commit(); if (k === 'pattern') app.draw(); }, reset: () => { set(k); app.commit(); app.draw(); } }); };
        const free = kinds && Object.fromEntries(Object.entries(kinds).filter(([k]) => wears(base, o.word, k)));
        return part(p === 'low' && o.word === 'bikini_bottom' ? 'Bikini, abajo' : p === 'suit' && o.word === 'bikini_top' ? 'Bikini, arriba' : t, [mini('trash', 'Quitar', () => now((s) => { delete s.beach[p]; if (!Object.keys(s.beach).length) delete s.beach; }))],
          free && Object.keys(free).length > 1 ? picks('Modelo', free, o.kind, (k) => now((s) => put(s, { word: o.word, kind: k, ...Object.fromEntries(Object.entries(o).filter(([x]) => ['color', 'trim', 'pattern', 'ink', 'fabric'].includes(x))) }))) : '', ['color', 'trim', 'pattern', 'ink', 'fabric', 'hem', 'flare', 'fit'].filter((k) => takes(o).includes(k)).map(row));
      })];
  },
};
