// Uses the editor like a person: picks a shape, lashes, a colour and brows, then a phone-sized page.
import { createRequire } from 'node:module'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S='__S__'; const b = await chromium.launch({ args: ['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader'] });
const errs=[];
for (const [name, size] of [['pc', { width: 1280, height: 900 }], ['movil', { width: 412, height: 860 }]]) {
  const p = await b.newPage({ viewport: size }); p.on('pageerror', e => errs.push(e.message)); p.on('console', m => { if (m.type()==='error') errs.push(m.text()); });
  await p.goto('file://'+S+'/editor.html'); await p.evaluate(() => window.ready);
  const quiet = async () => { await p.waitForTimeout(300); await p.waitForFunction(() => !/Actualizando|Cargando/.test(document.querySelector('#note').textContent), null, { timeout: 60000 }); };
  const chip = async (t) => { await p.locator('#panel .chips button', { hasText: new RegExp('^'+t+'$') }).first().click(); await quiet(); };
  const tab = (t) => p.locator('#tabs button', { hasText: new RegExp('^'+t+'$') }).click();
  await tab('Ojos'); await chip('Sirena'); await p.locator('#panel section').nth(1).locator('button', { hasText: 'Estallido' }).click(); await quiet();
  await p.screenshot({ path: `${S}/ed_${name}_ojos.png` });
  await tab('Color'); await chip('Atardecer'); await chip('Destello'); await p.screenshot({ path: `${S}/ed_${name}_color.png` });
  await tab('Cejas'); await chip('Hoja'); await p.screenshot({ path: `${S}/ed_${name}_cejas.png` });
  console.log(name, JSON.stringify(await p.evaluate(() => window.editor.recipe())), await p.locator('#note').textContent()); await p.close();
}
console.log('errors', errs); await b.close();
