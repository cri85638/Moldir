// node huesos.mjs dir nombre salida accion   medio cuerpo en malla con los huesos del busto: en reposo, en lo mas alto y en lo mas bajo de su recorrido
import { createRequire } from 'node:module'; import { createServer } from 'node:http'; import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const [,, dir, name, out, acc = 'saltar'] = process.argv, S = '__S__'; mkdirSync(out, { recursive: true });
const srv = createServer((q, s) => { if (q.url === '/') { s.setHeader('content-type', 'text/html'); return s.end('<script src="/b.js"></script>'); } s.end(readFileSync(q.url === '/b.js' ? S + '/tools/huesos.bundle.js' : dir + q.url)); }).listen(0);
const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] }), p = await b.newPage(); p.on('pageerror', (e) => console.log('ERR', e.message)); await p.goto(`http://127.0.0.1:${srv.address().port}/`); await p.waitForFunction('window.isReady'); await p.evaluate((n) => window.load(`/${n}.vrm`), name);
const save = async (n, o) => writeFileSync(`${out}/${n}.png`, Buffer.from((await p.evaluate((o) => window.shot(o), { w: 700, h: 700, tall: 0.62, ...o })).split(',')[1], 'base64'));
const track = await p.evaluate((k) => { window.start(k); const l = []; for (let i = 0; i < 180; i++) l.push(window.go(1 / 60)); return l; }, acc); const hi = track.reduce((a, x) => x[1] > a[1] ? x : a), lo = track.reduce((a, x) => x[1] < a[1] ? x : a); console.log(name, 'arriba', hi, 'abajo', lo);
await p.evaluate((k) => window.start(k), acc); await save('reposo_45', { around: 40, rest: true }); await save('reposo_90', { around: 90, rest: true });
for (const [n, x] of [['arriba', hi], ['abajo', lo]]) { await p.evaluate(([k, t]) => { window.start(k); window.go(t); }, [acc, x[0]]); await save(n + '_90', { around: 90 }); }
await b.close(); srv.close();
