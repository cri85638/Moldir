// The moves of the editor: turning and wind, desktop and phone.
import { createRequire } from 'node:module'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S='__S__', errs=[]; const b = await chromium.launch({ args: ['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader'] });
for (const [n, size] of [['pc', { width: 1200, height: 760 }], ['movil', { width: 412, height: 860 }]]) { const p = await b.newPage({ viewport: size }); p.on('pageerror', e => errs.push(e.message)); p.on('console', m => { if (m.type()==='error') errs.push(m.text()); });
await p.goto('file://'+S+'/editor.html'); await p.evaluate(() => window.ready); await p.locator('#cast button', { hasText: 'Rei' }).click(); await p.waitForTimeout(5000); await p.locator('#moves button', { hasText: 'Viento' }).click(); await p.waitForTimeout(4000); await p.screenshot({ path: `${S}/edp_${n}.png` }); await p.close(); }
console.log('errors', errs); await b.close();
