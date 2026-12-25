// film.mjs out kind level w h scale "act:start:seconds,..."
import { createRequire } from 'node:module'; import { writeFileSync, mkdirSync } from 'node:fs'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S='__S__/pelo/'; const [,, out, kind, level, w, h, sc, acts] = process.argv; mkdirSync(S+out, { recursive: true });
const b = await chromium.launch({ args: ['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader'] }); const p = await b.newPage(); p.on('pageerror', e => console.log('ERR', e.message));
await p.addInitScript(() => { window.MANUAL = true; }); await p.goto('file://'+S+'pelo.html'); await p.evaluate(() => window.ready); let n = 0;
await p.evaluate(([w, h, s]) => { window.size(w, h, s); window.look(18, 2, [0, 1.37, 0], 1.02); }, [+w, +h, +sc]);
for (const a of acts.split(',')) { const [act, t0, sec] = a.split(':'); await p.evaluate(([k, act, l, t]) => { window.choose({ kind: k, act, level: +l }); if (+t) window.step(+t); }, [kind, act, level, t0]);
  for (let i = 0; i < sec * 20; i++) writeFileSync(`${S}${out}/${String(n++).padStart(4, '0')}.jpg`, Buffer.from((await p.evaluate(() => { window.draw(); const u = document.querySelector('canvas').toDataURL('image/jpeg', 0.92); window.step(0.05); return u; })).split(',')[1], 'base64')); }
await b.close();
