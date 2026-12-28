// Hoja de caras: una fila por .vrm, con la misma luz y la misma cámara. Nunca dibuja el cuerpo.
//   node caras.mjs DEPS SALIDA.png uno.vrm otro.vrm            de frente, a 45 y de perfil
//   node caras.mjs DEPS SALIDA.png --gestos uno.vrm otro.vrm   los gestos que tienen los dos
// DEPS es una carpeta aparte con: npm i three@0.170 @pixiv/three-vrm@3.7 esbuild@0.28 playwright && npx playwright install chromium
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const [where, out, ...rest] = process.argv.slice(2), gestures = rest.includes('--gestos'), files = rest.filter((f) => f !== '--gestos').map((f) => resolve(f));
if (!files.length) { console.log('uso: node caras.mjs DEPS SALIDA.png [--gestos] uno.vrm otro.vrm'); process.exit(1); }
const deps = resolve(where), need = createRequire(pathToFileURL(join(deps, 'x.js')));
let playwright; try { playwright = need('playwright'); } catch { playwright = createRequire(import.meta.url)('playwright'); }
const page = need('esbuild').buildSync({ entryPoints: [join(dirname(fileURLToPath(import.meta.url)), 'caras.js')], bundle: true, write: false, format: 'iife', nodePaths: [join(deps, 'node_modules')], logLevel: 'error' }).outputFiles[0].contents;
const server = createServer((q, r) => { const f = /^\/(\d+)\.vrm$/.exec(q.url); f ? r.end(readFileSync(files[f[1]])) : q.url === '/page.js' ? r.end(page) : r.setHeader('content-type', 'text/html').end('<!doctype html><meta charset="utf-8"><script src="page.js"></script>'); }).listen(0);
await new Promise((go) => server.on('listening', go));
const browser = await playwright.chromium.launch({ args: ['--enable-unsafe-swiftshader'] }), p = await browser.newPage();
p.on('pageerror', (e) => console.log('ERROR', e.message)); p.on('console', (m) => m.type() === 'error' && !/favicon|404/.test(m.text()) && console.log('consola:', m.text().slice(0, 200)));
await p.goto(`http://localhost:${server.address().port}/`); await p.waitForFunction('window.ready');
const views = gestures ? ['', 'happy', 'angry', 'sad', 'surprised', 'aa', 'blink'].map((g) => [0, g, g || 'reposo']) : [[0, '', 'de frente'], [45, '', '45 grados'], [90, '', 'de perfil']], rows = [];
for (const [i, f] of files.entries()) {
  const cells = [];
  for (const [turn, gesture, label] of views) {
    const s = await p.evaluate(([u, t, g]) => shot(u, t, g), [`${i}.vrm`, turn, gesture]);
    if (!cells.length) console.log(basename(f), 'dibuja:', s.seen.join(' '));
    cells.push({ label: s.known ? label : `${label}: no lo tiene`, picture: s.picture });
  }
  rows.push({ title: basename(f), cells });
}
const image = await p.evaluate(([r, t]) => sheet(r, t), [rows, 'Caras de anime-body: "3D model: anime-body (Model Data Terms 1.0)" https://github.com/aigamedev916/anime-body']);
writeFileSync(out, Buffer.from(image.split(',')[1], 'base64')); await browser.close(); server.close(); console.log('hoja en', resolve(out));
