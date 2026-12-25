// Designs characters by lot the way a designer would: first who it is and in what mood, then one
// planned set of colours, then hair, clothes and pose that belong together. The same seed always
// gives the same characters. Every body is one of the approved bases, only adapted.

/** Numbers by lot that can be repeated. */
function dice(seed) {
  let a = 0x9e3779b9;
  for (const c of String(seed)) a = Math.imul(a ^ c.charCodeAt(0), 0x01000193) >>> 0;
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  const bags = new Map();
  return {
    /** Hairstyles given so far. */
    styles: new Set(),
    chance: (p) => next() < p,
    between: (lo, hi, digits = 2) => Number((lo + (hi - lo) * next()).toFixed(digits)),
    pick: (list) => list[Math.floor(next() * list.length)],
    /** From a bag: nothing comes twice before everything has come once. */
    bag(name, list) {
      let b = bags.get(name);
      if (!b?.length) bags.set(name, (b = [...list].map((x) => [next(), x]).sort((x, y) => x[0] - y[0]).map((x) => x[1])));
      return b.pop();
    },
    /** The first in the bag that passes, or any if none does. */
    fitting(name, list, good) {
      const kept = [];
      for (let i = 0; i < list.length; i++) {
        const x = this.bag(name, list);
        if (good(x)) return bags.get(name).push(...kept), x;
        kept.push(x);
      }
      return list[Math.floor(next() * list.length)];
    },
  };
}

// ---- colours ----
const rgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
const hex = (c) => '#' + c.map((v) => Math.round(255 * Math.min(1, Math.max(0, v))).toString(16).padStart(2, '0')).join('');
const mix = (a, b, t) => hex(rgb(a).map((v, i) => v + (rgb(b)[i] - v) * t));
/** A colour as `mat()` takes it. */
const tuple = (h) => `(${rgb(h).map((v) => v.toFixed(2)).join(',')})`;
const light = (h) => rgb(h).reduce((s, v, i) => s + v * [0.3, 0.59, 0.11][i], 0);
const far = (a, b) => Math.hypot(...rgb(a).map((v, i) => (v - rgb(b)[i]) * [1.2, 1.5, 1][i]));

