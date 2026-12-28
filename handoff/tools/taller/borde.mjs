// El borde del suéter en la página: solo la prenda. node borde.mjs -> S/e/borde.png
import { open, S } from './ed.mjs'; import { writeFileSync } from 'node:fs';
const { b, p, wait } = await open({ quiet: 200, w: 1100, h: 700 });
await p.evaluate(() => window.editor.open({ v: 2, name: 'Aoi', base: 'girl', bare: false, state: { hair: { word: 'bob' }, top: { word: 'sweater' }, bottom: { word: 'skirt', color: '#7a3b4a', pattern: 'plaid' } } })); await wait(300);
const r = await p.evaluate(() => { const e = window.editor, s = e.stage, l = e.live; l.wake(); s.shade.firm = true; l.cloth.steady = true; l.cloth.slow = 0; for (let i = 0; i < 60; i++) l.pose(1 / 60); s.framed = 'own'; s.orbit.target.set(0, 0.96, 0); s.cam.position.set(0.3, 1.0, 1.05); s.orbit.update(); s.renderer.setAnimationLoop(null); const c = l.cloth; return { redes: c.nets.map((n) => n.name), sueltos: c.riders.map((r) => r.name), piezas: s.meshes.map((m) => m.name) }; }); console.log(JSON.stringify(r));
const all = {}; for (const [k, hide] of [['todo', []], ['sinfalda', ['skirt']], ['sinsueter', ['top']]]) { await p.evaluate((hide) => { const e = window.editor, c = e.live.cloth; for (const n of [...c.nets, ...c.riders]) n.mesh.visible = !hide.includes(n.name); e.stage.render(); }, hide); writeFileSync(`${S}/borde_${k}.png`, await p.locator('#stage').screenshot()); }
await b.close();
