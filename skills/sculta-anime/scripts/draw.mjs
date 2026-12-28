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
    /** One of a list; `last` keeps it. */
    pick(list) {
      return (this.last = list[Math.floor(next() * list.length)]);
    },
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
    ['#ffd4e4', '#ffffff', '#f07aa8', '#f07aa8'], ['#3a4a9a', '#f4f4ff', '#f0c04a', '#2c3566'], ['#fbe9a8', '#ffffff', '#f08a5a', '#d9844a'],
  ],
  street: [
    ['#2f3542', '#23262e', '#e0553f', '#f2f2f4'], ['#4b5a45', '#2c2f33', '#f0a33c', '#3a3230'], ['#2f4a8a', '#2b3040', '#f4f1ea', '#e04a3c'],
    ['#d94f45', '#2a2d38', '#fbe7c6', '#f4f4f4'], ['#8a6fb8', '#2c2a3a', '#f6d873', '#f4f2f8'], ['#20232b', '#3b3f4c', '#58d0d8', '#f0f0f4'],
    ['#e8b84a', '#37404f', '#fff6e0', '#3a4250'], ['#5a7fa8', '#34383f', '#e0704a', '#f2efe8'],
  ],
  gothic: [
    ['#221d29', '#2e2636', '#8a2438', '#1c181f'], ['#2a2230', '#3a2f42', '#8a6ac0', '#1f1a24'], ['#3a1f2a', '#221d24', '#d8c8b0', '#1d181c'],
    ['#1f2430', '#2b3242', '#8fb0d0', '#191c24'], ['#2b2b30', '#3b3a42', '#c8465a', '#1f1e22'],
  ],
  maid: [
    ['#23222b', '#ffffff', '#b8374a', '#241f24'], ['#3a2f4a', '#fff9f2', '#d8a03a', '#2a2230'], ['#5a2f38', '#fffaf4', '#e8c8b0', '#3a2024'],
    ['#2f4a5a', '#ffffff', '#e08aa0', '#24323c'], ['#e9b4c4', '#ffffff', '#d0506a', '#7a4a5a'],
  ],
  witch: [
    ['#3a2f52', '#4a3a6a', '#d08a3a', '#2c2430'], ['#232838', '#3a3050', '#e0c04a', '#221f2a'], ['#4a2a3a', '#2c2230', '#e07a9a', '#2a2026'],
    ['#2a4a4a', '#233238', '#e8c060', '#232426'], ['#e8e0f0', '#8a7ab0', '#f0a0c0', '#6a5a80'],
  ],
  kimono: [
    ['#d9566e', '#f0c75e', '#ffe3e8', '#9a6a45'], ['#2f3a6a', '#d9a53a', '#f4c6d4', '#6a4a35'], ['#3f7a68', '#e8d9a8', '#d9f0dc', '#7a5438'],
    ['#f2ece2', '#b8404a', '#e0a0a8', '#8a5a40'], ['#6a4a8a', '#e0b8d8', '#d8c8f0', '#5a4058'], ['#2a2a32', '#c23a44', '#9a9aa8', '#3a3034'],
    ['#e8a04a', '#8a3a3a', '#fff0d0', '#6a4030'], ['#8fb8d8', '#f4e6ee', '#ffffff', '#8a7060'],
  ],
  shrine: [['#fbfaf8', '#c8283a', '#e0b04a', '#9a6a45'], ['#fbfaf8', '#3a4a7a', '#c0ccea', '#6a5a50'], ['#fbf6f0', '#5a2f6a', '#e8c060', '#6a4a40'], ['#f6f4f0', '#2f5a4a', '#e8a04a', '#6a5038']],
  angel: [['#fdfcff', '#cfe0f8', '#f0d080', '#e8d8b0'], ['#fff4ee', '#f4c8b8', '#f0c050', '#e8cdb0'], ['#f4f8ff', '#a8b8e8', '#ffe07a', '#dfe4f0'], ['#2a2c38', '#3c4052', '#c8d0e8', '#20222c']],
  demon: [['#2c2030', '#4a2438', '#c8304a', '#1f1a22'], ['#3a1f2a', '#2a1a22', '#f07a4a', '#1c1418'], ['#22283a', '#2c3350', '#7aa0f0', '#181c28'], ['#e8e0ea', '#5a2a44', '#b03060', '#3a2230']],
  fairy: [['#b8e0b0', '#f4f0c0', '#f8b8c8', '#7a9a5a'], ['#c8d8f8', '#e8c8f0', '#fff0b0', '#8a9ac8'], ['#f8c8d8', '#fff0e0', '#a8d8b0', '#c88a9a'], ['#f4dc9a', '#f0a878', '#fff6e8', '#b8844a']],
};
// Animals wear what others wear.
SETS.beast = [...SETS.casual, ...SETS.fancy.slice(0, 5)];

