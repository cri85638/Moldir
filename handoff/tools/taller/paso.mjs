// La ropa de la página en movimiento, a 60 cuadros por segundo de verdad (reloj propio), en una tira:
//   node paso.mjs pagina.html salida.png movimiento [y] [distancia] [estado json] [base]
import { createRequire } from 'node:module'; import { writeFileSync } from 'node:fs'; const { chromium } = createRequire(import.meta.url)('playwright');
const [page, out, move = '', y = '0.98', d = '1.5', state = '', base = 'girl'] = process.argv.slice(2), b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] }), p = await b.newPage({ viewport: { width: 900, height: 700 } });
p.on('pageerror', (e) => console.log('ERROR', e.message)); await p.goto(`file://${page}`); await p.waitForFunction(() => window.editor); await p.evaluate(() => window.editor.ready);
await p.evaluate(([s, base]) => window.editor.open({ v: 2, name: 'Aoi', base, bare: false, state: { hair: { word: 'bob', color: '#eec05a' }, top: { word: 'sweater' }, bottom: { word: 'skirt', color: '#7a3b4a', pattern: 'plaid' }, ...(s ? JSON.parse(s) : {}) } }), [state, base]); await p.evaluate(async () => { const e = window.editor; await e.settled(); await e.chain; });
const urls = await p.evaluate(async ([y, d, move]) => {
  const e = window.editor, s = e.stage, l = e.live; l.wake(); if (s.shade) { s.shade.firm = true; s.shade.tired = false; } for (let i = 0; i < 100 && s.woven && !s.toons.some((t) => t.weave); i++) await new Promise((y) => setTimeout(y, 60));
  s.renderer.setAnimationLoop(null); let now = performance.now(); const real = performance.now.bind(performance); performance.now = () => now; l.cloth.steady = true; l.cloth.on = true; l.cloth.slow = 0; const go = (n) => { for (let i = 0; i < n; i++) { now += 1000 / 60; l.pose(1 / 60); } }; go(40); if (move) l.start(move); go(50);
  s.over.visible = false; s.framed = 'own'; s.orbit.target.set(0, y, 0); s.cam.position.set(d * 0.9, y + 0.05, d * 2.4); s.orbit.update(); s.renderer.setPixelRatio(1); s.renderer.setSize(420, 600, false); s.cam.aspect = 0.7; s.cam.updateProjectionMatrix();
  const out = []; for (let k = 0; k < 6; k++) { go(9); s.render(); out.push(s.canvas.toDataURL()); } performance.now = real; return out;
}, [+y, +d, move]);
const png = await p.evaluate(async (urls) => { const c = document.createElement('canvas'); c.width = 420 * urls.length; c.height = 600; const g = c.getContext('2d'); g.fillStyle = '#e9eef7'; g.fillRect(0, 0, c.width, 600); for (const [i, u] of urls.entries()) { const im = new Image(); im.src = u; await im.decode(); g.drawImage(im, 420 * i, 0); } return c.toDataURL('image/png').split(',')[1]; }, urls);
writeFileSync(out, Buffer.from(png, 'base64')); await b.close();