/** Planned sets: main garment, second garment, accent, shoes. The accent comes back in two or three small places. */
const SETS = {
  school: [
    ['#2f3a5f', '#8e3a44', '#d8344a', '#5a3226'], ['#f7f4ee', '#2f4a6b', '#c8394b', '#4a2f28'], ['#34373f', '#6b7078', '#c9a24a', '#2a2426'],
    ['#ece2cd', '#6d3b46', '#9c2f45', '#5b3a2c'], ['#2f5a4e', '#c9b48a', '#d9a53c', '#4b3527'], ['#56304a', '#3b3550', '#e0a7b8', '#3a2a30'],
    ['#f5f6fa', '#55618f', '#e58a3c', '#6b4430'], ['#4a5a78', '#d7d2c6', '#a83a46', '#4a3830'],
  ],
  casual: [
    ['#e8c15a', '#3c4a63', '#f4f1e8', '#e9e6de'], ['#d96f57', '#38434f', '#f7e3c8', '#f2efe8'], ['#8fb9a8', '#4d4a48', '#f4e8cf', '#c9704f'],
    ['#33384a', '#8a8f9c', '#ef7b5a', '#f1f1f4'], ['#f2eee6', '#5a7391', '#e0605a', '#5b6f8c'], ['#b7a3d6', '#3e3b52', '#f6d873', '#f4f2f8'],
    ['#5f7f5c', '#c8b08a', '#f1e7d2', '#7a4f38'], ['#eab7b7', '#6e5a72', '#fff6f0', '#d98a90'], ['#26282f', '#54565f', '#58c4c9', '#2f3138'],
    ['#4f82b5', '#efe9dc', '#f0b84a', '#f4f4f4'],
  ],
  smart: [
    ['#2b2e3a', '#1f2128', '#a5394a', '#241c1e'], ['#f3efe6', '#4a4038', '#7a2f3c', '#3c2a24'], ['#8a6f5a', '#352d2b', '#d9b98a', '#3a2820'],
    ['#46566b', '#2a303b', '#d8c39a', '#2e2422'], ['#6d2f3e', '#2c2a31', '#e2c48c', '#2a2023'], ['#dfe5ea', '#3b4a5c', '#4d7ea8', '#3a2f2c'],
    ['#5c6b57', '#38332c', '#e3d3ad', '#40301f'],
  ],
  medieval: [
    ['#7a2f38', '#4a3a30', '#d9b45b', '#4a3021'], ['#3f5f4c', '#6b5a43', '#e0c078', '#4a3527'], ['#3b4f7a', '#514538', '#dcc27a', '#40302a'],
    ['#b98a4a', '#4c3b33', '#7a2f2f', '#4b3323'], ['#6a5a7e', '#4a4148', '#d9c39a', '#3d2f30'], ['#e6dcc4', '#6f5140', '#2f5a6b', '#5a3d2a'],
    ['#2f5663', '#6b4a35', '#e3b86a', '#42301f'], ['#8f4b2e', '#3f4438', '#e8d3a0', '#46301f'],
  ],
  traveller: [
    ['#4a4f5c', '#2b2c33', '#c99a4a', '#33292a'], ['#6e6450', '#2f3331', '#d9c08a', '#4a3728'], ['#7d2f36', '#26252c', '#e2c27c', '#2e2224'],
    ['#2f4a5e', '#23262d', '#d8dee2', '#33302f'], ['#d9d2c2', '#33363d', '#8f3a3a', '#4a382c'], ['#3d5547', '#2c2f2b', '#d7b56a', '#3f3022'],
    ['#51425f', '#29252f', '#c9b3e0', '#2f262e'],
  ],
  fancy: [
    ['#f3c3d3', '#6d4a78', '#ffffff', '#7a4f7a'], ['#bfe0ee', '#45589a', '#f7d774', '#f4f6fb'], ['#d9c8f0', '#4d3f76', '#ff9fb8', '#5a4a80'],
    ['#fff3e2', '#d9707f', '#8fd0c8', '#c9606f'], ['#2a2633', '#6a2f55', '#ff7fae', '#2a2430'], ['#c9efdd', '#3f7f78', '#ffb48a', '#f4fbf8'],
  ],
};
const SKINS = ['#fdeadb', '#fbe3d2', '#f8ddc6', '#fdeadb', '#f0cdb0', '#e8bd98', '#d9a57c', '#b87d56', '#8d5a3c'];
const HAIR = {
  natural: ['#2b2430', '#3a2c2a', '#4f3427', '#6e4429', '#8a5a36', '#b07a45', '#d3a463', '#ead09a', '#7d3a28', '#a8512f', '#5a5560', '#d9d3cf'],
  bright: ['#e48fb0', '#b98be0', '#7f6bd0', '#5b86d6', '#7cc4e0', '#6fc7b2', '#7fb86a', '#e0604e', '#f2ab5a', '#dfe3f0', '#c93f58', '#3c4f8f', '#3d6b5c'],
};
/** Colours of eyes by hue, to set them against the hair or beside the accent. */
const IRIS = [
  ['sky', '#3f9de8'], ['sapphire', '#2352d6'], ['navy', '#2b428f'], ['ice', '#7fc0e4'], ['aqua', '#25bcd2'], ['teal', '#1a9996'], ['mint', '#5cc9a2'],
  ['emerald', '#169552'], ['jade', '#379f7a'], ['olive', '#76842f'], ['gold', '#e0ab1c'], ['amber', '#df861a'], ['honey', '#c08435'], ['hazel', '#8f6a30'],
  ['brown', '#7c4a2b'], ['ruby', '#d21f38'], ['crimson', '#8f1729'], ['coral', '#ef6a55'], ['rose', '#db5682'], ['sakura', '#ef93b4'], ['violet', '#7444cf'],
  ['amethyst', '#964abd'], ['lavender', '#9c8ddc'], ['silver', '#8d95a8'], ['copper', '#a8552e'], ['wine', '#6d1c3c'],
];
const RARE_IRIS = ['sunset', 'ocean', 'aurora', 'galaxy', 'candy', 'flame', 'forest', 'magenta'];

