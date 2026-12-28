// Capturas de la página con un personaje vestido: node ventana.mjs area pagina salida.png [teléfono] [px que baja el panel]
import { open, S } from './ed.mjs';
const [area, page, out, phone = '', down = '0'] = process.argv.slice(2), { b, p, wait, go, errors } = await open({ quiet: 200, ...(phone ? { phone } : {}) });
await p.evaluate(() => window.editor.open({ v: 2, name: 'Aoi', base: 'girl', bare: false, state: { hair: { word: 'twin_tails', color: '#eec05a', tips: '#f29a86' }, top: { word: 'sweater' }, bottom: { word: 'skirt', color: '#7a3b4a', pattern: 'plaid' } } })); await wait(300); await go(area, page);
await p.evaluate(async (d) => { const e = window.editor; e.stage.shade.firm = true; e.stage.shade.tired = false; e.live.cloth.steady = true; for (let i = 0; i < 100 && !e.stage.toons.some((t) => t.weave); i++) await new Promise((y) => setTimeout(y, 100)); document.querySelector('#panel').scrollTop = d; }, +down); await p.waitForTimeout(1500);
await p.screenshot({ path: `${S}/${out}` }); console.log(errors.length, 'errores'); await b.close();
