import { createRequire } from 'node:module'; const { chromium } = createRequire('/tmp/x.js')('playwright'); const S = '__S__';
const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] }); const p = await b.newPage({ viewport: { width: 390, height: 760 }, deviceScaleFactor: 1 }); const err = []; p.on('pageerror', (e) => err.push(e.message)); p.on('console', (m) => m.type() === 'error' && err.push(m.text().slice(0, 300)));
await p.goto('file://' + S + '/prueba-pelo-fino-3.html'); await p.waitForFunction('window.listo', null, { timeout: 60000 }); await p.waitForTimeout(9000); await p.screenshot({ path: S + '/fino3/v1.png' });
await p.click('text=Girar'); await p.waitForTimeout(6000); await p.screenshot({ path: S + '/fino3/v2.png' });
await p.click('text=Quieto'); await p.click('text=Anime'); await p.waitForTimeout(3000); await p.screenshot({ path: S + '/fino3/v3.png' });
await p.evaluate(() => { window.listo = false; }); await p.click('text=Escudera'); await p.waitForFunction('window.listo', null, { timeout: 60000 }); await p.click('text=Fino realista'); await p.click('text=Azul'); await p.waitForTimeout(12000); await p.screenshot({ path: S + '/fino3/v4.png' });
console.log('errores:', err); await b.close();
