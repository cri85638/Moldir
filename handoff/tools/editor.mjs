import { createRequire } from 'node:module'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S='__S__'; const b = await chromium.launch({ args: ['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader'] });
const p = await b.newPage({ viewport: { width: 1280, height: 800 } }); const errs=[]; p.on('pageerror', e => errs.push(e.message)); p.on('console', m => { if (m.type()==='error') errs.push(m.text()); });
await p.goto('file://'+S+'/editor.html'); await p.evaluate(() => window.ready); await p.waitForTimeout(800);
await p.screenshot({ path: S+'/editor.png' });
console.log('errors', errs, '| chibi in page:', (await p.content()).slice(0,4e6).toLowerCase().includes('chibi:'), '| buttons:', (await p.$$eval('button', x => x.map(y => y.textContent))).slice(0,40).join(', '));
await b.close();
