// The editor page: every part of a character on its own tab, live.
import * as THREE from 'three';
import { GLTFLoader } from 'three/examples/jsm/loaders/GLTFLoader.js';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { VRMLoaderPlugin, VRMUtils } from '@pixiv/three-vrm';
import { act, blow, hang } from './moves.js';
import { dance, mood } from './dance.js';
import { Solid, covered } from './solid.js';
import { Cloth } from './cloth.js';
import { Details, facing, shy, shyFace } from './shy.js';
import { fine } from './fine.js';
import { FINGER, NAMES, TOE, ZONES, about, ends, label, parts, skeleton } from './bones.js';

const $ = (q) => document.querySelector(q);
const el = (tag, props = {}, ...kids) => { const e = Object.assign(document.createElement(tag), props); e.append(...kids); return e; };

// [key, label, low, high, step] for numbers, [key, label] for colours, [key, label, {value: text}] for choices.
// Where the engine keeps a measure in narrower limits, those of the character at hand count instead.
const TABS = [
  ['Cuerpo', [['body', '', [['word', 'Tipo de cuerpo', { '': 'Normal', slim: 'Delgado', athletic: 'Atlético', muscular: 'Musculoso', curvy: 'Con curvas', stout: 'Robusto', petite: 'Menudo' }], ['heads', 'Cabezas de alto', 5.5, 8.2, 0.1], ['height', 'Estatura (m)', 0.8, 2.1, 0.01], ['legs', 'Largo de piernas', 0.75, 1.2, 0.01], ['shoulders', 'Hombros', 0.75, 1.35, 0.01], ['chest', 'Caja torácica', 0.85, 1.25, 0.01], ['bust', 'Busto', 0, 3, 0.02], ['sway', 'Movimiento del busto', 0, 1.5, 0.05], ['glutes', 'Glúteos', 0, 3, 0.02], ['muscle', 'Músculo', 0, 2, 0.02], ['waist', 'Cintura', 0.75, 1.4, 0.01], ['hips', 'Cadera', 0.85, 1.25, 0.01], ['arms', 'Largo de brazos', 0.8, 1.2, 0.01], ['arm_width', 'Grosor de brazos', 0.7, 1.6, 0.01], ['leg_width', 'Grosor de piernas', 0.7, 1.5, 0.01], ['neck', 'Cuello', 0.75, 1.4, 0.01], ['hands', 'Manos', 0.7, 1.4, 0.01], ['feet', 'Pies', 0.7, 1.4, 0.01], ['male', 'Complexión masculina', 0, 1, 0.05], ['skin', 'Piel']]]]],
  ['Cabeza', [['head', 'Tipo de cara', [['word', 'Tipo', { soft: 'Suave', sleek: 'Estilizada' }], ['sleek', 'Qué tan estilizada', 0, 1, 0.02], ['forward', 'Mandíbula hacia adelante', 0, 1, 0.05], ['maxilla', 'Maxila', 0, 1, 0.05], ['width', 'Ancho', 0.85, 1.15, 0.005], ['depth', 'Fondo del cráneo', 0.85, 1.15, 0.005], ['crown', 'Alto del cráneo', 0.85, 1.2, 0.005], ['cheeks', 'Mejillas', 0.88, 1.15, 0.005], ['jaw', 'Mandíbula', 0.85, 1.2, 0.005], ['chin', 'Largo de barbilla', 0.6, 1.5, 0.01], ['point', 'Barbilla en punta', 0, 1, 0.02], ['ears', 'Orejas', 0.6, 1.5, 0.01], ['blush', 'Rubor', 0, 1, 0.02]]], ['nose', 'Nariz', [['size', 'Tamaño', 0, 1.8, 0.02], ['y', 'Altura', -4, 4, 0.1]]], ['mouth', 'Boca', [['width', 'Ancho', 0.5, 1.8, 0.02], ['y', 'Altura', -4, 4, 0.1]]]]],
  ['Ojos', [['eyes', 'Forma', [['word', 'Forma', { round: 'Redondos', almond: 'Almendra', doe: 'De cierva', bright: 'Vivos', child: 'Infantiles', gentle: 'Dulces', droopy: 'Caídos', sleepy: 'Somnolientos', hooded: 'Párpado bajo', cat: 'De gato', upturned: 'Hacia arriba', fox: 'De zorro', sharp: 'Afilados', stern: 'Severos', hero: 'De héroe', narrow: 'Estrechos', elegant: 'Elegantes', flat: 'Rectos', smiling: 'Risueños', siren: 'Sirena', phoenix: 'Fénix', vixen: 'Felinos con ala', languid: 'Lánguidos', regal: 'Nobles', doll: 'De muñeca', fluffy: 'Esponjosos', bambi: 'Bambi', idol: 'Idol', block: 'Cuadrados', blade: 'Rasgados', serpent: 'Serpiente', lady: 'De dama', owl: 'De búho', simple: 'Sencillos', glam: 'Glamur', diva: 'Diva', magical: 'Mágicos', puppet: 'Marioneta', sly: 'Astutos', button: 'De botón', smoky: 'Ahumados' }], ['width', 'Ancho', 0.7, 1.4, 0.01], ['height', 'Alto', 0.55, 1.8, 0.01], ['gap', 'Separación', 0.85, 1.2, 0.005], ['y', 'Altura', -5, 5, 0.1], ['tilt', 'Inclinación', -12, 12, 0.5], ['lid', 'Párpado caído', 0, 0.6, 0.01], ['peak', 'Punto más alto', -1, 1, 0.02], ['top', 'Párpado recto', -1, 1, 0.02], ['bottom', 'Párpado inferior', -1, 1, 0.02], ['inner', 'Lagrimal', -0.6, 0.6, 0.01], ['outer', 'Esquina de fuera', -0.6, 0.6, 0.01], ['iris', 'Tamaño del iris', 0.7, 1.25, 0.01], ['pupil', 'Tamaño de pupila', 0.4, 1.7, 0.02], ['shine', 'Brillo', 0, 1.7, 0.02], ['fold', 'Pliegue', 0, 2, 0.05], ['shadow', 'Sombra de párpado']]], ['lashes', 'Pestañas', [['word', 'Dibujo', { natural: 'Naturales', wedge: 'Cuña', wing: 'Ala', swoop: 'Banda limpia', liner: 'Delineado fino', line: 'Solo línea', thorns: 'Espinas', cloud: 'Nube', hairs: 'Pelos sueltos', burst: 'Estallido', bar: 'Barra', fang: 'Doble ala', feather: 'Pluma', hook: 'Gancho', glam: 'Glamur', smoky: 'Ahumado', crown: 'Corona', heavy: 'Muy gruesas', split: 'Separadas' }], ['size', 'Tamaño', 0.4, 1.7, 0.02], ['flick', 'Hacia arriba', -0.6, 0.8, 0.02], ['band', 'Grosor de línea', 0.3, 2, 0.02], ['wing', 'Ala', 0, 2, 0.02], ['long', 'Largo de picos', 0, 2, 0.02], ['lower', 'Pestañas de abajo', 0, 2, 0.02], ['color', 'Color']]]]],
  ['Color', [['iris', 'Color de ojos', [['word', 'Color', { sky: 'Cielo', sapphire: 'Zafiro', navy: 'Marino', ice: 'Hielo', aqua: 'Agua', teal: 'Turquesa', mint: 'Menta', emerald: 'Esmeralda', jade: 'Jade', lime: 'Lima', olive: 'Oliva', gold: 'Oro', amber: 'Ámbar', honey: 'Miel', hazel: 'Avellana', brown: 'Castaño', coffee: 'Café', black: 'Negro', ruby: 'Rubí', crimson: 'Carmesí', coral: 'Coral', rose: 'Rosa', sakura: 'Sakura', violet: 'Violeta', amethyst: 'Amatista', lavender: 'Lavanda', silver: 'Plata', sunset: 'Atardecer', ocean: 'Océano', aurora: 'Aurora', galaxy: 'Galaxia', candy: 'Caramelo', flame: 'Llama', forest: 'Bosque', orange: 'Naranja', copper: 'Cobre', wine: 'Vino', magenta: 'Magenta', neon: 'Neón', white: 'Blanco' }], ['color', 'Tono principal'], ['second', 'Luz de abajo'], ['night', 'Sombra de arriba'], ['left', 'Otro ojo'], ['style', 'Dibujo', { glow: 'Resplandor', soft: 'Degradado', rays: 'Rayos', ring: 'Anillo', crescent: 'Media luna', gem: 'Gema', stars: 'Estrellas', deep: 'Profundo', flat: 'Plano', rings: 'Círculos', half: 'Mitades', ink: 'Tinta' }], ['pupil', 'Pupila', { tall: 'Alta', round: 'Redonda', slit: 'Rasgada', wide: 'Grande', dot: 'Punto', star: 'Estrella', heart: 'Corazón', none: 'Sin pupila' }], ['light', 'Brillo', { oval: 'Óvalo', double: 'Doble', triple: 'Triple', window: 'Ventana', sparkle: 'Destello', none: 'Sin brillo' }]]]]],
  ['Cejas', [['brows', '', [['word', 'Tipo', { natural: 'Naturales', soft: 'Suaves', straight: 'Rectas', flat: 'Planas', arched: 'Arqueadas', high: 'Altas', angled: 'En ángulo', round: 'Redondas', thin: 'Finas', thick: 'Gruesas', bushy: 'Pobladas', sharp: 'Afiladas', fierce: 'Fieras', stern: 'Severas', gentle: 'Dulces', worried: 'Preocupadas', long: 'Largas', short: 'Cortas', tapered: 'Afinadas', ribbon: 'Cinta', leaf: 'Hoja', bow: 'Arco', comma: 'Coma', dot: 'Punto', bean: 'Frijol', slash: 'Tajo', corner: 'Esquina', wistful: 'Melancólicas', slit: 'Con corte' }], ['size', 'Grosor', 0, 2.8, 0.05], ['y', 'Altura', -4, 5, 0.1], ['tilt', 'Inclinación', -20, 20, 0.5], ['arch', 'Arco', -1, 2, 0.05], ['peak', 'Lugar del arco', 0.15, 0.9, 0.01], ['corner', 'Esquina', 0, 1, 0.05], ['length', 'Largo', 0.2, 1.4, 0.01], ['inner', 'Grosor por dentro', 0, 2, 0.05], ['outer', 'Grosor por fuera', 0, 2, 0.05], ['slit', 'Corte', 0, 0.9, 0.01], ['color', 'Color']]]]],
  ['Pelo', [['hair', '', [['word', 'Peinado', { bob: 'Melena', short: 'Corto', long: 'Largo', hime: 'Hime', wavy: 'Ondulado', spiky: 'De puntas', messy: 'Despeinado', twin_tails: 'Dos coletas', low_twin: 'Coletas bajas', ponytail: 'Cola de caballo', buns: 'Chongos', braid: 'Trenza', twin_braids: 'Dos trenzas', half_up: 'Media coleta', wolf: 'Wolf cut', curly: 'Rizado', undercut: 'Rapado a los lados', slick: 'Hacia atrás' }], ['word', 'Peinados medievales', { crown_braid: 'Corona trenzada', maiden: 'Doncella', temple_braids: 'Trenzas de sien', ram_horns: 'Caracoles', long_braids: 'Trenzas largas', crespine: 'Crespina', coazzone: 'Coazzone', valkyrie: 'Valquiria', shieldmaiden: 'Escudera', braided_bun: 'Moño trenzado', loop_braids: 'Trenzas en lazo', princess: 'Princesa', florentine: 'Florentina', tonsure: 'Tonsura', page: 'Paje', bowl: 'Tazón', norman: 'Normando', viking: 'Vikingo', suebian: 'Nudo suevo', squire: 'Escudero' }], ['color', 'Color'], ['tips', 'Puntas'], ['volume', 'Volumen', 0, 1.3, 0.02], ['spiky', 'Picos', 0, 1, 0.02], ['layers', 'Capas', 0, 1, 0.02], ['blunt', 'Corte recto', 0, 1, 0.05], ['part', 'Raya', -30, 60, 1], ['wave', 'Ondas', 0, 1.5, 0.02], ['curls', 'Rizos', 0, 1, 0.05], ['curl', 'Puntas hacia adentro', -1.3, 2, 0.05], ['shine', 'Brillo', 0, 1, 0.02], ['ahoge', 'Mechón rebelde', 'flag'], ['fillet', 'Diadema', 'flag'], ['pearls', 'Perlas', 'flag'], ['metal', 'Color del metal'], ['seed', 'Variación', 0, 40, 1]]], ['bangs', 'Fleco', [['word', 'Tipo', { straight: 'Recto', swept: 'De lado', parted: 'Partido', spiky: 'Picos', none: 'Sin fleco' }], ['length', 'Largo', 0, 2, 0.02], ['width', 'Grosor de mechón', 0.66, 1.8, 0.02], ['sweep', 'Peinado hacia un lado', -25, 25, 0.5]]], ['sidelocks', 'Mechones laterales', [['length', 'Largo', 0.1, 3, 0.02], ['width', 'Grosor', 0, 2.2, 0.02]]], ['hairback', 'Atrás', [['length', 'Largo', 0.3, 4, 0.02], ['width', 'Grosor de mechón', 0.6, 1.8, 0.02]]], ['tails', 'Coletas', [['word', 'Tipo', { none: 'Ninguna', twin: 'Dos altas', low_twin: 'Dos bajas', pony: 'Una alta', low: 'Una baja', half_up: 'Media coleta', buns: 'Chongos', front: 'Dos al frente', side: 'En la sien', bun: 'Moño bajo', horns: 'Caracoles', nets: 'Redecillas', temples: 'Trenzas de sien', loops: 'En lazo', crown: 'Recogido en corona' }], ['length', 'Largo', 0.4, 4, 0.02], ['width', 'Grosor', 0.5, 1.76, 0.02], ['y', 'Altura', -0.4, 0.15, 0.01], ['braided', 'Trenzadas', 'flag'], ['wrapped', 'Con cinta', 'flag'], ['knotted', 'Con nudo', 'flag']]], ['braids', 'Trenzas encima', [['word', 'Tipo', { none: 'Ninguna', band: 'Diadema', thin: 'Finas a los lados', rows: 'Pegadas', crown: 'Corona' }], ['width', 'Grosor', 0.5, 1.6, 0.02]]]]],
  ['Ropa', [['top', 'Arriba', [['word', 'Medieval', { tunic: 'Túnica', gown: 'Vestido' }], ['word', 'Moderna', { none: 'Sin prenda', sailor: 'Marinero', shirt: 'Camisa', tshirt: 'Playera', sweater: 'Suéter', hoodie: 'Sudadera', blazer: 'Saco' }], ['color', 'Color'], ['trim', 'Detalles'], ['sleeves', 'Largo de mangas', 0.2, 1, 0.01], ['fit', 'Holgura', 0.6, 1.8, 0.02], ['hem', 'Borde de la falda', 0.03, 0.55, 0.005]]], ['bottom', 'Abajo', [['word', 'Medieval', { hose: 'Calzas' }], ['word', 'Moderna', { none: 'Sin prenda', skirt: 'Falda', pants: 'Pantalón', shorts: 'Short' }], ['color', 'Color'], ['pattern', 'Diseño', { plain: 'Liso', plaid: 'Cuadros', stripes: 'Rayas', hem: 'Línea en el borde' }], ['hem', 'Altura del borde', 0.1, 0.5, 0.005], ['flare', 'Vuelo', 0.6, 1.8, 0.02]]], ['socks', 'Calcetas', [['height', 'Altura', 0, 0.6, 0.01], ['color', 'Color']]], ['shoes', 'Zapatos', [['word', 'Medieval', { turnshoes: 'De punta', riding_boots: 'Botas altas' }], ['word', 'Moderno', { loafers: 'Mocasines', sneakers: 'Tenis', boots: 'Botas', barefoot: 'Descalzo' }], ['color', 'Color']]], ['neckwear', 'Cuello', [['word', 'Tipo', { none: 'Nada', bow: 'Moño', tie: 'Corbata', scarf: 'Bufanda' }], ['color', 'Color'], ['size', 'Tamaño del moño', 0.5, 1.8, 0.02]]], ['extras', 'Accesorios', [['glasses', 'Lentes', 'flag'], ['cat_ears', 'Orejas de gato', 'flag'], ['hair_bow', 'Moño en el pelo', 'flag']]]]],
  ['Huesos', []],
];
const BASES = { girl: 'Chica', boy: 'Chico', woman: 'Mujer', man: 'Hombre' };
/** What the figure does, to see its springs at work. */
const MOVES = { '': 'Quieta', girar: 'Girar', cabeza: 'Cabeza', caminar: 'Caminar', correr: 'Correr', saltar: 'Saltar', agacharse: 'Agacharse', viento: 'Viento', bailar: 'Bailar', pena: 'Vergüenza' };
const POSES = { t: 'En T', relaxed: 'Relajada', stand: 'De pie', casual: 'Casual', walk: 'Paso', wave: 'Saludo', hips: 'Manos en la cadera', peace: 'Paz', strong: 'Fuerza' };
const SHAPES = { relaxed: 'Relajada', open: 'Abierta', fist: 'Puño', point: 'Señalar', peace: 'Paz', thumbs_up: 'Pulgar arriba', ok: 'OK', rock: 'Rock', grab: 'Agarrar' };
const FACES = { '': 'Normal', happy: 'Feliz', angry: 'Enojo', sad: 'Triste', surprised: 'Sorpresa', shy: 'Tímida', startled: 'Susto', wince: 'Apretada', shock: 'Impacto', pout: 'Mofletes' };

