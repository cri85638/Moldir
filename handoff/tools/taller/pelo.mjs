// Hair as a person does it: draws locks with the mouse, retouches one, drags a point, moves one whole, undoes.
import { open } from './ed.mjs';
const { b, p, go, shot, errors, wait } = await open(); const st = () => p.evaluate(() => { const l = window.editor.state.locks ?? {}; return { strands: (l.strands ?? []).map((t) => t.points.split(' ').length), own: l.own, chosen: [...window.editor.hair.chosen], at: window.editor.at, note: document.querySelector('#note').textContent, points: (l.strands ?? []).map((t) => t.points.slice(0, 40)) }; });
const drag = async (pts, steps = 4) => { await p.mouse.move(...pts[0]); await p.mouse.down(); for (const q of pts.slice(1)) await p.mouse.move(...q, { steps }); await p.mouse.up(); await wait(200); };
await go('pelo', 'peinado'); await p.click('.pick:text-is("Corto")'); await wait(); await go('pelo', 'mano'); await wait(400);
// Three locks from the crown down beside the face, one of them far out into the air.
await drag([[500, 170], [430, 230], [380, 330], [360, 450], [372, 560]]); console.log('uno', JSON.stringify(await st()));
await drag([[540, 165], [620, 230], [668, 330], [690, 450], [670, 580], [600, 640]]); await drag([[520, 150], [540, 90], [590, 60], [640, 80]]); console.log('tres', JSON.stringify(await st())); await shot('h1');
const cam = await p.evaluate(() => window.editor.stage.cam.position.toArray().map((x) => +x.toFixed(3)));
// Retouch the second one, further out.
await p.keyboard.press('f'); await p.evaluate(() => { window.editor.hair.chosen = new Set([1]); window.editor.hair.pose(); }); await drag([[668, 330], [720, 400], [740, 470], [690, 560]]); console.log('retocado', JSON.stringify(await st())); await shot('h2');
await p.keyboard.press('c'); await wait(200); const h = await p.evaluate(() => { const e = window.editor, r = e.stage.canvas.getBoundingClientRect(); const v = e.stage.cam.position.clone(); return e.hair.handles.map((q) => e.stage.onPage(v.clone().set(q[0], q[1], q[2])).slice(0, 2).map(Math.round)); }); console.log('puntos', JSON.stringify(h)); await shot('h3');
if (h.length > 3) { const i = Math.floor(h.length / 2); await drag([h[i], [h[i][0] + 45, h[i][1] - 25]]); console.log('punto movido', JSON.stringify(await st())); await shot('h4'); }
console.log('camara quieta', JSON.stringify(cam) === JSON.stringify(await p.evaluate(() => window.editor.stage.cam.position.toArray().map((x) => +x.toFixed(3)))));
await p.keyboard.press('Control+z'); await wait(); console.log('deshacer', JSON.stringify(await st())); await p.keyboard.press('Control+Shift+z'); await wait(); console.log('rehacer', JSON.stringify(await st())); console.log(errors.length, 'errores'); await b.close();
