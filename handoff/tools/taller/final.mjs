// La luz nueva de la página y la foto final, con un personaje vestido:
//   node final.mjs [vista]   vista: todo | bust | falda       -> S/e/final_pagina.png, final_foto.png
import { open, S } from './ed.mjs'; import { writeFileSync } from 'node:fs';
const { b, p, errors, wait, go } = await open({ quiet: 300 }), view = process.argv[2] ?? 'todo', T = Date.now();
const doc = { v: 2, name: 'Aoi', base: 'girl', bare: false, state: { hair: { word: 'twin_tails', color: '#eec05a', tips: '#f29a86' }, top: { word: 'sweater' }, bottom: { word: 'skirt', color: '#7a3b4a', pattern: 'plaid' } }, ...(process.argv[3] ? JSON.parse(process.argv[3]) : {}) };
await p.evaluate((d) => window.editor.open(d), doc); await wait(600); await go('fotos', 'camara');
await p.evaluate(async () => { const e = window.editor; e.stage.shade.firm = true; e.stage.shade.tired = false; for (let i = 0; i < 100 && !e.stage.toons.some((t) => t.weave); i++) await new Promise((y) => setTimeout(y, 100)); });
const told = await p.evaluate(() => { const s = window.editor.stage; return { mapas: s.toons.filter((t) => t.weave).map((t) => t.name), sombra: s.key.castShadow, piezas: s.meshes.filter((m) => [m.mesh.material].flat()[0].normalMap).length }; }); console.log(JSON.stringify(told), `${Date.now() - T} ms`);
const near = { bust: [1.22, 0.9], falda: [0.8, 0.9], cara: [1.42, 0.62] }[view];
if (near) await p.evaluate(([y, d]) => { const s = window.editor.stage; s.orbit.target.set(0, y, 0); s.cam.position.set(d * 0.35 * 2.6, y + 0.05, d * 2.6); s.orbit.update(); }, near); await p.waitForTimeout(900);
const png = async (n, f) => writeFileSync(`${S}/${n}.png`, Buffer.from(await p.evaluate(f), 'base64'));
const say = `const r=new FileReader();return await new Promise(y=>{r.onload=()=>y(r.result.split(',')[1]);r.readAsDataURL(b)})`;
await png('final_pagina', `(async()=>{const e=window.editor,b=await e.photo.take(false);${say}})()`);
const t = Date.now(); await png('final_foto', `(async()=>{const e=window.editor,c=await e.photo.dark.develop(),b=await new Promise(y=>c.toBlob(y));${say}})()`); console.log('foto final', Date.now() - t, 'ms');
console.log(errors.length, 'errores'); await b.close();