// ---- who ----
/** A mood decides eyes, brows, face and pose together. Lists for women and girls, then men and boys. */
const MOODS = {
  cheerful: { eyes: ['round bright doe smiling idol fluffy', 'round bright simple almond'], brows: ['high arched ribbon bow', 'natural arched straight'], face: ['happy', 'relaxed', 'happy'], pose: ['wave peace relaxed', 'wave casual relaxed'], mouth: [1.0, 1.2] },
  gentle: { eyes: ['gentle droopy doe smiling lady', 'droopy hooded almond simple'], brows: ['soft gentle wistful round', 'soft gentle natural'], face: ['relaxed', 'calm'], pose: ['relaxed stand', 'relaxed casual'], mouth: [0.9, 1.1] },
  cool: { eyes: ['sharp elegant siren phoenix regal upturned', 'sharp stern blade narrow hero'], brows: ['straight tapered leaf angled', 'straight stern slash flat'], face: ['calm', 'calm', 'relaxed'], pose: ['hips stand relaxed', 'casual stand relaxed'], mouth: [0.85, 1.0] },
  fierce: { eyes: ['cat fox upturned vixen', 'hero stern blade serpent'], brows: ['angled sharp slash', 'fierce angled thick slash'], face: ['calm', 'angry', 'calm'], pose: ['hips stand', 'strong casual stand'], mouth: [0.95, 1.15] },
  shy: { eyes: ['doe droopy round doll', 'droopy round simple'], brows: ['wistful worried comma', 'worried soft'], face: ['shy', 'calm'], pose: ['stand relaxed', 'stand relaxed'], mouth: [0.8, 0.95] },
  dreamy: { eyes: ['sleepy languid magical doll', 'sleepy languid hooded'], brows: ['thin high round', 'natural flat'], face: ['relaxed', 'calm'], pose: ['relaxed stand', 'relaxed stand'], mouth: [0.85, 1.0] },
  playful: { eyes: ['vixen sly cat bambi diva', 'sly fox upturned'], brows: ['arched bow leaf', 'arched slit corner'], face: ['relaxed', 'pout', 'happy'], pose: ['peace hips relaxed', 'casual wave relaxed'], mouth: [1.0, 1.2] },
};
const words = (s) => s.split(' ');
const STYLES = {
  modern: ['bob long hime wavy messy twin_tails low_twin ponytail buns braid twin_braids half_up wolf curly', 'short messy spiky undercut slick wolf curly short messy'].map(words),
  old: ['crown_braid maiden temple_braids long_braids coazzone valkyrie shieldmaiden braided_bun loop_braids princess florentine half_up braid', 'page norman viking suebian squire messy wolf slick'].map(words),
};
/** Fringes that go over a style without hiding what makes it special. */
const FRINGE = { bob: 'straight swept parted', long: 'straight swept parted', wavy: 'swept parted', ponytail: 'swept parted straight', twin_tails: 'straight swept parted', low_twin: 'straight parted swept', half_up: 'straight swept parted', short: 'swept spiky parted', messy: 'spiky swept', braid: 'swept parted' };
const NAMES = {
  girl: 'Hana Emi Mio Aya Nico Sayo Luna Vega Iria Kotone', boy: 'Ren Haru Leo Kaito Nilo Teo Sora Unai Riku Izan',
  woman: 'Vera Iris Nadia Greta Carmen Noa Elara Sayuri Alma Freya', man: 'Bruno Dante Hugo Iker Kenji Oto Marco Ragnar Elio Tomas',
};

