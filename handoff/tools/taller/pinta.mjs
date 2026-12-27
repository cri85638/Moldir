// Painting as a person does it: strokes on the hoodie, a sticker, bucket, eraser, layers, flat view, undo; then the picture must be the one the recipe gives.
import { open } from './ed.mjs';
const { b, p, go, shot, errors, wait } = await open(); const st = () => p.evaluate(() => { const e = window.editor; return { on: e.paint.on, at: e.paint.at, layers: e.paint.all.map((l) => `${l.on}/${l.name}:${l.ops.map((o) => o.do).join(',')}`), note: document.querySelector('#note').textContent, hist: e.at }; });
const drag = async (pts, steps = 5) => { await p.mouse.move(...pts[0]); await p.mouse.down(); for (const q of pts.slice(1)) await p.mouse.move(...q, { steps }); await p.mouse.up(); await wait(150); };
await go('ropa', 'arriba'); await p.click('.pick:text-is("Sudadera")'); await wait(); await go('texturas', 'pintar'); await wait(500); console.log('entra', JSON.stringify(await st()));
let t = Date.now(); await drag([[440, 300], [470, 330], [500, 300], [530, 330], [560, 300]]); console.log('trazo', Date.now() - t, 'ms', JSON.stringify(await st()));
await p.keyboard.press('s'); await p.click('.pick.shape[title="Gato"]'); await p.mouse.move(505, 260); await p.waitForTimeout(200); await p.mouse.down(); await p.mouse.up(); await wait(200); console.log('gato', JSON.stringify(await st())); await shot('t1');
// The skirt: a tap chooses it, a layer is made at the first stroke.
await p.keyboard.press('v'); await p.mouse.click(505, 450); await wait(300); console.log('falda', JSON.stringify(await st())); await p.keyboard.press('b'); await p.evaluate(() => { window.editor.paint.color = '#f2c14e'; }); await drag([[440, 470], [505, 480], [570, 470]]); await p.keyboard.press('e'); await drag([[505, 460], [505, 500]]); console.log('falda pintada', JSON.stringify(await st())); await shot('t2');
await p.keyboard.press('u'); await wait(500); await shot('t3'); await p.keyboard.press('u');
await p.keyboard.press('Control+z'); await wait(); await p.keyboard.press('Control+z'); await wait(); console.log('deshacer 2', JSON.stringify(await st())); await shot('t4');
await p.keyboard.press('Control+Shift+z'); await wait(); await p.keyboard.press('Control+Shift+z'); await wait(); console.log('rehacer 2', JSON.stringify(await st()));
// What is on the screen against what a fresh engine makes from the recipe.
console.log('igual que la receta', await p.evaluate(async () => { const e = window.editor, sum = (d) => { let h = 0; for (let i = 0; i < d.length; i += 7) h = (Math.imul(h, 31) + d[i]) | 0; return h; }, own = Object.fromEntries(e.stage.pieces.map((q) => [q.name, sum(e.stage.pixels(q.name).data)])); const r = await e.engine.ask({ do: 'again' }); await e.show(r); const now = Object.fromEntries(e.stage.pieces.map((q) => [q.name, sum(e.stage.pixels(q.name).data)])); return Object.keys(own).filter((k) => own[k] !== now[k]).join(',') || 'si'; }));
console.log(errors.length, 'errores'); await b.close();
