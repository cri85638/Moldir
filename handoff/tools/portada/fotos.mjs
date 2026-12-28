// Las capturas del editor (Yuki en la computadora, Aoi en un teléfono) y luego cada lámina, de su .html a su .png.
import { createRequire } from 'node:module'; const { chromium, devices } = createRequire(import.meta.url)('playwright');
const here = new URL('.', import.meta.url).href, b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
async function editor(o, who, area, path) {
  const p = await (await b.newContext(o)).newPage(); p.on('pageerror', (e) => console.log('ERROR', e.message));
  await p.goto(`${here}editor.html`); await p.waitForFunction(() => window.editor); await p.evaluate(() => window.editor.ready);
  const wait = async (ms) => { await p.evaluate(async () => { const e = window.editor; await e.settled(); await e.chain; await e.settled(); await e.chain; }); await p.waitForTimeout(ms); };
  await wait(700); await p.evaluate(() => document.querySelector('#head .tool').click()); await p.click(`.drop .pick:text-is("${who}")`); await wait(1500);
  await p.evaluate((a) => window.editor.visit(a), area); await wait(500); await p.evaluate(() => window.editor.stage.frame('face')); await wait(1200); await p.screenshot({ path });
}
await Promise.all([editor({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 2 }, 'Yuki', 'pelo', 'ed_pelo.png'), editor({ ...devices['Pixel 7'] }, 'Aoi', 'cara', 'ed_movil.png')]);
for (const [page, name, height] of [['portada', 'portada', 1320], ['hoja', 'hoja', 1090], ['caras', 'caras', 1120], ['marco', 'editor', 1290]]) {
  const p = await b.newPage({ viewport: { width: 2400, height } }); await p.goto(`${here}${page}.html`, { waitUntil: 'networkidle' }); await p.evaluate(() => document.fonts.ready); await p.screenshot({ path: `o_${name}.png` });
}
await b.close();
