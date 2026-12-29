// paso.mjs : cuánto puede separar las piernas cada prenda larga (radianes; 0.42 es el paso normal) y cómo se ve caminando. paso.mjs salida.png
import { writeFileSync } from 'node:fs';
import { open } from './ed.mjs';
const { b, p, errors, wait } = await open({ quiet: 100 }); let k = 0;
for (const [who, state] of [['woman', { top: { word: 'kimono' } }], ['girl', { top: { word: 'kimono' } }], ['woman', { top: { word: 'maxi_dress' } }]]) {
  await p.evaluate(([base, state]) => window.editor.open({ v: 2, name: 'x', base, bare: false, state }), [who, state]); await wait(1500);
  await p.evaluate(() => { const l = window.editor.live; l.wake(); l.start('caminar'); }); await wait(2500);
  for (const [n, y, d, a] of [['cuerpo', 0.85, 4.6, 0.5], ['cuello', 1.38, 0.9, 0.35]]) { const u = await p.evaluate(([y, d, a]) => { const s = window.editor.stage, c = s.cam; c.position.set(d * Math.sin(a), y, d * Math.cos(a)); c.lookAt(0, y, 0); c.updateMatrixWorld(true); s.render(); return s.renderer.domElement.toDataURL('image/png'); }, [y, d, a]); writeFileSync(`${process.argv[2]}_${n}_${k}.png`, Buffer.from(u.split(',')[1], 'base64')); }
  const r = await p.evaluate(() => ({ step: window.editor.live.step, url: (window.editor.stage.render(), window.editor.stage.renderer.domElement.toDataURL('image/png')) }));
  console.log(who, JSON.stringify(state), 'paso', r.step?.toFixed(3)); writeFileSync(`${process.argv[2]}_${k++}.png`, Buffer.from(r.url.split(',')[1], 'base64'));
}
console.log(errors.length, 'errores', errors.slice(0, 3)); await b.close();
