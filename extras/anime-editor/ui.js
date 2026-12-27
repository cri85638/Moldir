// The controls of the page.
export const $ = (q) => document.querySelector(q);
export const el = (tag, props = {}, ...kids) => { const e = document.createElement(tag); for (const [k, v] of Object.entries(props)) if (v !== undefined) { if (k === 'style') e.style.cssText = v; else if (k in e && k !== 'list') e[k] = v; else e.setAttribute(k, v); } e.append(...kids.flat(9).filter((k) => k !== null && k !== undefined && k !== false && k !== '')); return e; };

const LINES = {
  face: 'M5 11a7 7 0 0 1 14 0v2a7 7 0 0 1-14 0zM5 11.5c4 0 6-2 7-5 1 3 3 5 7 5M9.500 14v1M14.500 14v1M10.800 17.300h2.400',
  hair: 'M12 3C7 3 5 7 5 12c0 4-.8 6-2 8.500 3 0 5-1.200 6-3.500M12 3c5 0 7 4 7 9 0 4 .8 6 2 8.500-3 0-5-1.200-6-3.500M12 3c0 5-2 8-5 10M12 3c.8 4 3 7 6 8',
  body: 'M12 3a2.200 2.200 0 1 0 0 4.400A2.200 2.200 0 0 0 12 3zM8 21l1.500-7L7 10.500c-.4-1 .5-1.500 1.500-1.500h7c1 0 1.900.5 1.500 1.500L14.500 14l1.500 7M12 15.500V21',
  cloth: 'M8.500 4L3.500 6.800l1.700 4L8 9.800V20h8V9.800l2.800 1 1.700-4L15.500 4c-.6 1.500-2 2.300-3.500 2.300S9.100 5.500 8.500 4z',
  hat: 'M3 16.800c2 2 5 2.700 9 2.700s7-.7 9-2.700c-1.500-1-3-1.300-4-1.500L15.500 6c-1-1.200-6-1.200-7 0L7 15.300c-1 .2-2.500.5-4 1.500zM7.400 13c3 1 6.200 1 9.200 0',
  shade: 'M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16zM14 4.300c-4.500 4-4.500 11.400 0 15.400M17 7.500h1.500M15.500 11h4.300M15.700 14.500h3.700',
  brush: 'M4 20c3 .5 6-.5 6-3.500 0-1.500-1.200-2.500-2.500-2.500C5 14 5.500 17.500 4 20zM9.300 14.500L18.700 4.700c.9-.8 2.200.4 1.400 1.300L11 16.300',
  camera: 'M4 8h3l1.500-2.500h7L17 8h3v11H4zM12 10a3.300 3.300 0 1 0 0 6.600 3.300 3.300 0 0 0 0-6.600z',
  folder: 'M3.500 6.500h6l2 2.500h9v10h-17z',
  undo: 'M8 5L4 9l4 4M4 9h10a5.500 5.500 0 0 1 0 11h-3', redo: 'M16 5l4 4-4 4M20 9H10a5.500 5.500 0 0 0 0 11h3',
  select: 'M6 3.500l12.500 9.300-5.700.9L10 19.500z',
  retouch: 'M3.500 17c4-11 8 2 16-9M15.500 7l4.200.8-.6 4.200',
  points: 'M6.500 16.500C8.500 10 14 13 17.500 6.500M5 16.200a1.900 1.900 0 1 0 0 3.800 1.900 1.900 0 0 0 0-3.800zM19 3.200A1.900 1.900 0 1 0 19 7a1.900 1.900 0 0 0 0-3.800zM12 9.700a1.900 1.900 0 1 0 0 3.800 1.900 1.900 0 0 0 0-3.800z',
  move: 'M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3',
  turn: 'M20 12a8 8 0 1 1-2.500-5.800M20.500 3v4.500H16', size: 'M4 20L20 4M13 4h7v7M11 20H4v-7',
  erase: 'M8.800 19.500l-4.600-4.600L14 5l6 6-8.500 8.500zM8.500 10.500l6 6M8.800 19.500H20',
  bucket: 'M4.500 12L12 4.500l7 7-6.800 6.800a1.500 1.500 0 0 1-2.100 0zM12 4.500L9.800 2.300M4.500 12h14M20.500 15.500c-1 1.400-1.400 2.100-1.400 2.900a1.400 1.400 0 0 0 2.800 0c0-.8-.4-1.500-1.400-2.900z',
  blur: 'M12 3.500C8 8.500 6.500 11 6.500 14a5.500 5.500 0 0 0 11 0c0-3-1.500-5.500-5.500-10.500zM9.500 14.500A2.700 2.700 0 0 0 12 17',
  sticker: 'M4 4h16v10l-6 6H4zM20 14h-6v6M10.500 7.500l1 2.200 2.400.3-1.800 1.600.5 2.400-2.100-1.200L8.400 14l.5-2.400L7.100 10l2.400-.3z',
  pick: 'M12.500 7.500l4 4-8 8H5V16zM14.300 5.700c1.300-1.500 3.200-1.600 4-.8.9.8.8 2.700-.7 4M11 6l7 7',
  orbit: 'M12 5.500c5 0 9 2.900 9 6.500 0 2.300-1.700 4.300-4.200 5.500M12 5.500c-5 0-9 2.900-9 6.500 0 3.300 3.300 6 7.700 6.400M8.500 15.800l2.700 2.600-2.700 2.600',
  mirror: 'M12 3v18M9 7L3.500 17H9zM15 7l5.500 10H15z',
  eye: 'M2.500 12C5 7.500 8.500 5.500 12 5.500s7 2 9.500 6.500c-2.500 4.500-6 6.500-9.500 6.500S5 16.500 2.500 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z',
  hidden: 'M3.500 3.500l17 17M6 7.300C4.600 8.600 3.400 10.300 2.500 12c2.500 4.500 6 6.500 9.500 6.500 1.500 0 3-.4 4.400-1.100M10 5.700c.7-.1 1.300-.2 2-.2 3.500 0 7 2 9.500 6.500-.6 1-1.200 1.900-1.900 2.700',
  lock: 'M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 7 0v3', open: 'M6 11h12v9H6zM8.500 11V7.500a3.500 3.500 0 0 1 6.800-1',
  trash: 'M5 7h14M9.500 7V4.500h5V7M7 7l1 13h8l1-13M10.500 10.500v6M13.500 10.500v6', copy: 'M8 8h11v12H8zM5 16V4h11',
  up: 'M6 15l6-6 6 6', down: 'M6 9l6 6 6-6', plus: 'M12 5v14M5 12h14', close: 'M6 6l12 12M18 6L6 18',
  play: 'M8 5l11 7-11 7z', stop: 'M7 7h10v10H7z', rec: 'M12 7a5 5 0 1 0 0 10 5 5 0 0 0 0-10z',
  save: 'M12 4v11M7.500 11l4.500 4.500 4.500-4.500M5 20h14', load: 'M12 15.500V4.500M7.500 9L12 4.500 16.500 9M5 20h14',
  guide: 'M12 3.500a8.500 8.500 0 1 0 0 17 8.500 8.500 0 0 0 0-17zM3.500 12h17M12 3.500c-4.500 4-4.500 13 0 17M12 3.500c4.500 4 4.500 13 0 17',
  flat: 'M4 4h16v16H4zM4 12h16M12 4v16M4 4l16 16', shake: 'M7 8l-3 4 3 4M17 8l3 4-3 4M10 6v12M14 6v12',
};
export const icon = (name) => { const s = document.createElementNS('http://www.w3.org/2000/svg', 'svg'), p = document.createElementNS('http://www.w3.org/2000/svg', 'path'); s.setAttribute('viewBox', '0 0 24 24'); s.setAttribute('class', 'i'); s.setAttribute('aria-hidden', 'true'); p.setAttribute('d', LINES[name] ?? LINES.plus); s.append(p); return s; };

