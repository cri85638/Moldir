// El editor: choques en reposo, verguenza y colisiones, en PC y movil. node ed.mjs
import { createRequire } from 'node:module'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S = '__S__', errs = [], b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
const run = async (n, viewport, who) => {
  const p = await (await b.newContext({ viewport })).newPage(), out = []; p.on('pageerror', (e) => errs.push(n + ' ' + e.message)); p.on('console', (m) => { if (m.type() === 'error') errs.push(n + ' ' + m.text()); });
  await p.goto('file://' + S + '/editor.html'); await p.evaluate(() => window.ready); const click = (sel, t) => p.locator(sel, { hasText: new RegExp(`^${t}$`) }).first().evaluate((e) => e.click()), wait = (ms) => p.waitForTimeout(ms);
  const at = (bone) => p.evaluate((bone) => { const m = window.editor.vrm.humanoid.getRawBoneNode(bone).matrixWorld.elements; return [m[12], m[13], m[14]].map((x) => +x.toFixed(3)); }, bone);
  for (const w of who) {
    await click('#cast button', w); await wait(300); await p.waitForFunction(() => !/Actualizando/.test(document.querySelector('#note').textContent), null, { timeout: 90000 });
    await click('#moves button', 'Quieta'); await wait(700); const on = await at('leftHand'); await click('#moves button', 'Colisiones'); await wait(700); const off = await at('leftHand'); await click('#moves button', 'Colisiones'); out.push(`${w}: en reposo la mano cambia ${Math.round(1000 * Math.hypot(...on.map((x, i) => x - off[i])))} mm`);
    await click('#moves button', 'Vergüenza'); for (const [i, ms] of [2600, 3400].entries()) { await wait(ms); await p.screenshot({ path: `${S}/ed_${n}_${w}_${i}.png` }); out.push('   tela ' + await p.evaluate(() => { const c = window.editor.cloth; return [c.on, c.slow.toFixed(0), c.cost.toFixed(1), c.nets.map((x) => x.name + x.m)].join(' '); })); out.push(`   ${i}: cadera ${await at('hips')} mano ${await at('leftHand')}`); }
    await click('#moves button', 'Quieta'); for (const f of ['Mofletes', 'Impacto']) { await click('#faces button', f); await wait(250); } await p.screenshot({ path: `${S}/ed_${n}_${w}_cara.png` }); await click('#faces button', 'Normal'); await click('#moves button', 'Caminar'); await wait(600); await click('#moves button', 'Quieta'); await wait(400); out.push(`   quieta: cadera ${await at('hips')}`);
  }
  await p.close(); return `== ${n}\n   ${out.join('\n   ')}`;
};
const cost = [];
console.log((await Promise.all([run('pc', { width: 1240, height: 780 }, (process.argv[2] ?? 'Rei').split(',')), run('movil', { width: 412, height: 860 }, [process.argv[3] ?? 'Rei'])])).join('\n')); console.log('errores', [...new Set(errs)].slice(0, 8)); await b.close();
