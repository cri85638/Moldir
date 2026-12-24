// node foto.mjs '[{name,color,tips,shots:[{f,mode,around,up,tall,dy,w,h,n,act,t}]}]'
import { createRequire } from 'node:module'; import { createServer } from 'node:http'; import { readFileSync, writeFileSync } from 'node:fs';
const { chromium } = createRequire('/tmp/x.js')('playwright'); const S = '__S__', jobs = JSON.parse(process.argv[2]);
const srv = createServer((q, s) => { if (q.url === '/') { s.setHeader('content-type', 'text/html'); return s.end('<script src="/b.js"></script>'); } s.end(readFileSync(q.url === '/b.js' ? S + '/fino/foto.bundle.js' : S + '/ha' + q.url)); }).listen(0);
const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
await Promise.all(jobs.map(async (j) => { const p = await b.newPage(); p.setDefaultTimeout(0); p.on('pageerror', (e) => console.log('ERR', e.message)); p.on('console', (m) => { if (m.type() === 'error') console.log(m.text().slice(0, 900)); }); await p.goto(`http://127.0.0.1:${srv.address().port}/`); await p.waitForFunction('window.isReady'); console.log(j.name, JSON.stringify(await p.evaluate(([n, o]) => window.load(`/${n}.vrm`, o), [j.name, j])));
  if (j.tex) writeFileSync(S + '/fino/tex.png', Buffer.from((await p.evaluate(() => window.tex())).split(',')[1], 'base64'));
  for (const s of j.shots) { const t0 = Date.now(); if (s.act) await p.evaluate(([a, t]) => window.hold(a, t), [s.act, s.t]); writeFileSync(`${S}/fino/${s.f}.png`, Buffer.from((await p.evaluate((s) => window.shot(s.mode ?? 'fino', s), s)).split(',')[1], 'base64')); console.log(s.f, Date.now() - t0, 'ms'); } }));
await b.close(); srv.close();