/** Who goes to which theme, first the usual ones, and the moods that suit it (all when none is named). */
const CASTS = {
  school: 'girl boy girl boy', casual: 'girl woman boy man', street: 'boy girl man woman', smart: 'woman man', medieval: 'woman man girl boy', traveller: 'boy woman man girl',
  fancy: 'girl woman girl boy', gothic: 'girl woman man girl boy', maid: 'girl woman girl', witch: 'girl woman boy girl', kimono: 'girl woman man girl boy', shrine: 'girl woman girl',
  beast: 'girl boy girl woman', angel: 'girl boy woman', demon: 'woman girl man boy', fairy: 'girl woman girl',
};
const SUITS = {
  fancy: 'cheerful gentle shy dreamy playful', gothic: 'cool dreamy shy playful', maid: 'cheerful gentle shy cool', witch: 'playful dreamy cool gentle', shrine: 'gentle cheerful cool playful',
  beast: 'playful cheerful shy fierce', angel: 'gentle dreamy cheerful shy', demon: 'cool fierce playful', fairy: 'cheerful gentle dreamy playful', street: 'cool cheerful playful fierce dreamy',
};
/** How often hair has a colour nobody is born with. */
const BRIGHT = { school: 0.35, casual: 0.40, street: 0.55, smart: 0.20, medieval: 0.15, traveller: 0.35, fancy: 0.85, gothic: 0.45, maid: 0.55, witch: 0.65, kimono: 0.35, shrine: 0.40, beast: 0.50, angel: 0.45, demon: 0.60, fairy: 0.90 };
/** How often one of them is an elf. */
const ELVES = { fairy: 0.6, medieval: 0.15, traveller: 0.2, witch: 0.2 };
/** One round of the lot: nothing comes twice before all of it has come. */
const ROUND = 'school casual street fancy medieval kimono smart beast traveller gothic witch maid casual shrine angel demon fairy street medieval'.split(' ');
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
  cheerful: { heads: 'merry lively doll soft kind sunny round broad', eyes: ['round bright doe smiling idol fluffy', 'round bright simple almond'], brows: ['high arched ribbon bow', 'natural arched straight'], face: ['happy', 'smile', 'laugh', 'grin'], pose: ['wave peace relaxed', 'wave casual relaxed'], mouth: [1.0, 1.2] },
  gentle: { heads: 'gentle doll soft plain kind simple quiet broad', eyes: ['gentle droopy doe smiling lady', 'droopy hooded almond simple'], brows: ['soft gentle wistful round', 'soft gentle natural'], face: ['smile', 'relaxed', 'calm'], pose: ['relaxed stand', 'relaxed casual'], mouth: [0.9, 1.1] },
  cool: { heads: 'elegant keen mature sharp serious fine poised', eyes: ['sharp elegant siren phoenix regal upturned', 'sharp stern blade narrow hero'], brows: ['straight tapered leaf angled', 'straight stern slash flat'], face: ['calm', 'smug', 'calm', 'relaxed'], pose: ['hips stand hip', 'casual stand hip'], mouth: [0.85, 1.0] },
  fierce: { heads: 'feline sharp keen lively strong serious', eyes: ['cat fox upturned vixen', 'hero stern blade serpent'], brows: ['angled sharp slash', 'fierce angled thick slash'], face: ['calm', 'angry', 'grin'], pose: ['hips stand hip', 'strong casual stand'], mouth: [0.95, 1.15] },
  shy: { heads: 'doll gentle plain soft simple quiet sunny', eyes: ['doe droopy round doll', 'droopy round simple'], brows: ['wistful worried comma', 'worried soft'], face: ['shy', 'calm'], pose: ['stand relaxed', 'stand relaxed'], mouth: [0.8, 0.95] },
  dreamy: { heads: 'gentle mature soft doll poised fine quiet', eyes: ['sleepy languid magical doll', 'sleepy languid hooded'], brows: ['thin high round', 'natural flat'], face: ['relaxed', 'calm'], pose: ['relaxed stand', 'relaxed stand'], mouth: [0.85, 1.0] },
  playful: { heads: 'feline lively merry sharp round broad strong', eyes: ['vixen sly cat bambi diva', 'sly fox upturned'], brows: ['arched bow leaf', 'arched slit corner'], face: ['wink', 'smug', 'pout', 'grin'], pose: ['peace hips hip', 'casual wave hip'], mouth: [1.0, 1.2] },
};
const words = (s) => s.split(' ');
/** Faces for everybody; `little`, a child's, is left to those who ask for it. */
const HEADS = words('soft plain sharp lively doll keen mature elegant feline merry gentle quiet kind strong broad serious simple sunny poised round fine');
/** Those that are whole, for women and girls and for men and boys: eyes, brows, nose and mouth come with them. */
const PEOPLE = ['simple sunny poised round fine', 'quiet kind strong broad serious'].map(words);
const STYLES = {
  modern: ['bob long hime wavy messy twin_tails low_twin ponytail buns braid twin_braids half_up wolf curly', 'short messy spiky undercut slick wolf curly short messy'].map(words),
  old: ['crown_braid maiden temple_braids long_braids coazzone valkyrie shieldmaiden braided_bun loop_braids princess florentine half_up braid', 'page norman viking suebian squire messy wolf slick'].map(words),
};
/** Hairstyles that stand in the way of what is worn on the head. */
const CROWDED = {
  hat: 'buns ponytail half_up twin_tails valkyrie suebian crown_braid braided_bun loop_braids shieldmaiden', headphones: 'buns twin_tails', ears: 'buns', horns: 'buns', cat_ears: 'buns', headband: 'buns crown_braid', halo: '', flower: 'buns',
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
  // Whoever is asked for goes to a theme that has one of them.
  const theme = wish.theme ?? lot.fitting('theme', ROUND, (t) => !wish.who || CASTS[t].split(' ').includes(wish.who));
  const who = wish.who ?? lot.bag(`who ${theme}`, CASTS[theme].split(' '));
  const female = who === 'girl' || who === 'woman';
  const grown = who === 'woman' || who === 'man';
  const of = (pair) => pair[female ? 0 : 1];
  const mood = wish.mood ?? lot.fitting('mood', Object.keys(MOODS), (x) => !SUITS[theme] || SUITS[theme].split(' ').includes(x));
  const m = MOODS[mood];

  // Colours first: a planned set, then skin and hair that stand out from it and from each other.
  const [main, second, accent, shoes] = lot.bag(`set ${theme}`, SETS[theme]);
  const skin = lot.bag('skin', SKINS);
  const bright = lot.chance(BRIGHT[theme]);
  const hues = bright ? HAIR.bright : HAIR.natural;
  const hair = lot.fitting(bright ? 'bright' : 'natural', hues, (h) => far(h, main) > 0.42 && far(h, skin) > 0.45);
  const tips = mix(hair, bright ? lot.pick([accent, '#ffffff', '#f4d8c8']) : '#f0c9a0', lot.between(0.14, bright ? 0.42 : 0.26));
  const rare = ['fancy', 'witch', 'fairy', 'demon', 'angel'].includes(theme) ? 0.35 : 0.10;
  const near = lot.chance(0.45);
  const iris = lot.chance(rare)
    ? lot.bag('rare iris', RARE_IRIS)
    : lot.fitting('iris', IRIS, ([, c]) => (near ? far(c, accent) < 0.75 : far(c, hair) > 0.70) && far(c, skin) > 0.35)[0];

  const parts = [];
  const helpers = [];
  const build = !grown ? undefined : lot.bag(`build ${who}`, female ? [undefined, 'slim', 'athletic', 'curvy', 'petite', undefined, 'stout', 'slim'] : [undefined, 'slim', 'athletic', 'muscular', undefined, 'stout', 'athletic']);
  const tall = { girl: [1.52, 1.62], boy: [1.60, 1.74], woman: [1.60, 1.76], man: [1.72, 1.88] }[who];
  parts.push(call('body', build, { height: build ? undefined : lot.between(...tall), skin }));
  // A face of its own: one of the finished heads, then small steps in several measures, which say more than one large one.
  // The bag is one for the whole batch: nobody gets a face again before the others have been given.
  const head = lot.fitting('head', HEADS, (h) => words(m.heads).includes(h) && !PEOPLE[female ? 1 : 0].includes(h));
  const whole = PEOPLE.flat().includes(head);
  parts.push(call('head', head === 'soft' ? '' : head, {
    ...(whole ? {} : { width: lot.between(0.95, 1.05), chin: lot.between(0.91, 1.09), cheeks: lot.between(0.95, 1.05), jaw: female ? undefined : lot.between(0.94, 1.12), point: lot.chance(0.45) ? lot.between(0.2, 0.75) : undefined }),
    elf: lot.chance(ELVES[theme] ?? 0) ? lot.between(0.8, 1.35) : undefined,
    blush: female && !grown ? lot.between(0.3, 0.55) : undefined }));
  const lips = who === 'woman' ? lot.chance(0.55) : female && ['gothic', 'demon', 'fancy'].includes(theme) && lot.chance(0.3);
  const rouge = lips ? mix(lot.pick(['#c8505a', '#b8405a', '#d87078', '#a03848', '#c86a60']), skin, lot.between(0.10, 0.45)) : undefined;
  if (!whole) parts.push(call('nose', '', { size: lot.between(0.82, 1.20) }));
  if (!whole || rouge) parts.push(call('mouth', '', { width: whole ? undefined : lot.between(...m.mouth), lips: rouge }));
  // One in twenty-five has eyes of two colours.
  const other = lot.chance(0.04) ? lot.pick(IRIS.filter(([n]) => n !== iris))[0] : undefined;
  // Some keep the eyes, lashes and brows that came with the head.
  const own = whole || (head !== 'soft' && lot.chance(0.3));
  parts.push(call('eyes', own ? '' : lot.bag(`eyes ${mood} ${female}`, words(of(m.eyes))), { gap: lot.between(0.98, 1.03), height: !whole && lot.chance(0.5) ? lot.between(0.93, 1.07) : undefined, tilt: !whole && lot.chance(0.4) ? lot.between(-2, 3, 1) : undefined }), call('iris', iris, { left: other, light: lot.pick(['oval', 'double', 'triple', undefined, undefined]) }));
  if (!own) parts.push(call('brows', lot.bag(`brows ${mood} ${female}`, words(of(m.brows)))));

  // What is worn on the head comes before the hair: not every style goes under a hat.
  const crown = headwear();
  const old = theme === 'medieval' || (theme === 'traveller' && lot.chance(0.3));
  const crowded = words(CROWDED[crown?.[0]] ?? '').filter(Boolean);
  // The lists share styles: one that somebody in this batch has already waits until the others are used.
  const styles = of(old ? STYLES.old : STYLES.modern).filter((h) => !crowded.includes(h));
  const style = lot.fitting(`hair ${old} ${female} ${crowded.length > 0 ? crown[0] : ''}`, styles, (h) => !lot.styles.has(h));
  lot.styles.add(style);
  parts.push(call('hair', style, {
    color: hair, tips, seed: Math.floor(lot.between(1, 999, 0)),
    volume: lot.chance(0.4) ? lot.between(0.85, 1.25) : undefined,
    ahoge: !old && crown?.[0] !== 'hat' && lot.chance(0.16) ? true : undefined,
    // The hair of these two covers their gold band in places, and pieces of it are left.
    fillet: ['maiden', 'temple_braids'].includes(style) ? false : undefined,
  }));
  if (FRINGE[style] && lot.chance(0.6)) parts.push(call('bangs', lot.pick(words(FRINGE[style]))));
  // Long hair with a second colour from the shoulders down.
  if (bright && !old && lot.chance(0.12)) {
    const y = lot.between(0.15, 0.45);
    parts.push(call('dye', '', { y, color: hair }), call('dye', '', { y: Number((y - lot.between(0.35, 0.6)).toFixed(2)), color: mix(accent, '#ffffff', 0.15) }));
  }
  marks();

  function wear(word, keys = {}) {
    parts.push(call('wear', word, keys));
  }
  const pale = mix(main, '#ffffff', 0.86);
  const dim = (c, t = 0.5) => mix(c, '#15151c', t);
  const socks = (height, color) => wear('socks', height === 'none' ? { height } : { height, color });
  const DRESS = {
    school() {
      const top = lot.bag(`top school ${female}`, female ? ['sailor', 'blazer', 'sweater', 'cardigan', 'sailor', 'vest'] : ['blazer', 'shirt', 'sweater', 'cardigan', 'vest']);
      if (top === 'sailor') wear(top, { color: light(main) > 0.6 ? main : pale, trim: light(main) > 0.6 ? second : main, sleeves: lot.chance(0.3) ? lot.pick(['short', 'puff']) : undefined });
      else if (top === 'cardigan' || top === 'vest') wear('shirt', { color: '#fbfbfd', sleeves: top === 'vest' && female && lot.chance(0.4) ? 'puff' : undefined });
      else wear(top, { color: top === 'shirt' ? pale : main, trim: accent, pattern: top === 'sweater' && lot.chance(0.3) ? 'argyle' : undefined });
      if (female) wear('skirt', { color: top === 'sailor' ? (light(main) > 0.6 ? second : main) : second, pattern: lot.pick(['plaid', 'hem', 'plaid', 'plain']), hem: lot.between(0.42, 0.47) });
      else wear('pants', { color: light(second) < 0.55 ? second : mix(second, '#2a2c36', 0.6), pattern: lot.chance(0.2) ? 'plaid' : undefined });
      wear(female ? lot.pick(['bow', 'bow', 'tie']) : 'tie', { color: accent });
      if (top === 'cardigan' || top === 'vest') wear(top, { color: main, trim: top === 'vest' ? accent : mix(main, '#ffffff', 0.25) });
      if (female) socks(lot.pick(['knee', 'thigh', 'tights', 'ankle']), lot.pick(['#f6f6f6', '#26262e', '#26262e']));
      wear('loafers', { color: shoes });
    },
    casual() {
      const top = lot.bag(`top casual ${female}`, female ? ['hoodie', 'dress', 'top', 'sweater', 'tshirt', 'dress', 'shirt', 'top'] : ['hoodie', 'top', 'tshirt', 'sweater', 'hoodie', 'shirt', 'top']);
      const neckline = lot.pick(female ? ['scoop', 'boat', 'v', 'square', 'crew'] : ['crew', 'crew', 'scoop', 'v']);
      const cut = { neckline, sleeves: lot.pick([grown ? 'none' : 'short', 'short', 0.55, 'long', ...(female ? ['puff'] : [])]) };
      const open = ['top', 'dress', 'tshirt'].includes(top) && lot.chance(0.35);
      const print = top === 'hoodie' || (top === 'sweater' && !lot.chance(0.5)) || lot.chance(0.5)
        ? {}
        : { pattern: { sweater: 'argyle', shirt: lot.pick(['plaid', 'stripes', 'gingham']), tshirt: 'stripes' }[top] ?? lot.pick(female ? ['flowers', 'dots', 'gingham', 'stripes', 'hearts'] : ['stripes', 'plaid']), ink: Math.abs(light(second) - light(main)) > 0.2 ? second : mix(main, light(main) > 0.5 ? '#3a3038' : '#ffffff', 0.55) };
      if (top === 'dress') wear(top, { color: main, ...cut, ...print, hem: lot.between(0.30, 0.43), flare: lot.between(0.8, 1.4), pleats: !print.pattern && lot.chance(0.25) ? true : undefined });
      else if (top === 'top') wear(top, { color: main, ...cut, ...print });
      else wear(top, { color: main, trim: accent, ...print, fit: top === 'hoodie' && lot.chance(0.5) ? lot.between(1.05, 1.25) : undefined });
      const low = top === 'dress' ? 'dress' : lot.bag(`low casual ${female}`, female ? ['pants', 'skirt', 'shorts', 'pants'] : ['pants', 'pants', 'shorts']);
      if (low !== 'dress') {
        const plain = low === 'skirt' && lot.chance(0.4);
        const pattern = low === 'skirt' && !print.pattern ? lot.pick(plain ? ['plain', 'flowers', 'dots'] : ['plain', 'plaid']) : undefined;
        wear(low, { color: second, pattern, pleats: plain ? false : undefined });
      }
      // One or three stripes round the chest.
      if ((top === 'top' || top === 'dress') && !print.pattern && !open && lot.chance(0.4)) {
        const tone = Math.abs(light(second) - light(main)) > 0.18 ? second : mix(main, light(main) > 0.5 ? '#20222c' : '#ffffff', 0.7);
        const band = (y, h) => parts.push(`print("top", points=[(-181, ${y}), (181, ${y}), (181, ${(y - h).toFixed(3)}), (-181, ${(y - h).toFixed(3)})], color="${tone}")`);
        if (lot.chance(0.5)) band(0.838, 0.032);
        else for (const y of [0.845, 0.820, 0.795]) band(y, 0.012);
      }
      if (top === 'sweater' || top === 'shirt') wear('no_neckwear');
      if (open) wear(lot.pick(['cardigan', 'cardigan', 'jacket']), lot.last === 'jacket' ? { kind: 'denim' } : { color: accent, trim: undefined });
      else if ((top === 'hoodie' || top === 'tshirt') && lot.chance(0.25)) wear('scarf', { color: mix(accent, second, 0.35) });
      if (top === 'dress' && !open && lot.chance(0.35)) wear(...lot.pick([['ribbon', { at: 'waist', color: accent }], ['buttons', { color: accent }], ['pockets', {}], ['sash', { color: accent, at: 'side' }]]));
      if (low === 'shorts' || low === 'dress' ? lot.chance(0.25) : false) wear('sandals', { color: shoes, trim: dim(accent, 0.2) }), socks('none');
      else socks(low === 'pants' ? 'ankle' : lot.pick(female ? ['ankle', 'knee', 'tights'] : ['ankle', 'knee']), low === 'pants' ? '#f4f4f4' : lot.pick(['#f6f6f6', '#2a2a32'])), wear(lot.pick(['sneakers', 'sneakers', 'boots']), { color: shoes });
      if (who === 'woman' && !open && lot.chance(0.3)) wear('necklace', {});
    },
    street() {
      const tee = light(main) > 0.6 ? dim(main, 0.75) : lot.pick(['#f6f4f0', mix(accent, '#ffffff', 0.6)]);
      const kind = lot.bag('jacket', ['bomber', 'varsity', 'denim', 'bomber', 'varsity']);
      const inner = lot.pick(['tshirt', 'top', 'tshirt']);
      const print = lot.chance(0.35) ? { pattern: 'stripes', ink: accent } : {};
      wear(inner, inner === 'top' ? { color: tee, neckline: 'crew', sleeves: 'short', ...print } : { color: tee, trim: accent, ...print });
      const low = lot.bag(`low street ${female}`, female ? ['shorts', 'skirt', 'pants', 'shorts'] : ['pants', 'pants', 'shorts']);
      wear(low, { color: second, flare: low === 'pants' ? lot.between(1.0, 1.35) : undefined });
      wear('jacket', { kind, ...(kind === 'denim' ? {} : { color: main, trim: kind === 'varsity' ? (light(main) > 0.6 ? second : '#f4f1ea') : accent }), fit: lot.chance(0.4) ? lot.between(1.1, 1.3) : undefined });
      socks(low === 'pants' ? 'ankle' : lot.pick(female ? ['knee', 'thigh', 'ankle'] : ['ankle', 'knee']), lot.pick(['#f6f6f6', '#23232b']));
      wear(lot.pick(['sneakers', 'sneakers', 'boots']), { color: shoes });
      if (female && lot.chance(0.4)) wear('choker', {});
    },
    smart() {
      const top = lot.bag('top smart', ['blazer', 'shirt', 'vest', 'sweater', 'blazer', 'cardigan', 'vest']);
      const layer = top === 'vest' || top === 'cardigan';
      wear(layer ? 'shirt' : top, layer ? { color: lot.pick(['#fbfbfd', pale]) } : { color: main, trim: accent });
      if (female && lot.chance(0.45)) wear('skirt', { color: second, hem: lot.between(0.33, 0.40), flare: 0.85 }), socks('tights', '#2a2730');
      else wear('pants', { color: second }), socks('ankle', second);
      const neck = lot.pick(female ? ['tie', 'bow', 'no_neckwear'] : ['tie', 'tie', 'no_neckwear']);
      wear(neck, neck === 'no_neckwear' ? {} : { color: accent });
      if (layer) wear(top, { color: main, trim: top === 'vest' ? '#d8c27a' : mix(main, '#ffffff', 0.2) });
      wear('loafers', { color: shoes });
      if (lot.chance(0.45)) wear('glasses');
      if (female && lot.chance(0.5)) wear('earrings', { kind: lot.pick(['drops', 'hoops', 'studs']), trim: accent });
      if (top === 'vest' && !female && lot.chance(0.4)) wear('gloves');
    },
    medieval() {
      const gown = female && lot.chance(0.6);
      if (gown) wear('gown', { color: main, trim: accent });
      else wear('tunic', { color: main, trim: accent, hem: lot.between(0.36, 0.48) }), wear('hose', { color: second });
      wear(gown ? 'turnshoes' : lot.pick(['turnshoes', 'riding_boots']), { color: shoes });
      const cloak = !gown && lot.chance(0.45);
      if (cloak) wear('cape', { color: lot.pick([second, dim(accent, 0.45), dim(main, 0.35)]), trim: dim(second, 0.5), hem: lot.between(0.12, 0.34) });
      if (!gown && lot.chance(0.45)) carry('sword'), lot.chance(0.6) && wear('gloves', { color: shoes, trim: mix(shoes, '#ffffff', 0.15) });
      if (gown && lot.chance(0.4)) wear('necklace', { trim: lot.pick(['#c02a40', '#2f6ab0', '#2f8a5a']) });
    },
    traveller() {
      if (lot.chance(0.35)) {
        // A knight errant: a tunic under a long cape.
        wear('tunic', { color: main, trim: accent }), wear('hose', { color: second }), wear('riding_boots', { color: shoes });
        wear('cape', { color: second, trim: dim(main, 0.45), hem: lot.between(0.10, 0.24), flare: lot.between(0.9, 1.3) }), wear('gloves', { color: shoes, trim: mix(shoes, '#ffffff', 0.15) });
      } else {
        // Under a coat only what is narrow: the tabard, with shorts so that knee boots have room.
        wear('tabard', { color: second, trim: accent }), wear('shorts', { color: second });
        wear('coat', { color: main, trim: mix(main, '#15151a', 0.6), pattern: lot.pick(['flap', 'plain', 'flap']), hem: lot.between(0.14, 0.26) });
        wear('belt', { color: shoes });
        socks('thigh', lot.pick(['#26262e', mix(second, '#1c1c22', 0.4)]));
        wear('boots', { height: 'knee', color: shoes, trim: accent });
      }
      carry(lot.bag('carried', ['staff', 'sword', 'satchel']));
    },
    fancy() {
      if (!female || lot.chance(0.3)) {
        const top = lot.bag('top fancy', ['sailor', 'blazer', 'sweater', 'hoodie']);
        wear(top, { color: main, trim: top === 'sailor' ? second : accent });
        if (female) wear('skirt', { color: second, pattern: lot.pick(['plain', 'hem', 'stripes', 'hearts', 'stars']), flare: lot.between(1.0, 1.25) }), socks(lot.pick(['thigh', 'tights', 'knee']), lot.pick(['#fbfbfd', second]));
        else wear('pants', { color: mix(second, '#1f1f28', 0.35) });
        if (top !== 'hoodie') wear('bow', { color: accent, size: lot.between(1.0, 1.3) });
      } else {
        const full = lot.chance(0.5);
        const lace = light(main) > 0.8 ? second : '#ffffff';
        wear('dress', { color: main, sleeves: 'puff', neckline: lot.pick(['sweetheart', 'square', 'scoop']), hem: full ? lot.between(0.42, 0.45) : lot.between(0.38, 0.43), flare: lot.between(1.2, 1.5), pattern: !full && lot.chance(0.35) ? lot.pick(['hearts', 'stars', 'dots']) : undefined, ink: !full ? mix(main, '#ffffff', 0.6) : undefined });
        wear('ruffles', { at: full ? 'tiers' : 'hem', color: lace, size: full ? 1.2 : lot.between(0.9, 1.4) });
        if (lot.chance(0.6)) wear('ruffles', { at: 'neck', color: lace, size: 0.7 });
        wear('sash', { color: accent, at: lot.pick(['back', 'back', 'side']) });
        if (lot.chance(0.5)) wear('ribbon', { at: 'chest', color: accent });
        if (lot.chance(0.4)) wear('gloves', { height: lot.pick(['wrist', 'elbow']) });
        socks(lot.pick(['thigh', 'tights', 'ankle']), '#ffffff');
      }
      wear(lot.pick(['loafers', 'boots']), { color: shoes });
    },
    gothic() {
      const lace = lot.chance(0.6) ? accent : '#f2eef0';
      if (female) {
        wear('dress', { color: main, neckline: lot.pick(['crew', 'square', 'boat']), sleeves: lot.pick(['long', 'long', 'puff']), hem: lot.between(0.28, 0.42), flare: lot.between(1.0, 1.4) });
        if (lot.chance(0.7)) parts[parts.length - 1] = parts[parts.length - 1].replace('sleeves="long"', `sleeves="long", puff=${lot.between(0.5, 1.0)}`);
        wear('ruffles', { at: 'hem', color: lace, size: lot.between(1.0, 1.5) });
        for (const at of lot.pick([['cuffs', 'front'], ['neck'], ['cuffs'], ['front']])) wear('ruffles', { at, color: lace, size: at === 'neck' ? 0.8 : undefined });
        wear('sash', { color: accent, at: lot.pick(['back', 'back', 'front']) });
        socks(lot.pick(['tights', 'thigh']), lot.pick(['#201c26', '#ece8ee']));
        wear('choker', { kind: lot.pick(['plain', 'bow']), color: dim(accent, 0.35) });
      } else {
        wear('shirt', { color: lot.pick(['#f4f0ea', dim(second, 0.3)]), puff: lot.between(0.5, 1.0) });
        if (lot.chance(0.6)) wear('ruffles', { at: 'front', color: '#ffffff', size: 0.8 });
        wear('pants', { color: second }), wear('vest', { color: main, trim: accent });
        if (lot.chance(0.55)) wear('cape', { color: main, trim: accent, hem: lot.between(0.12, 0.30) });
        wear('gloves', { color: lot.pick(['#1f1d24', '#f6f4f2']) });
      }
      wear(lot.pick(['boots', 'loafers']), { color: shoes });
    },
    maid() {
      if (!female) {
        // The butler of the same house.
        wear('shirt', { color: '#fbfbfd' }), wear('pants', { color: dim(main, 0.35) }), wear(lot.pick(['tie', 'bow']), { color: accent, ...(lot.last === 'bow' ? { size: 0.8 } : {}) });
        wear('vest', { color: light(main) > 0.6 ? dim(main, 0.7) : main, trim: '#d8c27a' }), wear('gloves'), wear('socks', { height: 'ankle', color: '#26222c' }), wear('loafers', { color: '#1f1c22' });
        return;
      }
      wear('dress', { color: main, neckline: 'crew', sleeves: lot.pick(['puff', 'puff', 'long']), hem: lot.between(0.30, 0.42) });
      wear('ruffles', { at: 'hem', color: second }), wear('apron', { color: second, trim: second });
      if (lot.chance(0.5)) wear('ruffles', { at: 'cuffs', color: second, size: 0.8 });
      wear(lot.pick(['bow', 'choker']), lot.last === 'choker' ? { kind: 'bow', color: accent } : { color: accent, size: 0.8 });
      socks(lot.pick(['tights', 'thigh', 'knee']), lot.pick(['#ffffff', '#ffffff', '#26222c']));
      wear('loafers', { color: shoes });
    },
    witch() {
      if (female) {
        const starry = lot.chance(0.5);
        wear('dress', { color: main, neckline: lot.pick(['crew', 'boat', 'v']), sleeves: 'long', puff: lot.between(0.4, 1.0), hem: lot.between(0.26, 0.42), pattern: starry ? 'stars' : undefined, ink: starry ? mix(accent, main, 0.35) : undefined });
        if (!starry) wear('ruffles', { at: 'hem', color: lot.pick([accent, second]) });
        if (lot.chance(0.5)) wear('sash', { color: accent, at: 'side' });
        socks(lot.pick(['thigh', 'tights']), lot.pick(['#241f2c', mix(second, '#241f2c', 0.5)])), wear('boots', { color: shoes });
      } else wear('tunic', { color: main, trim: accent }), wear('hose', { color: shoes }), wear('riding_boots', { color: shoes });
      if (lot.chance(0.65)) wear('cape', { color: second, trim: dim(accent, 0.25), hem: lot.between(0.16, 0.34) });
      if (lot.chance(0.45)) carry('staff');
    },
    kimono() {
      const pattern = lot.bag(`cloth ${female}`, female ? ['flowers', 'flowers', 'stars', 'dots', 'stripes', 'flowers'] : ['stripes', 'plain', 'gingham']);
      wear('kimono', { color: main, trim: second, puff: female ? lot.between(0.9, 1.6) : lot.between(0.3, 0.6), pattern, ink: pattern === 'plain' ? undefined : female ? accent : mix(main, accent, 0.4) });
      wear('sandals', { color: shoes, trim: lot.pick([second, '#b8303c', dim(main, 0.3)]) });
    },
    shrine() {
      wear('kimono', { color: main, trim: '#f1ece2', puff: lot.between(0.9, 1.5) });
      wear('skirt', { color: second, hem: lot.between(0.08, 0.13), flare: lot.between(0.75, 0.95) });
      if (lot.chance(0.3)) wear('choker', { kind: 'bell', color: second });
    },
    beast() {
      if (female && lot.chance(0.35)) DRESS.fancy();
      else if (lot.chance(0.4)) DRESS.street();
      else DRESS.casual();
      if (lot.chance(0.45) && !parts.some((p) => p.includes('"choker"'))) wear('choker', { kind: 'bell' });
    },
    angel() {
      if (female) {
        wear('dress', { color: main, neckline: lot.pick(['square', 'sweetheart', 'scoop']), sleeves: lot.pick(['none', 'puff', 'none']), hem: lot.between(0.12, 0.42), flare: lot.between(0.9, 1.3) });
        wear('sash', { color: second });
        if (lot.chance(0.4)) wear('ruffles', { at: 'hem', color: second });
      } else wear('shirt', { color: main, puff: lot.between(0.3, 0.8) }), wear('pants', { color: light(main) > 0.6 ? mix(second, '#ffffff', 0.4) : second });
      wear('wings', { color: main, trim: mix(second, main, 0.3), size: lot.between(0.85, 1.15) });
      if (lot.chance(0.6)) wear('sandals', { color: shoes, trim: accent }), socks('none');
      else socks(female ? 'thigh' : 'ankle', mix(main, '#ffffff', 0.5)), wear('loafers', { color: shoes });
      if (female && lot.chance(0.4)) wear('necklace', { trim: second });
    },
    demon() {
      const dark = light(main) < 0.5;
      if (female) {
        wear('dress', { color: main, neckline: lot.pick(['v', 'sweetheart', 'square']), sleeves: lot.pick(['long', 'none', 'long']), hem: lot.between(0.26, 0.43) });
        wear('ruffles', { at: lot.pick(['hem', 'cuffs']), color: accent });
        socks(lot.pick(['thigh', 'tights']), dark ? '#1f1b22' : dim(second, 0.4));
      } else {
        wear('shirt', { color: dark ? main : dim(second, 0.2), puff: lot.between(0, 0.7) }), wear('pants', { color: second });
        wear('vest', { color: dim(second, 0.35), trim: accent });
      }
      wear('choker', { color: dim(accent, 0.55) });
      wear('wings', { kind: 'bat', trim: dim(accent, 0.35), color: dim(second, 0.4), size: lot.between(0.8, 1.05) });
      wear('tail', { kind: 'devil', color: dim(second, 0.4) });
      if (lot.chance(0.4)) wear('gloves', { color: '#221d26', height: female ? lot.pick(['elbow', 'long', 'wrist']) : 'wrist' });
      wear('boots', { color: shoes });
    },
    fairy() {
      if (!female) {
        wear('tunic', { color: main, trim: accent, hem: lot.between(0.42, 0.50) }), wear('hose', { color: mix(second, '#ffffff', 0.2) }), wear('turnshoes', { color: shoes });
        wear('wings', { kind: 'fairy', color: main, trim: accent, size: lot.between(0.85, 1.1) });
        return;
      }
      wear('dress', { color: main, neckline: lot.pick(['boat', 'sweetheart', 'scoop']), sleeves: lot.pick(['none', 'puff', 'none']), hem: lot.between(0.34, 0.45), flare: lot.between(1.1, 1.5) });
      if (lot.chance(0.6)) wear('ruffles', { at: lot.pick(['hem', 'tiers']), color: second });
      wear('ribbon', { at: lot.pick(['chest', 'waist', 'back']), color: accent });
      wear('wings', { kind: 'fairy', color: main, trim: accent, size: lot.between(0.85, 1.1) });
      if (lot.chance(0.5)) wear('barefoot');
      else wear('sandals', { color: shoes, trim: accent }), socks('none');
    },
  };
  DRESS[theme]();
  if (crown) wear(...crown);
  // Ears of a cat or a fox bring the tail.
  if (crown?.[0] === 'ears' && ['cat', 'fox'].includes(crown[1].kind)) wear('tail', { kind: crown[1].kind });
  if (['school', 'casual', 'street', 'fancy', 'beast'].includes(theme) && lot.chance(0.12)) wear('glasses');

  /** Hat, band, ears or horns, or nothing. */
  function headwear() {
    const often = (p, list) => (lot.chance(p) ? lot.pick(list) : undefined);
    const flower = ['flower', { color: mix(accent, '#ffffff', 0.35), at: lot.pick(['left', 'right']) }];
    const pins = ['hairpins', { color: accent, trim: second, at: lot.pick(['left', 'right']) }];
    const band = (kind) => ['headband', { kind, color: accent, trim: accent }];
    const phones = ['headphones', { kind: female && lot.chance(0.4) ? 'cat' : undefined, color: lot.pick(['#2c2f3a', '#f4f4f6', main]), trim: accent }];
    const cap = ['hat', { kind: 'cap', color: main, trim: light(accent) > 0.4 ? accent : '#f4f1ea' }];
    const beanie = ['hat', { kind: 'beanie', color: lot.pick([accent, second, main]), trim: '#f4f0ea' }];
    switch (theme) {
      case 'school': return often(female ? 0.4 : 0.1, female ? [pins, band('plain'), band('bow'), ['hair_bow', { color: accent }]] : [phones]);
      case 'casual': return often(0.4, female ? [['hat', { kind: 'beret', color: accent }], ['hat', { kind: 'straw', trim: accent }], beanie, pins, flower, band('bow')] : [beanie, cap]);
      case 'street': return often(0.7, [cap, beanie, phones, phones]);
      case 'smart': return female ? often(0.25, [flower, pins]) : undefined;
      case 'medieval': return often(0.25, female ? [['headband', { kind: 'flowers' }], ['hat', { kind: 'crown', size: 0.9 }], flower] : [['hat', { kind: 'crown', size: 0.95 }]]);
      case 'fancy': return female ? lot.pick([['hat', { kind: 'crown', size: 0.6 }], band('bow'), ['hair_bow', { color: accent }], ['cat_ears'], flower, ['ears', { kind: 'bunny', color: '#ffffff' }]]) : often(0.4, [['hat', { kind: 'crown', size: 0.6 }], cap]);
      case 'gothic': return female ? often(0.75, [band('bow'), ['headband', { kind: 'maid', color: main, trim: accent }], ['hat', { kind: 'crown', size: 0.6, color: '#c8c8d4' }], ['eyepatch', { color: '#26222c', trim: '#26222c', at: lot.pick(['left', 'right']) }], flower]) : often(0.6, [['hat', { kind: 'top', color: main, trim: accent }], ['eyepatch', { color: '#26222c', trim: '#26222c' }]]);
      case 'maid': return !female ? undefined : ['headband', { kind: 'maid', color: second, trim: second }];
      case 'witch': return ['hat', { kind: 'witch', color: mix(main, second, 0.3), trim: accent }];
      case 'kimono': return female ? often(0.75, [flower, flower, pins]) : undefined;
      case 'shrine': return often(0.75, [['ears', { kind: 'fox' }], ['ears', { kind: 'fox' }], flower, pins, ['ears', { kind: 'cat' }]]);
      case 'beast': return ['ears', { kind: lot.bag('beast', ['cat', 'fox', 'bunny', 'cat', 'fox', 'bear']) }];
      case 'angel': return ['halo', light(main) < 0.5 ? { color: '#8a90a8' } : {}];
      case 'demon': return ['horns', { kind: lot.bag('horns', ['demon', 'ram', 'demon', 'oni', 'dragon']) }];
      case 'fairy': return ['headband', { kind: 'flowers', color: accent, trim: mix(second, '#ffffff', 0.4) }];
      default: return undefined;
    }
  }

  /** Small things on the skin of a face, on one in three. */
  function marks() {
    const eye = mix(hair, '#2a2024', 0.4);
    if (who === 'man' && lot.chance(0.3)) parts.push(call('mark', theme === 'medieval' || theme === 'traveller' ? lot.pick(['beard', 'goatee', 'stubble']) : lot.pick(['stubble', 'stubble', 'goatee']), {}));
    if (mood === 'fierce' && !female && lot.chance(0.35)) parts.push(call('mark', 'scar', {}));
    else if (lot.chance(0.16)) parts.push(call('mark', 'mole', { x: lot.pick([0.17, -0.17, 0.09]), y: lot.pick([0.27, 0.13]) }));
    else if (lot.chance(head === 'sunny' ? 0.8 : 0.10)) parts.push(call('mark', 'freckles', {}));
    else if (['street', 'casual', 'beast'].includes(theme) && lot.chance(0.10)) parts.push(call('mark', 'bandage', {}));
    else if (theme === 'beast' && lot.chance(0.3)) parts.push(call('mark', 'whiskers', { color: eye }));
    else if (['fancy', 'fairy', 'demon'].includes(theme) && lot.chance(0.18)) parts.push(call('mark', lot.pick(['star', 'heart', 'drop', 'diamond']), { color: accent }));
  }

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