/** Things to carry, modelled round their own origin: `[helpers, prop call]`. */
const CARRIED = {
  sword: (c) => [
    `_sword = rot(union([\n  extrude2d([(-0.018,0),(0.018,0),(0.018,0.62),(0,0.70),(-0.018,0.62)], -0.0035, 0.0035) | rot(90,0,0) | move(0,0,0.09) | mat("steel", color=(0.84,0.88,0.94)),\n  box(0.17, 0.026, 0.022, at=(0,0,0.085)) | bevel("all", 0.006, segs=2) | mat("guard", color=${tuple(c)}),\n  cyl(0.0125, 0.16, z0=-0.085) | mat("grip", color=(0.26,0.18,0.16)),\n  sphere(0.020) | move(0,0,-0.095) | mat("guard", color=${tuple(c)}),\n]), 90, 0, 0)`,
    'prop("hand_r", _sword)'],
  staff: (c) => [
    `_staff = rot(union([\n  cyl(0.013, 1.42, z0=-0.62) | mat("wood", color=(0.42,0.29,0.20)),\n  torus(0.062, 0.010) | rot(90,0,0) | move(0,0,0.862) | mat("ring", color=(0.80,0.66,0.36)),\n  sphere(0.034) | move(0,0,0.862) | mat("stone", color=${tuple(c)}),\n]), 90, 0, 0)`,
    'prop("hand_r", _staff)'],
  satchel: (c) => [
    `_satchel = union([\n  box(0.075, 0.19, 0.15) | bevel("all", 0.014, segs=2) | mat("leather", color=(0.55,0.38,0.25)),\n  box(0.084, 0.20, 0.070, at=(0,0,0.046)) | bevel("all", 0.014, segs=2) | mat("flap", color=(0.45,0.30,0.20)),\n  box(0.090, 0.026, 0.026, at=(0,0,0.010)) | bevel("all", 0.004, segs=1) | mat("clasp", color=${tuple(c)}),\n]) | move(0.235, 0, -0.035)`,
    'prop("hips", _satchel)'],
};

const call = (name, word, keys = {}) => {
  const args = Object.entries(keys).filter(([, v]) => v !== undefined).map(([k, v]) => `${k}=${typeof v === 'string' ? `"${v}"` : v}`);
  return `${name}(${[...(word ? [`"${word}"`] : []), ...args].join(', ')})`;
};

