// The eyes follow the viewer in the editor: two views from the side, off and on.
import { createRequire } from 'node:module'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S='__S__', errs=[]; const b = await chromium.launch({ args: ['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader'] });
const p = await b.newPage({ viewport: { width: 1000, height: 640 } }); p.on('pageerror', e => errs.push(e.message));
await p.goto('file://'+S+'/editor.html'); await p.evaluate(() => window.ready); await p.locator('#cast button', { hasText: 'Yuki' }).click(); await p.waitForTimeout(6000); await p.locator('#views button', { hasText: 'Cara' }).click();
await p.mouse.move(200, 400); await p.mouse.down(); await p.mouse.move(290, 400, { steps: 5 }); await p.mouse.up(); await p.waitForTimeout(2500);
for (const n of ['no', 'si']) { if (n === 'si') { await p.locator('#views button', { hasText: 'Te mira' }).click(); await p.waitForTimeout(1500); } await p.locator('#stage').screenshot({ path: `${S}/mira_${n}.png` }); }
console.log('errors', errs); await b.close();
