// El baile en el editor, con un personaje VESTIDO, en PC y en movil. node editor_baile.mjs [foto]
import { createRequire } from 'node:module'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S = '__S__', errs = [], b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
const run = async (n, viewport) => {
  const p = await (await b.newContext({ viewport })).newPage(), out = []; p.on('pageerror', (e) => errs.push(n + ' ' + e.message)); p.on('console', (m) => { if (m.type() === 'error') errs.push(n + ' ' + m.text()); });
  await p.goto('file://' + S + '/editor.html'); await p.evaluate(() => window.ready); const click = (sel, t) => p.locator(sel, { hasText: new RegExp(`^${t}$`) }).first().evaluate((e) => e.click()), wait = (ms) => p.waitForTimeout(ms);
  const at = (bone) => p.evaluate((bone) => { const m = window.editor.vrm.humanoid.getRawBoneNode(bone).matrixWorld.elements; return [m[12], m[13], m[14]].map((x) => +x.toFixed(2)); }, bone);
  for (const who of ['Rei', 'Aoi']) {
    await click('#cast button', who); await wait(300); await p.waitForFunction(() => !/Actualizando/.test(document.querySelector('#note').textContent), null, { timeout: 90000 });
    await click('#moves button', 'Bailar'); for (let i = 0; i < 3; i++) { await wait(1300); out.push(`${who}: mano ${await at('leftHand')} pies ${(await at('leftFoot'))[1]} ${(await at('rightFoot'))[1]}`); if (process.argv[2]) await p.screenshot({ path: `${S}/ba_${n}_${who}_${i}.png` }); }
    await click('#moves button', 'Quieta'); await wait(500); out.push(`${who} quieta: cadera ${await at('hips')}`);
  }
  await p.close(); return `== ${n}\n   ${out.join('\n   ')}`;
};
console.log((await Promise.all([run('pc', { width: 1240, height: 780 }), run('movil', { width: 412, height: 860 })])).join('\n')); console.log('errores', [...new Set(errs)].slice(0, 8)); await b.close();