export const part = (title, acts, ...kids) => el('section', { className: 'part' }, title || acts?.length ? el('div', { className: 'title' }, el('h3', { textContent: title ?? '' }), acts?.length ? el('div', { className: 'acts' }, acts) : '') : '', kids);
export const hint = (t) => el('p', { className: 'hint', textContent: t });
export const link = (t, onclick) => el('button', { type: 'button', className: 'link', textContent: t, onclick });
export const act = (t, onclick, { ic, main, bad, wide, off, title } = {}) => el('button', { type: 'button', className: `act${main ? ' main' : ''}${bad ? ' bad' : ''}${wide ? ' wide' : ''}`, disabled: Boolean(off), title, onclick }, ic ? icon(ic) : '', t);
export const mini = (ic, title, onclick, { on, off } = {}) => el('button', { type: 'button', className: `mini${on ? ' on' : ''}`, title, 'aria-label': title, disabled: Boolean(off), onclick: (e) => { e.stopPropagation(); onclick(e); } }, icon(ic));
export const tool = (ic, title, onclick, { on, off, word, rec } = {}) => el('button', { type: 'button', className: `tool${on ? ' on' : ''}${rec ? ' rec' : ''}`, title, 'aria-label': title, 'aria-pressed': on === undefined ? undefined : String(Boolean(on)), disabled: Boolean(off), onclick }, ic ? icon(ic) : '', word ? el('span', { className: 'word', textContent: word }) : '');
export const row = (...kids) => el('div', { className: 'acts-row' }, kids);

