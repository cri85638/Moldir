// El esqueleto en el editor, con un personaje VESTIDO: ver huesos, tocar uno, controles, manos, posturas, dedos de los pies, guardar. node editor_huesos.mjs [foto]
import { createRequire } from 'node:module'; const { chromium } = createRequire('/tmp/x.js')('playwright');
const S = '__S__', errs = [], b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
const run = async (n, viewport) => {
  const c = await b.newContext({ viewport }), p = await c.newPage(), out = []; p.on('pageerror', (e) => errs.push(n + ' ' + e.message)); p.on('console', (m) => { if (m.type() === 'error') errs.push(n + ' ' + m.text()); });
  await p.goto('file://' + S + '/editor.html'); await p.evaluate(() => window.ready); const click = (sel, t) => p.locator(sel, { hasText: new RegExp(`^${t}$`) }).first().evaluate((e) => e.click()), wait = (ms = 500) => p.waitForTimeout(ms);
  await click('#cast button', 'Kai'); await wait(300); await p.waitForFunction(() => !/Actualizando/.test(document.querySelector('#note').textContent), null, { timeout: 90000 });
  await click('#tabs button', 'Huesos'); await wait(900); const shot = async (k) => { if (process.argv[2]) await p.screenshot({ path: `${S}/hu_${n}_${k}.png` }); };
  const at = (bone) => p.evaluate((bone) => { const v = window.editor.vrm, q = (v.humanoid.getRawBoneNode(bone) ?? v.scene.getObjectByName(bone)); const m = q.matrixWorld.elements; return [m[12], m[13], m[14]].map((x) => +x.toFixed(4)); }, bone), turns = (n) => p.evaluate((n) => window.editor.rig.turns[n], n);
  await shot('a');
  // Tocar el antebrazo en el lienzo.
  const xy = await p.evaluate(() => { const r = window.editor.rig, c = document.querySelector('canvas').getBoundingClientRect(); for (let y = 20; y < c.height - 20; y += 6) for (let x = 20; x < c.width - 20; x += 6) if (r.near(x, y) === 'leftLowerArm') return [c.left + x, c.top + y, c.width]; }); await p.mouse.click(xy[0], xy[1]); await wait(); out.push('tocado: ' + await p.evaluate(() => window.editor.rig.picked));
  const before = await at('leftHand'); await p.locator('#panel section', { hasText: 'Antebrazo izquierdo' }).locator('input[type=range]').first().evaluate((e) => { e.value = 90; e.dispatchEvent(new Event('input')); }); await wait(); out.push(`codo a 90: mano de ${before} a ${await at('leftHand')}; espejo ${JSON.stringify(await turns('rightLowerArm'))}`); await shot('b');
  await click('#panel button', 'Pulgar arriba'); await wait(); out.push('indice ' + JSON.stringify(await turns('leftIndexProximal'))); await click('#panel button', 'Acercar'); await wait(900); await shot('c');
  await click('#panel button', 'Derecha'); 
  for (const t of ['En T', 'Paso', 'Fuerza', 'Manos en la cadera', 'Paz']) { await click('#panel section:has(h3:text-is("Posturas")) button', t); await wait(400); const f = [await at('leftFoot'), await at('rightFoot')]; out.push(`${t}: mano izq ${await at('leftHand')} pies y ${f.map((x) => x[1])}`); }
  await click('#views button', 'Cuerpo'); await wait(900); await shot('d');
  await click('#moves button', 'Caminar'); await wait(1500); await shot('e'); const w1 = await at('leftFoot'); await wait(400); out.push('camina: ' + (JSON.stringify(w1) !== JSON.stringify(await at('leftFoot')))); await click('#moves button', 'Quieta');
  const kept = await p.evaluate(() => JSON.stringify(window.editor.rig.turns)); await p.reload(); await p.evaluate(() => window.ready); out.push('se conserva al volver: ' + (kept === await p.evaluate(() => JSON.stringify(window.editor.rig.turns))));
  await click('#tabs button', 'Huesos'); await wait(300); await click('#panel section:has(h3:text-is("Posturas")) button', 'Restablecer'); await wait(300); out.push('tras restablecer quedan ' + await p.evaluate(() => Object.keys(window.editor.rig.turns).length));
  // El giro de la mano llega al antebrazo tambien en el visor.
  out.push('antebrazo sigue: ' + await p.evaluate(async () => { window.editor.rig.turns.leftHand = [60, 0, 0]; await new Promise((r) => setTimeout(r, 500)); const q = window.editor.vrm.scene.getObjectByName('leftLowerArmTwist').quaternion; return (2 * Math.atan2(q.x, q.w) * 57.2958).toFixed(1); }));
  await p.close(); return `== ${n}\n   ${out.join('\n   ')}`;
};
console.log((await Promise.all([run('pc', { width: 1240, height: 780 }), run('movil', { width: 412, height: 860 })])).join('\n')); console.log('errores', [...new Set(errs)].slice(0, 8)); await b.close();
