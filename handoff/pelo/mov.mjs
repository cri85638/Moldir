import { createRequire } from 'node:module'; import { writeFileSync } from 'node:fs'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S='__S__/pelo/';
const b = await chromium.launch({ args: ['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader'] }); const p = await b.newPage(); p.on('pageerror', e => console.log('ERR', e.message));
await p.addInitScript(() => { window.MANUAL = true; }); await p.goto('file://'+S+'pelo.html'); await p.evaluate(() => window.ready);
await p.evaluate(() => { window.size(360, 480, 1); window.look(20, 2, [0, 1.36, 0], 0.95); });
for (const [k, act, t0, dt] of [['E','girar',0.05,0.14],['E','saltar',0.35,0.12],['E','viento',1,0.4],['F','girar',0.05,0.14]]) {
  await p.evaluate(([k, act, t]) => { window.choose({ kind: k, act, level: 1 }); window.step(t); }, [k, act, t0]);
  for (let i = 0; i < 7; i++) { writeFileSync(`${S}m_${k}${act}_${i}.png`, Buffer.from((await p.evaluate((d) => { window.draw(); const u = document.querySelector('canvas').toDataURL(); window.step(d); return u; }, dt)).split(',')[1], 'base64')); }
}
await b.close();