const digits = (step) => step >= 1 ? 0 : step >= 0.1 ? 1 : step >= 0.01 ? 2 : 3;
/** A number: drag, or a tap on the value to go back to the usual one. */
export function slider({ label, low, high, step, value, own, unit = '', input, done, reset }) {
  const say = (x) => (+x).toFixed(digits(step)) + unit, out = el('output', { textContent: say(value), className: own ? 'own' : '', title: reset ? 'Volver al valor inicial' : undefined });
  const fill = (r) => r.style.setProperty('--at', `${100 * (Math.min(high, Math.max(low, r.value)) - low) / (high - low || 1)}%`);
  const r = el('input', { type: 'range', min: low, max: high, step, 'aria-label': label, oninput: () => { out.textContent = say(r.value); out.className = 'own'; fill(r); input(+r.value); }, onchange: () => done?.(+r.value) }); r.value = value; fill(r);
  if (reset) out.onclick = (e) => { e.preventDefault(); reset(); };
  return el('label', { className: 'row' }, el('span', { className: 'what', textContent: label }), r, out);
}
/** A colour, called out from its word. */
export function colour({ label, value, input, done, reset, clear }) {
  const ok = (t) => /^#[0-9a-f]{6}$/i.test(t), box = el('input', { type: 'color', value: ok(value) ? value : '#ffffff', 'aria-label': label });
  const hex = el('input', { className: 'hex', value: box.value, maxLength: 7, spellcheck: false, 'aria-label': `${label}, código` });
  box.oninput = () => { hex.value = box.value; input(box.value); }; box.onchange = () => done?.(box.value);
  hex.onchange = () => { const t = hex.value.startsWith('#') ? hex.value : `#${hex.value}`; if (ok(t)) { box.value = hex.value = t.toLowerCase(); input(box.value); done?.(box.value); } else hex.value = box.value; };
  return el('div', { className: 'row call' }, el('span', { className: 'what', textContent: label }), el('span', { className: 'lead' }), el('span', { className: 'chip' }, reset ? mini('undo', 'Volver al color inicial', reset) : '', clear ? mini('close', 'Quitar', clear) : '', hex, box));
}
export const flag = ({ label, value, input }) => el('label', { className: 'flag' }, el('span', { className: 'what', textContent: label }), el('input', { type: 'checkbox', role: 'switch', checked: Boolean(value), onchange: (e) => input(e.target.checked) }));
export const pick = (t, on, onclick, more = {}) => el('button', { type: 'button', className: `pick${on ? ' on' : ''}${more.className ? ` ${more.className}` : ''}`, title: more.title, style: more.style, 'aria-pressed': String(Boolean(on)), onclick }, more.kid ?? t);
export const picks = (label, options, value, input, look) => el('div', { className: 'row wide' }, label ? el('span', { className: 'what', textContent: label }) : '', el('div', { className: 'picks' }, Object.entries(options).map(([k, t]) => pick(t, String(value) === k, () => input(k), look?.(k)))));
export const choose = (label, options, value, input) => el('label', { className: `row ${label ? 'two' : 'wide'}` }, label ? el('span', { className: 'what', textContent: label }) : '', el('select', { className: 'field', 'aria-label': label || undefined, onchange: (e) => input(e.target.value) }, Object.entries(options).map(([k, t]) => el('option', { value: k, textContent: t, selected: k === String(value) }))));
export const text = (label, value, input, { long = 200, hold } = {}) => el('label', { className: 'row two' }, el('span', { className: 'what', textContent: label }), el('input', { className: 'field', value: value ?? '', maxLength: long, placeholder: hold ?? '', onchange: (e) => input(e.target.value.trim()) }));
export const more = (t, open, ...kids) => { const d = el('details', { className: 'more', open }, el('summary', { textContent: t }), kids); return d; };