// What the user changed: part -> key -> value. Everything else follows the base.
let base = 'girl', state = {}, bare = false;
const copy = (x) => JSON.parse(JSON.stringify(x));
const saved = (() => { try { return JSON.parse(localStorage.getItem('sculta-anime')); } catch { return null; } })();
if (saved?.base in MEASURES) ({ base, state, bare = false } = saved);
/** Only grown-ups take their clothes off, down to a body of one plain colour, smooth as a doll's. */
function decent() { if (MEASURES[base].adult) return; bare = false; for (const p of ['top', 'bottom']) if (state[p]?.word === 'none') delete state[p]; }
decent();
const garment = (p, w) => w === 'none' ? `no_${p}` : w;
// Kept from before the colour had a part of its own.
if (state.eyes?.color) { (state.iris ??= {}).color ??= state.eyes.color; delete state.eyes.color; }

/** The measures in force: base, then eye shape, hair style and garments, then single changes. */
function values() {
  const m = MEASURES[base], v = copy(m.start); v.limits = copy(m.limits);
  // Shape before lashes, which a shape brings along.
  for (const p of ['body', 'head', 'hair', 'eyes', 'lashes', 'iris', 'brows']) for (const [part, keys] of Object.entries(m[p][state[p]?.word] ?? {})) if (part === 'limits') Object.assign(v.limits, copy(keys)); else Object.assign(v[part], keys);
  for (const p of ['top', 'bottom', 'shoes']) { const w = state[p]?.word; if (w && w !== v[p].word) { const g = m.wear[garment(p, w)]; Object.assign(v[p], g[p]); if (p === 'top') Object.assign(v.neckwear, g.neckwear); if (['tunic', 'gown'].includes(w)) for (const q of ['bottom', 'socks', 'shoes']) Object.assign(v[q], g[q]); } }
  v.extras = {};
  for (const [p, keys] of Object.entries(state)) Object.assign(v[p], keys);
  return v;
}

