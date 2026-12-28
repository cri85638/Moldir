// viva.mjs pagina.html carpeta : la tela del motor en la página. Errores, cuántas respuestas por segundo, movimiento, trama y tensión. Fotos de figuras vestidas.
import { createRequire } from 'node:module'; import { writeFileSync } from 'node:fs'; const { chromium } = createRequire(import.meta.url)('playwright');
const [page, out] = process.argv.slice(2), b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] }), p = await b.newPage({ viewport: { width: 1500, height: 900 }, deviceScaleFactor: 1 });
const bad = []; p.on('pageerror', (e) => bad.push(String(e))); p.on('console', (m) => { if (['error', 'warning'].includes(m.type()) && !/GPU stall|swiftshader|GL Driver/i.test(m.text())) bad.push(m.text().slice(0, 600)); });
await p.goto(`file://${page}`); await p.waitForFunction(() => window.editor); await p.evaluate(() => window.editor.ready);
const doc = (state, base = 'girl') => ({ v: 2, name: 'Aoi', base, bare: false, state });
const looks = JSON.parse(process.env.LOOKS ?? 'null') ?? [['falda', doc({ hair: { word: 'bob', color: '#6a3f2a' }, top: { word: 'sweater' }, bottom: { word: 'skirt', color: '#7a3b4a', pattern: 'plaid' } }), ''], ['camina', doc({ hair: { word: 'bob', color: '#6a3f2a' }, top: { word: 'shirt', fabric: 'linen' }, bottom: { word: 'skirt', color: '#3a4a7a', pleats: false, hem: 0.36, fabric: 'silk' } }, 'woman'), 'caminar']];
for (const [n, d, move] of looks) {
  const r = await p.evaluate(async ([d, move]) => {
    const e = window.editor, wait = (ms) => new Promise((y) => setTimeout(y, ms)); await e.open(d); await e.settled(); await e.chain; e.stage.shade.firm = true; e.live.wake(); const c = e.live.cloth; for (let i = 0; i < 80 && !c.ready; i++) await wait(100);
    if (!c.ready) return { ready: false }; let n = 0, sum = 0, from = 0; const ask = e.engine.ask.bind(e.engine); e.engine.ask = (q) => { if (q.do !== 'swing') return ask(q); const t = performance.now(); return ask(q).then((r) => { n++; sum += performance.now() - t; return r; }); };
    if (move) e.live.start(move); from = performance.now(); await wait(5000); const took = (performance.now() - from) / 1000; for (let i = 0; i < 60 && !e.stage.threads.length; i++) await wait(200); await wait(300);
    const far = Math.max(...c.all.map((p) => { const a = p.mesh.geometry.attributes.position.array; let m = 0; for (let i = 0; i < a.length; i++) m = Math.max(m, Math.abs(a[i] - p.pos[i])); return m; })); e.engine.ask = ask;
    return { ready: true, perSecond: +(n / took).toFixed(1), ms: +(sum / n).toFixed(1), far: +far.toFixed(3), threads: e.stage.threads.length, tiles: [...e.stage.tiles.keys()] };
  }, [d, move]); console.log(n, JSON.stringify(r)); await p.locator('#stage').screenshot({ path: `${out}/${n}.png` });
}
await p.evaluate(async () => { const e = window.editor; e.visit('ropa', 'ajuste'); }); await p.locator('.flag input').first().check(); await p.waitForTimeout(3500); await p.screenshot({ path: `${out}/tension.png` });
await p.evaluate(async () => { const e = window.editor; e.visit('ropa', 'arriba'); const c = e.stage.orbit.target; e.stage.near(c.clone().setY(e.stage.size.chin * 0.93), 0.55); }); await p.waitForTimeout(1200); await p.locator('#stage').screenshot({ path: `${out}/cerca.png` });
console.log('errores', bad.length, bad.slice(0, 4).join('\n')); await b.close();