/** One row of a table of measures: a number, a colour, a switch or a choice. */
export function measure([key, label, low, high, step], { value, own, room, input, done, reset }) {
  if (room === null) return '';
  if (Array.isArray(room)) [low, high] = room;
  if (low === 'flag') return flag({ label, value, input: (x) => { input(x); done?.(x); } });
  if (low === 'maybe') return value === undefined || value === null || value === 'none' ? flag({ label, value: false, input: () => { input(high); done?.(high); } }) : colour({ label, value, input, done, clear: () => { input(null); done?.(null); } });
  if (low === undefined) return colour({ label, value, input, done, reset: own ? reset : undefined });
  if (typeof low === 'object') return picks(label, low, value ?? '', (k) => { input(k); done?.(k); });
  return slider({ label, low, high, step, value: value ?? low, own, input, done, reset });
}
/** A menu that opens over the stage. */
export function menu(face, fill, { up } = {}) {
  const box = el('div', { className: `menu${up ? ' up' : ''}` }), shut = () => { box.querySelector('.drop')?.remove(); document.removeEventListener('pointerdown', out, true); box.parentElement?.classList.remove('open'); }, out = (e) => { if (!box.contains(e.target)) shut(); };
  face.setAttribute('aria-haspopup', 'true');
  face.addEventListener('click', () => { if (box.querySelector('.drop')) { shut(); return; } const d = el('div', { className: 'drop' }); fill(d, shut); box.append(d); box.parentElement?.classList.add('open'); const r = d.getBoundingClientRect(); if (r.right > innerWidth - 8) d.style.left = `${innerWidth - 8 - r.right}px`; document.addEventListener('pointerdown', out, true); });
  box.append(face); box.shut = shut; return box;
}
export const download = (data, name, type = 'application/octet-stream') => { const a = el('a', { href: URL.createObjectURL(data instanceof Blob ? data : new Blob([data], { type })), download: name }); document.body.append(a); a.click(); a.remove(); setTimeout(() => URL.revokeObjectURL(a.href), 4000); };
export const ask = (accept) => new Promise((yes) => { const i = el('input', { type: 'file', accept, onchange: () => yes(i.files[0] ?? null) }); i.oncancel = () => yes(null); i.click(); });
/** The bytes of a file as text. */
export const base64 = async (blob) => { const b = new Uint8Array(await blob.arrayBuffer()); let s = ''; for (let i = 0; i < b.length; i += 32768) s += String.fromCharCode(...b.subarray(i, i + 32768)); return btoa(s); };
