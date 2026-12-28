// Las tres vistas del editor (peinar, pintar, posar; solo la zona de la figura, que no lleva texto) y luego cada lámina, de su .html a su .png.
import { createRequire } from 'node:module'; const { chromium } = createRequire(import.meta.url)('playwright');
const here = new URL('.', import.meta.url).href, b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
async function editor(who, area, page, from, path, set) {
  const p = await b.newPage({ viewport: { width: 1230, height: 900 }, deviceScaleFactor: 1.5 }); p.on('pageerror', (e) => console.log('ERROR', e.message));
  await p.goto(`${here}editor.html`); await p.waitForFunction(() => window.editor); await p.evaluate(() => window.editor.ready);
  const wait = async (ms) => { await p.evaluate(async () => { const e = window.editor; await e.settled(); await e.chain; await e.settled(); await e.chain; }); await p.waitForTimeout(ms); };
  await wait(500); await p.evaluate(() => document.querySelector('#head .tool').click()); await p.click(`.drop .pick:text-is("${who}")`); await wait(1000);
  await p.evaluate(([a, g]) => window.editor.visit(a, g), [area, page]); await wait(400); for (const f of set) { await p.evaluate(f); await wait(700); }
  const edge = await p.evaluate(() => Math.min(...[...document.querySelectorAll('#folder, #folder *')].map((e) => e.getBoundingClientRect()).filter((r) => r.width).map((r) => r.left)));
  await p.screenshot({ path, clip: { x: 0, y: from, width: Math.floor(edge) - 6, height: 840 } }); console.log(path, Math.floor(edge) - 6);
}
const eds = process.argv.includes('laminas') ? [] : [
  editor('Yuki', 'pelo', 'mano', 60, 'ed_pelo.png', [() => window.editor.hair.loosen(), () => { const e = window.editor; e.hair.chosen = new Set([7]); e.hair.kind = 'points'; e.foot(); e.draw(); e.stage.frame('face'); }, () => { const e = window.editor; e.stage.cam.position.x += 0.55; e.hair.pose(); }]),
  editor('Nova', 'texturas', 'pintar', 60, 'ed_pinta.png', [() => { const e = window.editor; e.wear({}); e.paint.choose('top'); e.paint.kind = 'brush'; e.paint.color = '#ff8fa3'; e.foot(); e.stage.orbit.target.set(0, 1.24, 0); e.stage.cam.position.set(0.5, 1.3, 1.95); e.draw(); }]),
  editor('Aoi', 'fotos', 'postura', 0, 'ed_postura.png', [() => { const e = window.editor; e.photo.ready('peace'); e.stage.frame('all'); }]),
]; await Promise.all(eds);
for (const [page, name, height] of [['portada', 'portada', 1320], ['hoja', 'hoja', 1090], ['caras', 'caras', 1120], ['marco', 'editor', 939]]) {
  const p = await b.newPage({ viewport: { width: 2400, height } }); await p.goto(`${here}${page}.html`, { waitUntil: 'networkidle' }); await p.evaluate(() => document.fonts.ready); await p.screenshot({ path: `o_${name}.png` });
}
await b.close();