const lit = (x) => typeof x === 'string' ? `"${x}"` : typeof x === 'number' ? String(+x.toFixed(3)) : String(x);
/** The recipe in Sculta's language. */
function recipe() {
  const out = [], call = (name, word, keys) => out.push(`${name}(${[...(word ? [`"${word}"`] : []), ...Object.entries(keys).map(([k, v]) => `${k}=${lit(v)}`)].join(', ')})`);
  // Hair first: its colour also tints brows and lashes, which may have their own.
  for (const p of ['body', 'head', 'nose', 'mouth', 'hair', 'bangs', 'sidelocks', 'hairback', 'tails', 'braids', 'eyes', 'lashes', 'iris', 'brows']) {
    const { word, ...keys } = state[p] ?? {};
    if (word || Object.keys(keys).length) call(p, word, keys);
  }
  const v = values();
  for (const p of ['top', 'bottom', 'shoes', 'neckwear']) {
    const { word, ...keys } = state[p] ?? {};
    if (!word && !Object.keys(keys).length) continue;
    const w = word ?? v[p].word;
    if (w === 'none' && p !== 'neckwear') { call('wear', garment(p, w), {}); continue; }
    if (p === 'neckwear') { if (w === 'none') { call('wear', 'no_neckwear', {}); continue; } if (w !== 'bow') delete keys.size; }
    if (p === 'bottom' && w !== 'skirt') delete keys.pattern;
    if (p === 'bottom' && w === 'pants') delete keys.hem;
    if (p === 'bottom' && w === 'hose') { delete keys.hem; delete keys.flare; delete keys.pattern; }
    if (p === 'top' && !['tunic', 'gown'].includes(w)) delete keys.hem;
    call('wear', w, keys);
  }
  if (Object.keys(state.socks ?? {}).length) call('wear', 'socks', state.socks);
  for (const [k, on] of Object.entries(state.extras ?? {})) if (on) call('wear', k, {});
  if (bare) for (const w of ['no_top', 'no_bottom', 'barefoot']) call('wear', w, {});
  return `personaje = character("${base}", [\n  ${out.join(',\n  ')}\n])`;
}

