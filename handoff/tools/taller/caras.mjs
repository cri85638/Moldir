// caras.mjs : the twelve faces and the ten everyday people in the editor: which are offered, that each moves the face, how much of it, and what becomes of them on another base or in an old project.
import { open } from './ed.mjs';
const { b, p, go, errors, wait, shot } = await open({ quiet: 100 }); let bad = 0; const say = (ok, t) => { if (!ok) bad++; console.log(ok ? 'bien ' : 'MAL  ', t); };
const NAMES = ['Suave', 'Natural', 'Afilada', 'Vivaz', 'De muñeca', 'De niño', 'Decidida', 'Madura', 'Elegante', 'Felina', 'Alegre', 'Dulce', 'Tranquila', 'Amable', 'Fuerte', 'Ancha', 'Seria', 'Sencilla', 'Pecosa', 'Serena', 'Redonda', 'Fina'];
const load = async (base, state) => { await p.evaluate(([base, state]) => window.editor.open({ v: 2, name: 'x', base, bare: false, state }), [base, state]); await wait(120); };
const offered = () => p.evaluate((all) => all.filter((t) => [...document.querySelectorAll('#panel .pick')].some((x) => x.textContent.trim() === t)), NAMES);
const tap = async (t) => { await p.evaluate((t) => [...document.querySelectorAll('#panel .pick')].find((x) => x.textContent.trim() === t).click(), t); await wait(120); };
const slider = () => p.evaluate(() => [...document.querySelectorAll('#panel label, #panel .row')].some((x) => /Cuánto de ese tipo/.test(x.textContent)));
// Where the points of the face are, as one number for each look.
const face = () => p.evaluate(() => { let s = 0; window.editor.stage.scene.traverse((o) => { if (o.isMesh && ['face', 'lash', 'brow'].includes([o.material].flat()[0]?.name)) { const a = o.geometry.attributes.position.array; for (let i = 0; i < a.length; i += 7) s += Math.abs(a[i]) * (1 + (i % 13)); } }); return s; });
for (const base of ['girl', 'woman', 'boy', 'man']) {
  await load(base, {}); await go('cara', 'cabeza'); const grown = ['woman', 'man'].includes(base), has = await offered(), want = NAMES.filter((n) => !(grown && n === 'De niño')); say(has.join() === want.join(), `${base}: ${has.length} caras`);
  say(!(await slider()), `${base}: sin «cuánto» en la de siempre`); const seen = new Map(); for (const n of want) { await tap(n); const f = (await face()).toFixed(4); say(!seen.has(f), `${base}, ${n}: ${f}${seen.has(f) ? ` igual que ${seen.get(f)}` : ''}`); seen.set(f, n); }
  say(await slider(), `${base}: con «cuánto»`);
}
await load('girl', { head: { word: 'little', much: 0.5, chin: 1.1 } }); await p.evaluate(() => window.editor.rebase('woman')); await wait(150); say(!(await p.evaluate(() => JSON.stringify(window.editor.doc.state))).includes('little'), 'al pasar a Mujer se quita la de niño');
await load('woman', { head: { word: 'little', chin: 1.1 } }); let s = await p.evaluate(() => window.editor.doc.state.head); say(s && !s.word && s.chin === 1.1, `un proyecto de adulta con cara de niño: ${JSON.stringify(s)}`);
await load('girl', { head: { word: 'sleek', sleek: 1, maxilla: 1, jaw: 1.05 } }); s = await p.evaluate(() => window.editor.doc.state.head); say(!s.word && !('sleek' in s) && s.jaw === 1.05, `un proyecto viejo con la estilizada: ${JSON.stringify(s)}`);
await load('girl', { head: { jaw: 1.06, blush: 0.6 } }); await go('cara', 'cabeza'); await tap('De muñeca'); s = await p.evaluate(() => window.editor.doc.state.head); say(s.word === 'doll' && s.jaw === 1.06 && s.blush === 0.6, `cambiar de cara conserva las medidas: ${JSON.stringify(s)}`);
// A whole face takes the place of single eyes and brows, keeps colours, and its freckles can be taken off like any others.
await load('girl', { head: { jaw: 1.06, blush: 0.6 }, eyes: { word: 'idol', gap: 1.03 }, brows: { word: 'dot', color: '#aa3322' }, mouth: { width: 1.3, lips: '#c8485e' } }); await go('cara', 'cabeza'); await tap('Pecosa'); s = await p.evaluate(() => window.editor.doc.state);
say(s.head.word === 'sunny' && !s.head.jaw && s.head.blush === 0.6 && !s.eyes && JSON.stringify(s.brows) === '{"color":"#aa3322"}' && JSON.stringify(s.mouth) === '{"lips":"#c8485e"}' && s.marks?.length === 1, `una cara entera: ${JSON.stringify(s)}`);
await tap('Suave'); s = await p.evaluate(() => window.editor.doc.state); say(s.head.word === 'soft' && !s.marks, `y de vuelta: ${JSON.stringify(s)}`);
await p.evaluate(() => window.editor.stage.frame('face')); await wait(700); await shot('caras');
console.log(bad, 'mal;', errors.length, 'errores'); await b.close();
