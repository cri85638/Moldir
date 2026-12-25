import { createRequire } from 'node:module'; import { writeFileSync } from 'node:fs'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S='__S__/pelo/'; const [,, kinds='ABCD', angles='0,45,90,180', sz='520'] = process.argv;
const b = await chromium.launch({ args: ['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader'] }); const p = await b.newPage(); p.on('pageerror', e => console.log('ERR', e.message)); p.on('console', m => { if (m.type()==='error') console.log(m.text().slice(0,600)); });
await p.addInitScript(() => { window.MANUAL = true; }); await p.goto('file://'+S+'pelo.html'); await p.evaluate(() => window.ready); console.log(JSON.stringify(await p.evaluate(() => window.info)));
for (const k of kinds) { await p.evaluate(([k, z]) => { window.size(z, z * 1.25, 2); window.choose({ kind: k, act: 'quieto' }); window.step(0.5); }, [k, +sz]);
  for (const a of angles.split(',')) writeFileSync(`${S}s_${k}_${a}.png`, Buffer.from((await p.evaluate((a) => { window.look(+a, 3, [0, 1.42, 0], 0.80); window.draw(); return document.querySelector('canvas').toDataURL(); }, a)).split(',')[1], 'base64')); }
await b.close();