// The engine runs beside the page, so moving a control never stalls it.
const worker = new Worker(URL.createObjectURL(new Blob([WORKER], { type: 'text/javascript' })));
let busy = false, again = false, last = null, ready;
window.ready = new Promise((r) => { ready = r; });
function rebuild() {
  try { localStorage.setItem('sculta-anime', JSON.stringify({ base, state, bare })); } catch { /* private mode */ }
  if (busy) { again = true; return; }
  busy = true; $('#note').textContent = 'Actualizando…';
  worker.postMessage(recipe());
}
worker.onmessage = async ({ data }) => {
  busy = false;
  if (data.error) { $('#note').textContent = data.error; } else { last = data.file; await show(data.file); $('#note').textContent = advice(data.warn ?? ''); ready(); }
  if (again) { again = false; rebuild(); }
};

/** The engine's remarks on proportions, in the page's language. */
const advice = (w) => /legs are/.test(w) ? 'Piernas fuera de lo habitual para esa cantidad de cabezas' : /heads tall/.test(w) ? 'Lo habitual son 6 a 7.5 cabezas' : /startled/.test(w) ? 'Ojos más altos que anchos: la mirada se ve asustada' : '';

// The stage.
const r = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true, canvas: $('canvas') });
const s = new THREE.Scene(); s.background = new THREE.Color(0xe6ebf5);
const cam = new THREE.PerspectiveCamera(22, 1, 0.05, 60), orbit = new OrbitControls(cam, r.domElement); orbit.enableDamping = true;
const key = new THREE.DirectionalLight(0xffffff, Math.PI * 0.62); s.add(key, new THREE.AmbientLight(0xffffff, Math.PI * 0.36));
const loader = new GLTFLoader(); loader.register((p) => new VRMLoaderPlugin(p));
let vrm, face = '', wire = false, follow = false, move = '', since = 0, wind = 0, framed = '', size = { top: 1.6, chin: 1.35 }, arms = 1.2;
let solid = null, joints = null, details = null, firm = true, cloth = null, loose = true; // what keeps hands and limbs out of the body
const fit = () => { const b = $('#stage').getBoundingClientRect(); r.setPixelRatio(Math.min(devicePixelRatio, 2)); r.setSize(b.width, b.height, false); cam.aspect = b.width / b.height; cam.updateProjectionMatrix(); };
new ResizeObserver(() => { fit(); frame(framed || 'all'); }).observe($('#stage')); fit();

