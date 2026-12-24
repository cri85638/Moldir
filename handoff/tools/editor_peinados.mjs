// node editor_peinados.mjs  -> toca cada peinado nuevo en el editor (móvil), con capturas en S/ep_*.png
import { createRequire } from 'node:module'; const { chromium } = createRequire('/tmp/x.js')('playwright'); const S = '__S__';
const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] }); const p = await b.newPage({ viewport: { width: 390, height: 780 } }); const err = []; p.on('pageerror', (e) => err.push(e.message)); p.on('console', (m) => m.type() === 'error' && err.push(m.text().slice(0, 200)));
await p.goto('file://' + S + '/editor.html'); await p.waitForTimeout(5000); await p.getByText('Pelo', { exact: true }).first().click(); let i = 0;
for (const w of ['Trenza', 'Rizado', 'Rapado a los lados', 'Hacia atrás']) { await p.getByRole('button', { name: w, exact: true }).first().click(); await p.waitForTimeout(3500); await p.screenshot({ path: `${S}/ep_${i++}.png` }); }
console.log('errores:', err); await b.close();
