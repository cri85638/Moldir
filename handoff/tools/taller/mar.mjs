// mar.mjs : la página «Playa» del editor en las cuatro bases: conjuntos, bikinis armados, cada prenda y modelo; mide que nada falle y que Chica y Chico no reciban trajes de adultos
import { open } from './ed.mjs';
const { b, p, errors, wait, go, shot } = await open({}); const bad = [];
const say = async () => p.evaluate(() => { const d = window.editor.doc; return { base: d.base, beach: d.state.beach ?? {}, pieces: window.editor.stage.pieces.map((x) => x.name) }; });
const parts = async () => p.evaluate(() => [...document.querySelectorAll('#panel .pick')].map((x) => x.textContent));
const only = process.argv[2];
for (const base of ['girl', 'boy', 'woman', 'man'].filter((x) => !only || x === only)) {
  await p.evaluate((x) => window.editor.rebase(x), base); await go('ropa', 'playa'); const all = await parts(), grown = ['woman', 'man'].includes(base);
  const suits = ['Bikini', 'Licra', 'Neopreno', 'Traje cubierto', 'Traje de una pieza', 'Slip', 'Vestido tejido'].filter((t) => all.includes(t)); if (!grown && suits.length) bad.push(`${base}: se le ofrece ${suits}`);
  await shot(`mar_${base}_0`);
  // Un toque en cada conjunto y en cada bikini armado.
  const click = async (t, n = 0) => p.evaluate(([t, n]) => { const x = [...document.querySelectorAll('#panel .pick')].filter((x) => x.textContent === t)[n]; x?.click(); return Boolean(x); }, [t, n]);
  const sets = { girl: ['Paseo'], boy: ['Verano'], woman: ['Alberca', 'Marinero', 'De hilo, noche', 'Tejido'], man: ['Surfista'] }[base];
  for (const t of sets) { if (!await click(t)) bad.push(`${base}: no está ${t}`); await wait(80); const s = await say(); if (!Object.keys(s.beach).length) bad.push(`${base} ${t}: sin prendas`); if (t === sets[0]) { await p.evaluate(() => window.editor.stage.frame('all')); await wait(300); await shot(`mar_${base}_1`); } }
  // Cada prenda suelta, puesta desde el catálogo como lo haría un toque.
  const words = await p.evaluate(() => [...document.querySelectorAll('#panel .row.wide')].map((r) => [r.querySelector('.what')?.textContent, [...r.querySelectorAll('.pick')].map((x) => x.textContent)]));
  for (const [row, list] of words.filter(([r]) => ['Traje de baño', 'Abajo', 'Prenda entera', 'Pareo', 'Camisa o chaleco', 'Encima de todo'].includes(r))) for (const t of list.slice(1)) {
    await p.evaluate(([row, t]) => { const r = [...document.querySelectorAll('#panel .row.wide')].find((r) => r.querySelector('.what')?.textContent === row); [...r.querySelectorAll('.pick')].find((x) => x.textContent === t).click(); }, [row, t]); await wait(60);
    const s = await say(); if (!s.pieces.some((n) => !['body', 'face', 'hair', 'neck'].includes(n))) bad.push(`${base} ${row} ${t}: sin ropa`);
  }
  await p.evaluate(() => { window.editor.edit((s) => { delete s.beach; }, { done: true }); window.editor.draw(); }); await wait(60);
}
// De Mujer con bikini a Chica: el traje se quita solo.
if (!only) { await p.evaluate(() => window.editor.rebase('woman')); await go('ropa', 'playa'); await p.evaluate(() => [...document.querySelectorAll('#panel .pick')].find((x) => x.textContent === 'Fresas').click()); await wait(); await p.evaluate(() => window.editor.rebase('girl')); await wait(); const s = await say(); if (s.beach.suit || s.beach.low || s.pieces.some((n) => /^swim/.test(n)) || !s.pieces.includes('top')) bad.push(`al pasar a Chica queda ${JSON.stringify(s.beach)}`); await p.evaluate(() => window.editor.go(-1)); await wait(); await p.evaluate(() => window.editor.go(1)); await wait(); }
await b.close(); console.log(bad.length ? `FALLA ${bad.join('; ')}` : `bien, ${errors.length} errores`);