/** How the page draws the hair: as in the file, or as fine strands grown from its locks. */
const look = { on: false, toon: 0, airy: 1, shine: 1, ...(() => { try { return JSON.parse(localStorage.getItem('sculta-anime-hair')); } catch { return null; } })() };
let strands = null;
function comb() {
  strands?.dispose(); strands = null; if (!look.on || wire || !vrm) return;
  const { color, tips } = values().hair; try { strands = fine(r, s, vrm, { ...look, color, tips }); } catch (e) { console.warn(e); look.on = false; }
}
async function show(buffer) {
  const g = await loader.parseAsync(buffer.slice(0), '');
  strands?.dispose(); strands = null;
  const old = vrm; vrm = g.userData.vrm; vrm.scene.updateMatrixWorld(true); arms = hang(vrm); s.add(vrm.scene);
  if (old) { s.remove(old.scene); VRMUtils.deepDispose(old.scene); }
  vrm.humanoid.resetNormalizedPose(); solid = new Solid(vrm); joints = facing(vrm, solid.rig, solid); details = null; cloth?.drop(); cloth = null; covered(vrm);
  rig.wear(vrm);
  vrm.scene.traverse((o) => { if (o.isMesh) { o.frustumCulled = false; for (const m of [o.material].flat()) if (m.isOutline) m.visible = !wire; else m.wireframe = wire; } });
  const v = values(), h = v.body.height; size = { top: h, chin: h - h / v.body.heads };
  watch();
  if (!framed) frame('all');
  cloth = new Cloth(vrm, solid, joints); cloth.on = loose; pose(0); vrm.springBoneManager?.reset(); cloth.reset(); comb();
}
/** The eyes follow the viewer round the figure, or look ahead. */
function watch() { if (!vrm?.lookAt) return; vrm.lookAt.target = follow ? cam : null; if (!follow) vrm.lookAt.reset(); }
function frame(what) {
  framed = what; document.querySelectorAll('#views button').forEach((b) => b.classList.toggle('on', b.dataset.v === what));
  const head = size.top - size.chin, [mid, tall] = what === 'face' ? [size.chin + head * 0.42, head * 1.75] : cam.aspect < 1.25 ? [size.top * 0.51, size.top * 1.36] : [size.top * 0.53, size.top * 1.2];
  const wide = what === 'face' ? tall * 0.8 : size.top * 0.62;
  const d = Math.max(tall / 2, wide / 2 / cam.aspect) / Math.tan(11 * Math.PI / 180);
  orbit.target.set(0, mid, 0); cam.position.set(d * 0.22, mid + d * 0.02, d * 0.975);
}
/** Shaking the figure by hand: it follows the pointer and swings back when let go. */
let shake = false, hold = null; const off = new THREE.Vector3(), goal = new THREE.Vector3(), side = new THREE.Vector3();
const canvas = r.domElement, eyes = new THREE.Vector3(), OWN = ['startled', 'wince', 'shy', 'shock', 'pout', 'blinkLeft', 'blinkRight'];
canvas.addEventListener('pointerdown', (e) => { if (!shake || !e.isPrimary) return; hold = [e.clientX, e.clientY]; canvas.setPointerCapture(e.pointerId); });
canvas.addEventListener('pointermove', (e) => { if (!hold || !e.isPrimary) return; const k = 2 * Math.tan(11 * Math.PI / 180) * cam.position.distanceTo(orbit.target) / canvas.clientHeight; goal.set((e.clientX - hold[0]) * k, (hold[1] - e.clientY) * k, 0); });
for (const n of ['pointerup', 'pointercancel']) canvas.addEventListener(n, (e) => { if (e.isPrimary) { hold = null; goal.set(0, 0, 0); } });
function shaken(dt) {
  if (off.lengthSq() < 1e-9 && goal.lengthSq() === 0) return;
  off.lerp(goal, 1 - Math.exp(-13 * dt)); side.setFromMatrixColumn(cam.matrixWorld, 0);
  const g = vrm.scene; g.position.addScaledVector(side, off.x); g.position.y += off.y; g.rotation.y += Math.max(-0.7, Math.min(0.7, off.x * 1.2));
}
/** The skeleton: what was turned by hand is kept between visits. */
const rig = skeleton(s, cam, canvas, orbit, (what) => { rigged(); if (what === 'picked') { zone(rig.picked); tab = TABS.length - 1; } if (what !== 'turning') draw(); });
try { rig.turns = JSON.parse(localStorage.getItem('sculta-anime-pose')) ?? {}; } catch { /* private mode */ }
for (const n of Object.keys(rig.turns)) if (!NAMES.includes(n) || rig.turns[n]?.length !== 3 || !rig.turns[n].every(Number.isFinite)) delete rig.turns[n];
ends(MEASURES.man.hands.fist); rig.settle();
function rigged() { try { localStorage.setItem('sculta-anime-pose', JSON.stringify(rig.turns)); } catch { /* private mode */ } }
let hand = 'both', at = { zone: 'Tronco', side: 'left' };
const zone = (n) => { const [side, own] = parts(n); at = { zone: Object.keys(ZONES).find((z) => ZONES[z].includes(own)), side: side || at.side }; };
const bone = (n, x, y, z) => vrm.humanoid.getNormalizedBoneNode(n)?.rotation.set(x, y, z);
function pose(dt) {
  const t = performance.now() / 1000, a = Math.sin(t * 1.6);
  // The hair hangs on springs; vrm.update lets them swing.
  const dancing = move === 'bailar', hiding = move === 'pena', w = act(vrm, move ? t - since : 0, dancing || hiding ? 'quieto' : move || 'quieto', arms);
  if (dancing) dance(vrm, t - since);
  if (hiding) shy(vrm, joints, t - since);
  if (!move) { const down = Math.min(1.16, arms); bone('leftUpperArm', 0.05, 0, -down - a * 0.02); bone('rightUpperArm', 0.05, 0, down + a * 0.02); bone('leftLowerArm', 0, -0.25, -0.08); bone('rightLowerArm', 0, 0.25, 0.08); bone('spine', 0.008 * a, 0, 0); }
  rig.apply(Boolean(move), MEASURES[base].hands.relaxed); if (!move) rig.ground(); shaken(dt); if (firm) solid.solve(Math.max(dt, 1 / 240));
  if (w || wind) blow(vrm, w, t); wind = w;
  const e = vrm.expressionManager; for (const n of Object.keys(FACES)) if (n) e.setValue(n, n === face ? 1 : 0);
  if (dancing && !face) for (const [n, k] of Object.entries(mood(t - since))) e.setValue(n, k);
  const f = hiding && shyFace(t - since, joints), acts = f && !face; for (const n of OWN) e.setValue(n, acts ? f.set[n] ?? 0 : n === face ? 1 : 0); if (acts) for (const n of ['relaxed', 'happy', 'blink', 'aa']) e.setValue(n, f.set[n]); else for (const n of ['relaxed', 'aa']) e.setValue(n, 0);
  if (vrm.lookAt && !follow) { vrm.lookAt.yaw = f ? f.yaw : 0; vrm.lookAt.pitch = f ? f.pitch : 0; }
  if (!acts) e.setValue('blink', !['happy', 'surprised', 'startled', 'shock', 'wince'].includes(face) && t % 4.1 < 0.12 ? 1 : 0); vrm.update(dt);
  const far = cam.position.distanceTo(vrm.humanoid.getRawBoneNode('head').getWorldPosition(eyes)); if (f) (details ??= new Details(vrm, joints)).draw(f, t - since, far); else if (details) details.clear();
  if (cloth) { cloth.wind.set(2.2 * w * (1 + 0.6 * Math.sin(t * 2.3)), 0.4 * w, -0.8 * w * Math.sin(t * 1.7)); cloth.seen(far); cloth.step(dt); }
}
let before = performance.now();
r.setAnimationLoop(() => { const now = performance.now(), dt = Math.min((now - before) / 1000, 0.05); before = now; orbit.update(); key.position.copy(cam.position).add(new THREE.Vector3(0.5, 0.9, 0)); if (vrm) { pose(dt); rig.draw(); } strands?.prepare(cam); r.render(s, cam); });