/** One character. `lot` is shared by a batch, so its members differ from each other. */
function design(lot, wish) {
  const theme = wish.theme ?? lot.bag('theme', ['school', 'casual', 'medieval', 'traveller', 'smart', 'casual', 'fancy', 'medieval']);
  const cast = { school: ['girl', 'boy', 'girl', 'boy'], casual: ['girl', 'woman', 'boy', 'man'], smart: ['woman', 'man'], medieval: ['woman', 'man', 'girl', 'boy'], traveller: ['boy', 'woman', 'man', 'girl'], fancy: ['girl', 'woman', 'girl', 'boy'] }[theme];
  const who = wish.who ?? lot.bag(`who ${theme}`, cast);
  const female = who === 'girl' || who === 'woman';
  const grown = who === 'woman' || who === 'man';
  const of = (pair) => pair[female ? 0 : 1];
  const mood = wish.mood ?? lot.bag('mood', Object.keys(MOODS));
  const m = MOODS[mood];

  // Colours first: a planned set, then skin and hair that stand out from it and from each other.
  const [main, second, accent, shoes] = lot.bag(`set ${theme}`, SETS[theme]);
  const skin = lot.bag('skin', SKINS);
  const bright = lot.chance({ school: 0.35, casual: 0.40, smart: 0.20, medieval: 0.15, traveller: 0.35, fancy: 0.85 }[theme]);
  const hues = bright ? HAIR.bright : HAIR.natural;
  const hair = lot.fitting(bright ? 'bright' : 'natural', hues, (h) => far(h, main) > 0.42 && far(h, skin) > 0.45);
  const tips = mix(hair, bright ? lot.pick([accent, '#ffffff', '#f4d8c8']) : '#f0c9a0', lot.between(0.14, bright ? 0.42 : 0.26));
  const rare = theme === 'fancy' ? 0.35 : 0.10;
  const near = lot.chance(0.45);
  const iris = lot.chance(rare)
    ? lot.bag('rare iris', RARE_IRIS)
    : lot.fitting('iris', IRIS, ([, c]) => (near ? far(c, accent) < 0.75 : far(c, hair) > 0.70) && far(c, skin) > 0.35)[0];

  const parts = [];
  const helpers = [];
  const build = !grown ? undefined : lot.bag(`build ${who}`, female ? [undefined, 'slim', 'athletic', 'curvy', 'petite', undefined, 'stout', 'slim'] : [undefined, 'slim', 'athletic', 'muscular', undefined, 'stout', 'athletic']);
  const tall = { girl: [1.52, 1.62], boy: [1.60, 1.74], woman: [1.60, 1.76], man: [1.72, 1.88] }[who];
  parts.push(call('body', build, { height: build ? undefined : lot.between(...tall), skin }));
  // A face of its own: small steps in several measures say more than one large one.
  parts.push(call('head', '', {
    width: lot.between(0.96, 1.04), chin: lot.between(0.94, 1.06), cheeks: lot.between(0.96, 1.04), blush: female && !grown ? lot.between(0.3, 0.55) : undefined }));
  parts.push(call('nose', '', { size: lot.between(0.85, 1.15) }), call('mouth', '', { width: lot.between(...m.mouth) }));
  parts.push(call('eyes', lot.bag(`eyes ${mood} ${female}`, words(of(m.eyes)))), call('iris', iris, { light: lot.pick(['oval', 'double', 'triple', undefined, undefined]) }));
  parts.push(call('brows', lot.bag(`brows ${mood} ${female}`, words(of(m.brows)))));

  const old = theme === 'medieval' || (theme === 'traveller' && lot.chance(0.3));
  // The lists share styles: one that somebody in this batch has already waits until the others are used.
  const style = lot.fitting(`hair ${old} ${female}`, of(old ? STYLES.old : STYLES.modern), (h) => !lot.styles.has(h));
  lot.styles.add(style);
  parts.push(call('hair', style, {
    color: hair, tips, seed: Math.floor(lot.between(1, 999, 0)),
    volume: lot.chance(0.4) ? lot.between(0.85, 1.25) : undefined,
    ahoge: !old && lot.chance(0.16) ? true : undefined,
    // The hair of these two covers their gold band in places, and pieces of it are left.
    fillet: ['maiden', 'temple_braids'].includes(style) ? false : undefined,
  }));
  if (FRINGE[style] && lot.chance(0.6)) parts.push(call('bangs', lot.pick(words(FRINGE[style]))));

  const wear = (word, keys) => parts.push(call('wear', word, keys));
  const pale = mix(main, '#ffffff', 0.86);
  if (theme === 'school') {
    const top = lot.bag(`top school ${female}`, female ? ['sailor', 'blazer', 'sweater', 'sailor'] : ['blazer', 'shirt', 'sweater']);
    if (top === 'sailor') wear(top, { color: light(main) > 0.6 ? main : pale, trim: light(main) > 0.6 ? second : main });
    else wear(top, { color: top === 'shirt' ? pale : main, trim: accent });
    if (female) wear('skirt', { color: top === 'sailor' ? (light(main) > 0.6 ? second : main) : second, pattern: lot.pick(['plaid', 'hem', 'plaid', 'plain']), hem: lot.between(0.42, 0.47) });
    else wear('pants', { color: light(second) < 0.55 ? second : mix(second, '#2a2c36', 0.6) });
    wear(female ? lot.pick(['bow', 'bow', 'tie']) : 'tie', { color: accent });
    if (female) wear('socks', { height: lot.pick(['knee', 'thigh', 'tights', 'ankle']), color: lot.pick(['#f6f6f6', '#26262e', '#26262e']) });
    wear('loafers', { color: shoes });
  } else if (theme === 'casual') {
    const top = lot.bag(`top casual ${female}`, female ? ['hoodie', 'dress', 'top', 'sweater', 'tshirt', 'dress', 'shirt', 'top'] : ['hoodie', 'top', 'tshirt', 'sweater', 'hoodie', 'shirt', 'top']);
    const neckline = lot.pick(female ? ['scoop', 'boat', 'v', 'square', 'crew'] : ['crew', 'crew', 'scoop', 'v']);
    const cut = { neckline, sleeves: lot.pick([grown ? 'none' : 'short', 'short', 0.55, 'long']) };
    if (top === 'dress') wear(top, { color: main, ...cut, hem: lot.between(0.30, 0.43), flare: lot.between(0.8, 1.4), pleats: lot.chance(0.25) ? true : undefined });
    else if (top === 'top') wear(top, { color: main, ...cut });
    else wear(top, { color: main, trim: accent, fit: top === 'hoodie' && lot.chance(0.5) ? lot.between(1.05, 1.25) : undefined });
    const low = top === 'dress' ? 'dress' : lot.bag(`low casual ${female}`, female ? ['pants', 'skirt', 'shorts', 'pants'] : ['pants', 'pants', 'shorts']);
    if (low !== 'dress') wear(low, { color: second, pattern: low === 'skirt' ? lot.pick(['plain', 'plaid']) : undefined, pleats: low === 'skirt' && lot.chance(0.4) ? false : undefined });
    // One or three stripes round the chest, or one down the side.
    if ((top === 'top' || top === 'dress') && lot.chance(0.6)) {
      const tone = Math.abs(light(second) - light(main)) > 0.18 ? second : mix(main, light(main) > 0.5 ? '#20222c' : '#ffffff', 0.7);
      const band = (y, h) => parts.push(`print("top", points=[(-181, ${y}), (181, ${y}), (181, ${(y - h).toFixed(3)}), (-181, ${(y - h).toFixed(3)})], color="${tone}")`);
      if (lot.chance(0.5)) band(0.838, 0.032);
      else for (const y of [0.845, 0.820, 0.795]) band(y, 0.012);
    }
    if (top === 'sweater' || top === 'shirt') wear('no_neckwear');
    if ((top === 'hoodie' || top === 'tshirt') && lot.chance(0.25)) wear('scarf', { color: mix(accent, second, 0.35) });
    wear('socks', { height: low === 'pants' ? 'ankle' : lot.pick(female ? ['ankle', 'knee', 'tights'] : ['ankle', 'knee']), color: low === 'pants' ? '#f4f4f4' : lot.pick(['#f6f6f6', '#2a2a32']) });
    wear(lot.pick(['sneakers', 'sneakers', 'boots']), { color: shoes });
  } else if (theme === 'smart') {
    const top = lot.bag('top smart', ['blazer', 'shirt', 'sweater', 'blazer']);
    wear(top, { color: main, trim: accent });
    if (female && lot.chance(0.45)) wear('skirt', { color: second, hem: lot.between(0.33, 0.40), flare: 0.85 }), wear('socks', { height: 'tights', color: '#2a2730' });
    else wear('pants', { color: second }), wear('socks', { height: 'ankle', color: second });
    const neck = lot.pick(female ? ['tie', 'bow', 'no_neckwear'] : ['tie', 'tie', 'no_neckwear']);
    wear(neck, neck === 'no_neckwear' ? {} : { color: accent });
    wear('loafers', { color: shoes });
    if (lot.chance(0.45)) wear('glasses');
  } else if (theme === 'medieval') {
    const gown = female && lot.chance(0.6);
    if (gown) wear('gown', { color: main, trim: accent });
    else wear('tunic', { color: main, trim: accent, hem: lot.between(0.36, 0.48) }), wear('hose', { color: second });
    wear(gown ? 'turnshoes' : lot.pick(['turnshoes', 'riding_boots']), { color: shoes });
    if (!gown && lot.chance(0.45)) carry('sword');
  } else if (theme === 'traveller') {
    // Under a coat only what is narrow: the tabard, with shorts so that knee boots have room.
    wear('tabard', { color: second, trim: accent });
    wear('shorts', { color: second });
    wear('coat', { color: main, trim: mix(main, '#15151a', 0.6), pattern: lot.pick(['flap', 'plain', 'flap']), hem: lot.between(0.14, 0.26) });
    wear('belt', { color: shoes });
    wear('socks', { height: 'thigh', color: lot.pick(['#26262e', mix(second, '#1c1c22', 0.4)]) });
    wear('boots', { height: 'knee', color: shoes, trim: accent });
    carry(lot.bag('carried', ['staff', 'sword', 'satchel']));
  } else {
    const top = lot.bag('top fancy', ['sailor', 'blazer', 'sweater', 'hoodie']);
    wear(top, { color: main, trim: top === 'sailor' ? second : accent });
    if (female) wear('skirt', { color: second, pattern: lot.pick(['plain', 'hem', 'stripes']), flare: lot.between(1.0, 1.25) }), wear('socks', { height: lot.pick(['thigh', 'tights', 'knee']), color: lot.pick(['#fbfbfd', second]) });
    else wear('pants', { color: mix(second, '#1f1f28', 0.35) });
    if (top !== 'hoodie') wear('bow', { color: accent, size: lot.between(1.0, 1.3) });
    wear(lot.pick(['loafers', 'boots']), { color: shoes });
    const crown = lot.fitting('fancy head', ['cat_ears', 'hair_bow', 'hair_bow'], (x) => x !== 'cat_ears' || style !== 'buns');
    if (female) wear(crown, crown === 'hair_bow' ? { color: accent } : {});
  }
  if (theme !== 'smart' && theme !== 'traveller' && theme !== 'medieval' && lot.chance(0.12)) wear('glasses');

  function carry(what) {
    const [code, use] = CARRIED[what](what === 'staff' ? mix(accent, '#ffffff', 0.15) : accent);
    helpers.push(code);
    parts.push(use);
  }
  const held = parts.some((p) => p.includes('hand_r'));
  let pose = lot.bag(`pose ${mood} ${female}`, words(of(m.pose)));
  // A hand that carries something hangs down, and wide clothes leave no room for hands on the hips.
  if (held || (theme === 'traveller' && pose === 'hips')) pose = held ? 'stand' : 'hip';
  if (build === 'stout' && pose === 'hips') pose = 'casual';
  const face = lot.bag(`face ${mood}`, m.face);
  const name = wish.name ?? lot.bag(`name ${who}`, words(NAMES[who]));
  return { name, id: name.toLowerCase(), who, theme, mood, build, pose, face, helpers, parts };
}

/** `count` characters from a seed. `wish` fixes theme, who or mood. */
export function draw(seed, count = 1, wish = {}) {
  const lot = dice(seed);
  const seen = new Set();
  return Array.from({ length: count }, () => {
    const d = design(lot, wish);
    while (seen.has(d.id)) d.id += '2';
    seen.add(d.id);
    return d;
  });
}

/** The design as a recipe; `at` moves the figure, `prefix` keeps the helpers of several apart. */
export function recipe(d, { at, prefix = '' } = {}) {
  const own = (s) => (prefix ? s.replace(/\b_(sword|staff|satchel)\b/g, `_${prefix}_$1`) : s);
  const keys = [`pose="${d.pose}"`, `face="${d.face}"`, ...(at ? [`at=(${at.join(',')})`] : [])];
  return `# ${d.name}: ${d.theme}, ${d.mood}\n${d.helpers.map(own).join('\n')}${d.helpers.length ? '\n' : ''}${d.id} = character("${d.who}", [\n${d.parts.map((p) => `  ${own(p)},\n`).join('')}], ${keys.join(', ')})\n`;
}

export const THEMES = Object.keys(SETS);
export const MOOD_NAMES = Object.keys(MOODS);
