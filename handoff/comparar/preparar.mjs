// Deja en CARPETA lo que miden las demás: los archivos de anime-body 0.1.0 y nuestros cuerpos en .vrm.
//   node preparar.mjs CARPETA          Solo necesita Node 20 o más. No ejecuta nada de anime-body.
import { createHash } from 'node:crypto';
import { execFile } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { availableParallelism } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';

const out = resolve(process.argv[2] ?? ''), repo = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
if (!process.argv[2]) { console.log('uso: node preparar.mjs CARPETA'); process.exit(1); }
if (out.startsWith(repo)) { console.log('La carpeta tiene que estar fuera del repositorio: sus datos no se copian aquí.'); process.exit(1); }
mkdirSync(out, { recursive: true });
const from = 'https://github.com/aigamedev916/anime-body/releases/download/v0.1.0/', at = (n) => join(out, n);
for (const n of ['SHA256SUMS', 'body_gen.bin', 'body_convert.wasm']) {
  if (existsSync(at(n))) continue;
  const r = await fetch(from + n);
  if (!r.ok) throw new Error(`${n}: ${r.status}`);
  writeFileSync(at(n), Buffer.from(await r.arrayBuffer()));
}
const sums = readFileSync(at('SHA256SUMS'), 'utf8');
for (const n of ['body_gen.bin', 'body_convert.wasm']) {
  const own = createHash('sha256').update(readFileSync(at(n))).digest('hex');
  if (!sums.includes(`${own}  ${n}`)) throw new Error(`${n} no coincide con SHA256SUMS`);
  console.log('bien', n);
}
// La mujer sin prendas es solo para medir con números: no se dibuja ni se abre.
const bare = (more = '') => `p = character("woman", [hair("bare"), wear("no_top"), wear("no_bottom"), wear("barefoot"), wear("socks", height="none")${more}])\n`;
const all = { base: bare() };
for (const [k, v] of [['waist', 0.92], ['waist', 1.08], ['hips', 0.92], ['hips', 1.08], ['height', 1.5], ['height', 1.8]]) all[`${k}_${v}`] = bare(`, body(${k}=${v})`);
for (const n of ['sora', 'kai', 'aoi', 'rei']) all[n] = readFileSync(join(repo, 'examples/anime', `${n}.sculta`), 'utf8');
const jobs = Object.entries(all), run = promisify(execFile);
await Promise.all(Array.from({ length: Math.max(1, Math.min(4, availableParallelism() - 1)) }, async () => {
  for (let job; (job = jobs.shift());) {
    const [n, code] = job;
    writeFileSync(at(`${n}.sculta`), code);
    await run(process.execPath, [join(repo, 'bin/sculta.mjs'), 'eval', '--strict', '--out', at(`${n}.vrm`), at(`${n}.sculta`)]);
    console.log('hecho', `${n}.vrm`);
  }
}));