// The controls.
let tab = 0, timer;
const change = (p, k, v) => { (state[p] ??= {})[k] = v; clearTimeout(timer); timer = setTimeout(rebuild, 60); };
/** A new shape, style or garment brings its own measures: single changes to them are dropped. */
function choose(p, w) {
  const drop = { hair: ['bangs', 'sidelocks', 'hairback', 'tails', 'braids'], top: ['neckwear'], eyes: ['lashes'] }[p] ?? [];
  const kept = { body: ['skin'], head: ['width', 'depth', 'crown', 'cheeks', 'jaw', 'chin', 'point', 'ears', 'blush'], hair: ['color', 'tips', 'metal', 'ahoge', 'seed'], eyes: ['gap', 'y'], lashes: ['color'], brows: ['color'], iris: ['left', 'pupil', 'light'] }[p] ?? [];
  const keep = Object.fromEntries(Object.entries(state[p] ?? {}).filter(([k]) => kept.includes(k)));
  drop.forEach((d) => delete state[d]); state[p] = { ...keep, word: w }; draw(); rebuild();
}
/** A colour shown as it lies in the iris: dark above, light below. */
const swatch = (w) => { const i = MEASURES[base].iris[w].iris; return `box-shadow:inset 0 -5px ${i.second},inset 0 -11px ${i.color};padding-bottom:16px`; };
/** Anime or fine hair, with its own controls. */
function finish() {
  const keep = () => { try { localStorage.setItem('sculta-anime-hair', JSON.stringify(look)); } catch { /* private mode */ } };
  const pick = (on, t) => el('button', { textContent: t, className: look.on === on ? 'on' : '', onclick: () => { look.on = on; keep(); $('#note').textContent = on ? 'Peinando…' : ''; draw(); setTimeout(() => { comb(); $('#note').textContent = ''; }, 30); } });
  const slide = (k, label, low, high) => { const out = el('output', { textContent: look[k].toFixed(2) }); return el('label', { className: 'row' }, el('span', { textContent: label }), el('input', { type: 'range', min: low, max: high, step: 0.05, value: look[k], oninput: (e) => { look[k] = +e.target.value; out.textContent = look[k].toFixed(2); strands?.set(look); keep(); } }), out); };
  return el('section', {}, el('header', {}, el('h3', { textContent: 'Acabado' })), el('div', { className: 'chips' }, pick(false, 'Anime'), pick(true, 'Pelo fino')), ...(look.on ? [slide('toon', 'Más anime', 0, 1), slide('airy', 'Transparencia', 0.5, 2), slide('shine', 'Brillo', 0, 2), el('small', { textContent: 'El pelo fino se ve aquí. El archivo .vrm se descarga con el acabado anime.' })] : []));
}
/** Everything off or on at once; what was chosen is kept. */
function dressing() {
  if (!MEASURES[base].adult) return el('section', {}, el('small', { textContent: 'Las prendas se pueden quitar en Mujer y Hombre.' }));
  const pick = (off, t) => el('button', { textContent: t, className: bare === off ? 'on' : '', onclick: () => { bare = off; draw(); rebuild(); } });
  return el('section', {}, el('header', {}, el('h3', { textContent: 'Vestuario' })), el('div', { className: 'chips' }, pick(false, 'Con ropa'), pick(true, 'Sin ropa')));
}
/** Everything about the skeleton: bones to see and pick, ready poses, hands finger by finger, toes. */
function anatomy() {
  const M = MEASURES[base], chip = (t, on, act) => el('button', { textContent: t, className: on ? 'on' : '', onclick: act }), redo = () => { rigged(); draw(); }, still = () => { move = ''; $('#moves').querySelectorAll('button:not([id])').forEach((b, i) => b.classList.toggle('on', i === 0)); };
  const slide = (t, low, high, now, set) => { const out = el('output', { textContent: `${Math.round(now)}°` }); return el('label', { className: 'row' }, el('span', { textContent: t }), el('input', { type: 'range', min: low, max: high, step: 1, value: now, oninput: (e) => { out.textContent = `${e.target.value}°`; set(+e.target.value); rigged(); } }), out); };
  const block = (t, reset, ...kids) => el('section', {}, el('header', {}, el('h3', { textContent: t }), ...(reset ? [el('button', { className: 'reset', textContent: 'Restablecer', onclick: reset })] : [])), ...kids);
  const sides = hand === 'both' ? ['left', 'right'] : [hand], drop = (test) => () => { for (const n of Object.keys(rig.turns)) if (test(n)) delete rig.turns[n]; redo(); };
  const relaxed = (n) => rig.turns[n] ?? M.hands.relaxed[`left${parts(n)[1]}`] ?? [0, 0, 0], put = (n, t) => { rig.turns[n] = t.map((a) => +a.toFixed(1)); };
  // One slider closes a finger with all its joints; the thumb goes from open to closed.
  const curl = ([f, t]) => {
    const thumb = f === 'Thumb', from = M.hands.open, to = M.hands.fist, first = `${sides[0]}${f}${thumb ? 'Distal' : 'Proximal'}`, now = thumb ? relaxed(first)[1] / to.leftThumbDistal[1] : relaxed(first)[2] / to[`left${f}Proximal`][2], out = el('output', { textContent: `${Math.round(100 * now)}%` });
    return el('label', { className: 'row' }, el('span', { textContent: t }), el('input', { type: 'range', min: 0, max: 1, step: 0.01, value: now, oninput: (e) => {
      const k = +e.target.value; out.textContent = `${Math.round(100 * k)}%`;
      for (const s of sides) for (const j of thumb ? ['Metacarpal', 'Proximal', 'Distal'] : ['Proximal', 'Intermediate', 'Distal']) { const n = `left${f}${j}`; put(`${s}${f}${j}`, thumb ? from[n].map((a, i) => a + (to[n][i] - a) * k) : [0, j === 'Proximal' ? from[n][1] * 0.4 * (1 - k) : 0, to[n][2] * k]); } rigged(); } }), out);
  };
  const own = ZONES[at.zone], name = (n) => at.zone === 'Tronco' ? n : at.side + n, now = rig.picked && about(rig.picked);
  const closer = (n) => () => { const p = rig.place(n); if (!p) return; const d = cam.position.clone().sub(orbit.target).normalize(), far = /Hand/.test(n) ? 0.75 : 0.95; orbit.target.copy(p); cam.position.copy(p).addScaledVector(d, far); };
  return [
    block('Esqueleto', null, el('div', { className: 'chips' }, chip('Ver huesos', rig.on, () => { rig.show(!rig.on); draw(); }), chip('Mover los dos lados', rig.mirror, () => { rig.mirror = !rig.mirror; draw(); })), el('small', { textContent: 'Toca un hueso en el personaje o búscalo aquí. Gíralo con los aros o con los controles.' }),
      el('div', { className: 'chips zone' }, ...Object.keys(ZONES).map((z) => chip(z, z === at.zone, () => { at.zone = z; draw(); }))),
      ...(at.zone === 'Tronco' ? [] : [el('div', { className: 'chips zone' }, chip('Izquierda', at.side === 'left', () => { at.side = 'left'; if (rig.picked && parts(rig.picked)[0]) rig.pick('left' + parts(rig.picked)[1]); draw(); }), chip('Derecha', at.side === 'right', () => { at.side = 'right'; if (rig.picked && parts(rig.picked)[0]) rig.pick('right' + parts(rig.picked)[1]); draw(); }))]),
      el('div', { className: 'chips' }, ...own.map((n) => chip(about(name(n))[0], rig.picked === name(n), () => { rig.pick(name(n)); rig.show(true); draw(); })))),
    ...(now ? [block(label(rig.picked), drop((n) => n === rig.picked || (rig.mirror && parts(n)[0] && parts(n)[1] === parts(rig.picked)[1])), ...now[1].map(([t, axis, sign, low, high]) => slide(t, low, high, relaxed(rig.picked)[axis] * sign, (a) => { still(); const r = [...relaxed(rig.picked)]; r[axis] = a * sign; rig.turn(rig.picked, r); })))] : []),
    block('Posturas', drop(() => true), el('div', { className: 'chips' }, ...Object.entries(POSES).map(([k, t]) => chip(t, false, () => { still(); rig.turns = Object.fromEntries(NAMES.filter((n) => k === 't' || Object.values(ZONES).slice(0, 2).concat([ZONES.Pierna]).flat().includes(parts(n)[1])).map((n) => [n, [0, 0, 0]])); for (const [n, r] of Object.entries(M.poses[k])) if (NAMES.includes(n)) put(n, /UpperArm/.test(n) && ['stand', 'relaxed', 'walk', 'casual'].includes(k) ? [r[0], r[1], Math.max(r[2], -arms * 57.3)] : r); redo(); })))),
    block('Manos', drop((n) => /Proximal|Intermediate|Distal|Metacarpal/.test(n) && sides.includes(parts(n)[0])), el('div', { className: 'chips zone' }, ...[['both', 'Las dos'], ['left', 'Izquierda'], ['right', 'Derecha']].map(([h, t]) => chip(t, hand === h, () => { hand = h; draw(); })), chip('Acercar', false, closer(`${sides[0]}Hand`))),
      el('div', { className: 'chips' }, ...Object.entries(SHAPES).map(([k, t]) => chip(t, false, () => { for (const s of sides) for (const [n, r] of Object.entries(M.hands[k])) put(s + n.slice(4), r); redo(); }))), ...FINGER.map(curl)),
    block('Dedos de los pies', drop((n) => /\wToe$/.test(n)), el('small', { textContent: 'Se ven con el personaje descalzo.' }), ...TOE.map(([n, t]) => slide(t, -25, 35, -(rig.turns[`left${n}Toe`]?.[0] ?? 0), (a) => { for (const s of ['left', 'right']) put(`${s}${n}Toe`, [-a, rig.turns[`${s}${n}Toe`]?.[1] ?? 0, 0]); })), el('div', { className: 'chips' }, chip('Acercar', false, closer('leftToes')))),
    el('small', { textContent: 'El .vrm se descarga con el esqueleto completo y en postura T, listo para animar en otros programas.' }),
  ];
}
function draw() {
  const v = values(), adult = MEASURES[base].adult;
  $('#tabs').replaceChildren(...TABS.map(([name], i) => el('button', { textContent: name, className: i === tab ? 'on' : '', onclick: () => { tab = i; if (name === 'Huesos') rig.show(true); else rig.show(false); draw(); frame(['Cuerpo', 'Ropa', 'Huesos'].includes(name) ? 'all' : 'face'); } })));
  if (TABS[tab][0] === 'Huesos') { $('#panel').replaceChildren(...anatomy()); } else $('#panel').replaceChildren(...(TABS[tab][0] === 'Pelo' ? [finish()] : TABS[tab][0] === 'Ropa' ? [dressing()] : []), ...TABS[tab][1].map(([p, title, rows]) => {
    const reset = el('button', { className: 'reset', textContent: 'Restablecer', onclick: () => { delete state[p]; draw(); rebuild(); } });
    return el('section', {}, el('header', {}, el('h3', { textContent: title || TABS[tab][0] }), reset), ...rows.map(([k, label, low, high, step]) => {
      const now = v[p]?.[k] ?? false, room = v.limits[p]?.[k];
      // What does nothing for this character is not offered.
      if (room === null || (['forward', 'maxilla'].includes(k) && !v.head.sleek) || (k === 'forward' && v.head.maxilla > 0.98) || (p === 'top' && k === 'hem' && !['tunic', 'gown'].includes(v.top.word)) || (p === 'bottom' && ['pattern', 'hem', 'flare'].includes(k) && v.bottom.word === 'hose')) return '';
      if (room) [low, high] = room;
      if (low === 'flag') return el('label', { className: 'row' }, el('span', { textContent: label }), el('input', { type: 'checkbox', checked: now, onchange: (e) => change(p, k, e.target.checked) }));
      if (low === undefined) return el('label', { className: 'row' }, el('span', { textContent: label }), el('input', { type: 'color', value: now, oninput: (e) => change(p, k, e.target.value) }));
      if (typeof low === 'object') return el('div', { className: 'row pick' }, el('span', { textContent: label }), el('div', { className: 'chips' }, ...Object.entries(low).filter(([w]) => p === 'body' ? !w || MEASURES[base].body[w] : w !== 'none' || p === 'neckwear' || !['top', 'bottom'].includes(p) || adult).map(([w, t]) => el('button', { textContent: t, ...(k === 'word' && p === 'iris' ? { style: swatch(w) } : {}), className: (k === 'word' && ['eyes', 'iris', 'brows'].includes(p) ? state[p]?.word : k === 'word' && p === 'hair' ? state.hair?.word ?? (base === 'girl' || base === 'woman' ? 'bob' : 'short') : now) === w ? 'on' : '', onclick: () => { if (k === 'word' && !['bangs', 'tails', 'braids', 'neckwear'].includes(p)) choose(p, w); else { change(p, k, w); draw(); } } }))));
      const out = el('output', { textContent: (+now).toFixed(step < 0.1 ? 2 : 1) });
      const input = el('input', { type: 'range', min: low, max: high, step, value: now, oninput: (e) => { out.textContent = (+e.target.value).toFixed(step < 0.1 ? 2 : 1); change(p, k, +e.target.value); } });
      out.title = 'Volver al valor inicial'; out.onclick = () => { if (state[p]) delete state[p][k]; draw(); rebuild(); };
      return el('label', { className: 'row' }, el('span', { textContent: label }), input, out);
    }));
  }));
  $('#base').replaceChildren(...Object.entries(BASES).map(([b, t]) => el('button', { textContent: t, className: b === base ? 'on' : '', onclick: () => { base = b; for (const p of ['body', 'head', 'eyes', 'lashes', 'iris', 'brows', 'nose', 'mouth']) delete state[p]; decent(); framed = ''; draw(); rebuild(); } })));
}
$('#cast').replaceChildren(...Object.keys(CAST).map((n) => el('button', { textContent: n, onclick: () => { ({ base, state } = copy(CAST[n])); bare = false; framed = ''; draw(); rebuild(); } })));
$('#views').replaceChildren(...[['all', 'Cuerpo'], ['face', 'Cara']].map(([v, t]) => { const b = el('button', { textContent: t, onclick: () => frame(v) }); b.dataset.v = v; return b; }), el('button', { textContent: 'Te mira', onclick: (e) => { follow = !follow; e.target.classList.toggle('on', follow); watch(); } }), el('button', { textContent: 'Malla', onclick: (e) => { wire = !wire; e.target.classList.toggle('on', wire); show(last); } }));
$('#faces').replaceChildren(...Object.entries(FACES).map(([f, t]) => el('button', { textContent: t, className: f === face ? 'on' : '', onclick: (e) => { face = f; $('#faces').querySelectorAll('button').forEach((b) => b.classList.toggle('on', b === e.target)); } })));
$('#moves').replaceChildren(...Object.entries(MOVES).map(([k, t]) => el('button', { textContent: t, className: k === move ? 'on' : '', onclick: (e) => { move = k; solid?.reset(); since = performance.now() / 1000; $('#moves').querySelectorAll('button:not([id])').forEach((b) => b.classList.toggle('on', b === e.target)); } })), el('button', { id: 'shake', textContent: 'Sacudir', title: 'Arrastra al personaje con el ratón o el dedo', onclick: (e) => { shake = !shake; hold = null; goal.set(0, 0, 0); orbit.enableRotate = !shake; e.target.classList.toggle('on', shake); $('#note').textContent = shake ? 'Arrastra al personaje para sacudirlo' : ''; } }), el('button', { id: 'firm', className: 'on', textContent: 'Colisiones', title: 'Manos, brazos y piernas no atraviesan el cuerpo ni la ropa', onclick: (e) => { firm = !firm; solid?.reset(); e.target.classList.toggle('on', firm); } }), el('button', { id: 'loose', className: 'on', textContent: 'Tela', title: 'La ropa se mueve aparte del cuerpo', onclick: (e) => { loose = !loose; if (cloth) { cloth.on = loose; cloth.slow = 0; cloth.reset(); } e.target.classList.toggle('on', loose); } }));
$('#save').onclick = () => { if (!last) return; const a = el('a', { href: URL.createObjectURL(new Blob([last])), download: 'personaje.vrm' }); a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 1000); };
$('#copy').onclick = async (e) => { const t = recipe(); try { await navigator.clipboard.writeText(t); } catch { const a = el('textarea', { value: t }); document.body.append(a); a.select(); document.execCommand('copy'); a.remove(); } e.target.textContent = 'Copiada'; setTimeout(() => { e.target.textContent = 'Copiar receta'; }, 1400); };
window.editor = { recipe, get state() { return state; }, get base() { return base; }, get vrm() { return vrm; }, get rig() { return rig; }, get cloth() { return cloth; } };
draw(); rebuild();
