// node tira.mjs dir nombre "accion:t0:dt,..." n [around]  -> strips of frames S/tira_*.png
import { createRequire } from 'node:module'; import { createServer } from 'node:http'; import { readFileSync, writeFileSync } from 'node:fs'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const [,, dir, names, acts, n = '7', around = '20', tall = '0.95'] = process.argv; const S = '__S__';
const srv = createServer((q, s) => { if (q.url === '/') { s.setHeader('content-type', 'text/html'); return s.end('<script src="/b.js"></script>'); } s.end(readFileSync(q.url === '/b.js' ? S + '/tools/choque.bundle.js' : dir + q.url)); }).listen(0);
const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
for (const name of names.split(',')) { const p = await b.newPage(); p.on('pageerror', (e) => console.log('ERR', e.message)); await p.goto(`http://127.0.0.1:${srv.address().port}/`); await p.waitForFunction('window.isReady'); await p.evaluate((n) => window.load(`/${n}.vrm`), name); await p.evaluate(() => window.stage(360, 440));
  for (const a of acts.split(',')) { const [k, t0, dt] = a.split(':'); await p.evaluate(([k, t]) => { window.start(k); window.go(k, 0, t); }, [k, +t0]); for (let i = 0; i < +n; i++) writeFileSync(`${S}/tira/${name}_${k}_${i}.png`, Buffer.from((await p.evaluate(([k, t, d, a, tall]) => { const u = window.shot(a, 2, [0, 1.33, 0], tall, 'image/png'); window.go(k, t, d); return u; }, [k, +t0 + i * dt, +dt, +around, +tall])).split(',')[1], 'base64')); } await p.close(); }
await b.close(); srv.close();
