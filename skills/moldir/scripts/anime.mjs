#!/usr/bin/env node
// Anime characters from recipes, with the engine in this folder: no install, no network, no keys.
//
//   node anime.mjs random [--count 6] [--seed WORD] [--theme T] [--who W] [--mood M] [--out DIR] [--files]
//   node anime.mjs make RECIPE.sculta [--out DIR] [--view V] [--size 900] [--no-file]
//   node anime.mjs parts                      every part, word and key the engine knows
//   node anime.mjs page HERO.vrm [--out F] [--poses P.json]   one HTML file to turn the model round in a
//                                             browser; poses are {"name": {"leftUpperArm": [x, y, z]}}
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { availableParallelism } from 'node:os';
import { basename, dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { deflateSync, inflateSync } from 'node:zlib';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';
import { draw, recipe, MOOD_NAMES, THEMES } from './draw.mjs';

const here = dirname(fileURLToPath(import.meta.url));

// ---- the engine ----
class Engine {
  /** Made ready to run, once for all who want one. */
  static async code() {
    // In the packed skill the engine lies beside the scripts, in the repository under wasm/.
    const file = [join(here, '../engine/sculta.wasm'), join(here, '../../../wasm/sculta.wasm')].find(existsSync);
    if (!file) throw new Error('the engine is missing: expected engine/sculta.wasm in the folder of the skill');
    return WebAssembly.compile(readFileSync(file));
  }

  static async load(code) {
    const e = new Engine();
    e.w = (await WebAssembly.instantiate(code ?? (await Engine.code()), {})).exports;
    return e;
  }

  /** Call an export; text arguments go in as pointer and length, the answer comes back as bytes. */
  call(name, ...args) {
    const held = [];
    const flat = args.flatMap((a) => {
      if (typeof a === 'number') return [a];
      const bytes = Buffer.from(a);
      if (!bytes.length) return [0, 0];
      const p = this.w.sculta_alloc(bytes.length);
      new Uint8Array(this.w.memory.buffer, p, bytes.length).set(bytes);
      held.push([p, bytes.length]);
      return [p, bytes.length];
    });
    const back = this.w[name](...flat);
    held.forEach((h) => this.w.sculta_dealloc(...h));
    this.last = back;
    const out = Buffer.from(new Uint8Array(this.w.memory.buffer, this.w.sculta_result_ptr(), this.w.sculta_result_len()));
    if (this.w.sculta_result_is_err()) throw new Error(out.toString());
    return out;
  }

  /** Run a recipe. Returns what the engine says and functions for its pictures and its file. */
  run(code) {
    const id = this.w.sculta_session_new();
    try {
      const said = JSON.parse(this.call('sculta_session_eval', id, code, 0, 1));
      const text = said.text ?? '';
      return {
        text,
        warnings: said.warnings ?? [],
        head: /head=\(([-\d.]+),([-\d.]+),([-\d.]+)\)/.exec(text)?.slice(1).map(Number),
        picture: (view, size, scene = false) => this.call('sculta_session_export_view_png', id, '', size, view, scene ? 1 : 0),
        file: (ext) => this.call('sculta_session_export', id, ext, '', 0),
        free: () => this.w.sculta_session_free(id),
      };
    } catch (e) {
      this.w.sculta_session_free(id);
      throw e;
    }
  }
}

// ---- pictures ----
function readPng(b) {
  let at = 8, w = 0, h = 0, n = 3;
  const data = [];
  while (at < b.length) {
    const len = b.readUInt32BE(at), kind = b.toString('latin1', at + 4, at + 8), body = b.subarray(at + 8, at + 8 + len);
    if (kind === 'IHDR') [w, h, n] = [body.readUInt32BE(0), body.readUInt32BE(4), body[9] === 6 ? 4 : 3];
    if (kind === 'IDAT') data.push(body);
    at += 12 + len;
  }
  const raw = inflateSync(Buffer.concat(data)), row = w * n, px = Buffer.alloc(row * h);
  for (let y = 0; y < h; y++) {
    const f = raw[y * (row + 1)];
    for (let x = 0; x < row; x++) {
      const i = y * row + x, a = x >= n ? px[i - n] : 0, u = y ? px[i - row] : 0, c = y && x >= n ? px[i - row - n] : 0;
      const p = a + u - c, [pa, pu, pc] = [Math.abs(p - a), Math.abs(p - u), Math.abs(p - c)];
      px[i] = raw[y * (row + 1) + 1 + x] + [0, a, u, (a + u) >> 1, pa <= pu && pa <= pc ? a : pu <= pc ? u : c][f];
    }
  }
  return { w, h, n, px };
}

function writePng({ w, h, px }) {
  const raw = Buffer.alloc((w * 3 + 1) * h);
  for (let y = 0; y < h; y++) {
    raw[y * (w * 3 + 1)] = 2;
    for (let x = 0; x < w * 3; x++) raw[y * (w * 3 + 1) + 1 + x] = px[y * w * 3 + x] - (y ? px[(y - 1) * w * 3 + x] : 0);
  }
  const table = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
  const chunk = (kind, body) => {
    const d = Buffer.concat([Buffer.from(kind, 'latin1'), body]);
    let c = 0xffffffff;
    for (const v of d) c = table[(c ^ v) & 255] ^ (c >>> 8);
    const out = Buffer.alloc(8);
    out.writeUInt32BE(body.length, 0);
    out.writeUInt32BE((c ^ 0xffffffff) >>> 0, 4);
    return Buffer.concat([out.subarray(0, 4), d, out.subarray(4)]);
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(w, 0);
  head.writeUInt32BE(h, 4);
  head.set([8, 2, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', head), chunk('IDAT', deflateSync(raw, { level: 6 })), chunk('IEND', Buffer.alloc(0))]);
}

const blank = (w, h) => ({ w, h, n: 3, px: Buffer.alloc(w * h * 3, 246) });

/** Copy the middle `cut` columns of a picture into a sheet. */
function paste(sheet, pic, x0, y0, cut = pic.w) {
  const from = Math.max(0, (pic.w - cut) >> 1);
  for (let y = 0; y < Math.min(pic.h, sheet.h - y0); y++) {
    for (let x = 0; x < Math.min(cut, pic.w); x++) {
      const i = (y * pic.w + from + x) * pic.n, j = ((y0 + y) * sheet.w + x0 + x) * 3;
      for (let k = 0; k < 3; k++) sheet.px[j + k] = pic.px[i + k];
    }
  }
}

// ---- commands ----
const FACE = { up: 0.075, size: 0.37 };
/** Every figure at the same scale, so that their heights compare: 2 metres of picture, and more only
 * for wings and for a hat that would not fit. */
const figure = (code, head) => {
  const all = Math.max(2, /wear\("wings"/.test(code) ? 2.45 : 0, /kind="(witch|top)"/.test(code) ? head + 0.60 : 0);
  return `iso@0,0,${(all / 2 - 0.035).toFixed(3)},${all.toFixed(3)}`;
};

/** Build one design: what is asked for of its figure, its face, its file or a view, and what the engine has to say. */
function build(engine, { code, tall, want, view, size, scene }) {
  const c = engine.run(code);
  try {
    const [x, y, z] = c.head ?? [0, 0, 0], made = {
      figure: () => c.picture(figure(code, z), tall),
      face: () => c.picture(`iso@${x},${y},${(z + FACE.up).toFixed(3)},${FACE.size}`, Math.round(tall / 2)),
      picture: () => c.picture(placed(view, c.head), size, scene),
      file: () => c.file('vrm'),
    };
    return { ...Object.fromEntries(want.map((k) => [k, made[k]()])), text: c.text, warnings: c.warnings };
  } finally {
    c.free();
  }
}

/** Close-ups placed by the engine's own points, so nobody has to work them out. */
function placed(view, head) {
  const [, what, side] = /^(face|portrait)(_side)?$/.exec(view) ?? [];
  if (!what || !head) return view;
  const [x, y, z] = head;
  return `${side ? 'iso' : 'front'}@${x},${y},${(z + (what === 'face' ? FACE.up : -0.02)).toFixed(3)},${what === 'face' ? FACE.size : 0.62}`;
}

/** Jobs as they are, or one for each thing that is wanted where there are cores to spare: everything but the
 * character itself takes as long again. */
async function spread(jobs) {
  if (jobs.length * 2 > availableParallelism()) return together(jobs);
  // Pictures share the way the cloth falls.
  const all = jobs.flatMap((job, k) => [job.want.filter((w) => w !== 'file'), job.want.filter((w) => w === 'file')].filter((w) => w.length).map((want) => ({ ...job, k, want }))), done = await together(all);
  return jobs.map((_, k) => Object.assign({}, ...done.filter((_, i) => all[i].k === k)));
}

/** Run jobs on every core; each worker has an engine of its own. */
async function together(jobs) {
  const out = new Array(jobs.length);
  let next = 0;
  const engine = await Engine.code();
  await Promise.all(Array.from({ length: Math.min(jobs.length, Math.max(1, availableParallelism()), 6) }, () => new Promise((done, fail) => {
    const w = new Worker(fileURLToPath(import.meta.url), { workerData: { build: engine } });
    let mine;
    const feed = () => (next < jobs.length ? w.postMessage(jobs[(mine = next++)]) : w.terminate().then(done));
    w.on('message', (m) => { out[mine] = m; feed(); });
    w.on('error', fail);
    feed();
  })));
  return out;
}

async function random(o) {
  const seed = o.seed ?? Math.random().toString(36).slice(2, 8);
  const count = Math.min(24, Math.max(1, Number(o.count ?? 1)));
  for (const [k, list] of [['theme', THEMES], ['mood', MOOD_NAMES], ['who', ['girl', 'boy', 'woman', 'man']]]) {
    if (o[k] && !list.includes(o[k])) throw new Error(`--${k} is one of ${list.join('|')}`);
  }
  const out = o.out ?? `anime-${seed}`;
  mkdirSync(out, { recursive: true });
  const cast = draw(seed, count, { theme: o.theme, who: o.who, mood: o.mood });
  const files = o.files || count <= 3;
  const tall = 640;
  const made = await spread(cast.map((d) => ({ code: recipe(d), tall, want: ['figure', 'face', ...(files ? ['file'] : [])] })));
  const wide = 300, per = Math.min(6, count), cell = tall + tall / 2;
  const sheet = blank(wide * per, cell * Math.ceil(count / per));
  cast.forEach((d, k) => {
    const m = made[k];
    writeFileSync(join(out, `${d.id}.sculta`), recipe(d));
    if (m.error) return console.log(`${d.id}: ERR ${m.error}`);
    const [x, y] = [(k % per) * wide, Math.floor(k / per) * cell];
    paste(sheet, readPng(Buffer.from(m.figure)), x, y, wide);
    paste(sheet, readPng(Buffer.from(m.face)), x, y + tall, wide);
    if (m.file) writeFileSync(join(out, `${d.id}.vrm`), Buffer.from(m.file));
    console.log(`${d.id}: ${d.who}, ${d.theme}, ${d.mood}${d.build ? `, ${d.build}` : ''}${m.warnings.length ? ` | ${m.warnings.join(' | ')}` : ''}`);
  });
  writeFileSync(join(out, 'sheet.png'), writePng(sheet));
  console.log(`seed ${seed} -> ${out}/sheet.png, recipes${files ? ' and .vrm' : ''} beside it`);
}

async function make(o) {
  const from = o._[0];
  if (!from) throw new Error('which recipe? node anime.mjs make hero.sculta');
  const code = from === '-' ? readFileSync(0, 'utf8') : readFileSync(from, 'utf8'), file = !o['no-file'] && !o.scene;
  const [c] = await spread([{ code, want: ['picture', ...(file ? ['file'] : [])], view: o.view ?? 'quad', size: Number(o.size ?? 900), scene: Boolean(o.scene) }]);
  if (c.error) throw new Error(c.error);
  const name = from === '-' ? 'character' : basename(from).replace(/\.[^.]+$/, '');
  const out = o.out ?? dirname(from === '-' ? '.' : from);
  mkdirSync(out, { recursive: true });
  console.log(c.text);
  c.warnings.forEach((w) => console.log(`WARN ${w}`));
  const wrote = [join(out, `${name}.png`)];
  writeFileSync(wrote[0], Buffer.from(c.picture));
  if (file) {
    wrote.push(join(out, `${name}.vrm`));
    writeFileSync(wrote[1], Buffer.from(c.file));
  }
  console.log(`-> ${wrote.join(', ')}`);
}

/** The model drawn into the frame of a picture: eyes and chin where the picture has them. For picture.py. */
async function frame(o) {
  const [w, h] = o.photo.split('x').map(Number), [ex, ey] = o.eyes.split(',').map(Number), cy = Number(o.chin.split(',')[1]);
  const engine = await Engine.load();
  let code = readFileSync(o._[0], 'utf8'), c = engine.run(code);
  const name = /^- ([^:]+): character/m.exec(c.text)?.[1];
  if (!name) throw new Error('the recipe has to end in one character(...)');
  if (Number(o.turn ?? 0)) {
    c.free();
    c = engine.run((code += `\n${name} = character(${name}, rot=${Number(o.turn)})\n`));
  }
  const at = (what) => new RegExp(`${what}=\\(([-\\d.]+),([-\\d.]+),([-\\d.]+)\\)`).exec(c.text).slice(1).map(Number);
  const [eyes, chin] = [at('eyes'), at('chin')];
  // Pixels of the picture per metre, and a square around the picture for the engine's camera.
  const scale = (cy - ey) / (eyes[2] - chin[2]), side = Math.max(w, h), size = Math.min(1600, Math.max(512, Math.round(side)));
  const x = eyes[0] + (w / 2 - ex) / scale, z = eyes[2] - (h / 2 - ey) / scale;
  const square = readPng(c.picture(`front@${x.toFixed(4)},${eyes[1]},${z.toFixed(4)},${(side / scale).toFixed(4)}`, size));
  const sheet = blank(Math.round((w * size) / side), Math.round((h * size) / side));
  const top = (size - sheet.h) >> 1;
  paste(sheet, { ...square, h: sheet.h, px: square.px.subarray(top * square.w * square.n) }, 0, 0, sheet.w);
  writeFileSync(o.out, writePng(sheet));
}

function page(o) {
  const from = o._[0];
  if (!from) throw new Error('which model? node anime.mjs page hero.vrm');
  const shell = join(here, '../engine/page.html');
  if (!existsSync(shell)) throw new Error('the page is not built here: use the packed skill, or run scripts/pack_anime_skill.mjs in the repository');
  const name = basename(from).replace(/\.[^.]+$/, '');
  const out = o.out ?? from.replace(/\.[^.]+$/, '.html');
  writeFileSync(out, readFileSync(shell, 'utf8').replace('/*NAME*/', () => name.replace(/[<&]/g, '')).replace('/*POSES*/', () => (o.poses ? JSON.stringify(JSON.parse(readFileSync(o.poses, 'utf8'))).replace(/[\\"]/g, '\\$&').replaceAll('<', '\\u003c') : '')).replace('/*MODEL*/', () => readFileSync(from).toString('base64')));
  console.log(`-> ${out}`);
}

async function main(argv) {
  const [what, ...rest] = argv;
  const o = { _: [] };
  for (let i = 0; i < rest.length; i++) {
    const key = /^--(.+)$/.exec(rest[i])?.[1];
    if (!key) o._.push(rest[i]);
    else if (['files', 'scene', 'no-file'].includes(key)) o[key] = true;
    else if (rest[i + 1] === undefined) throw new Error(`--${key} needs a value`);
    else o[key] = rest[++i];
  }
  if (what === 'random') return random(o);
  if (what === 'make') return make(o);
  if (what === 'page') return page(o);
  if (what === 'frame') return frame(o);
  if (what === 'read') return process.stdout.write((await Engine.load()).call('sculta_read_face', readFileSync(o._[0] === '-' ? 0 : o._[0], 'utf8')));
  if (what === 'parts') return process.stdout.write(`${(await Engine.load()).call('sculta_spec_topic', o._[0] ?? 'anime')}\n`);
  console.log(readFileSync(fileURLToPath(import.meta.url), 'utf8').split('\n').slice(1, 8).map((l) => l.replace(/^\/\/ ?/, '')).join('\n'));
  if (what && what !== 'help' && what !== '--help') process.exitCode = 2;
}

if (isMainThread) {
  main(process.argv.slice(2)).catch((e) => { console.error(`ERR ${e.message}`); process.exitCode = 1; });
} else if (workerData?.build) {
  const engine = Engine.load(workerData.build);
  parentPort.on('message', async (job) => {
    try {
      parentPort.postMessage(build(await engine, job));
    } catch (e) {
      parentPort.postMessage({ error: String(e.message ?? e), warnings: [] });
    }
  });
}
