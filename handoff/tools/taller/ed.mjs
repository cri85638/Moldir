// Opens the editor for a test: { p: page, b, shot(name), go(area, page), wait() } and tells every error.
import { createRequire } from 'node:module'; const { chromium, devices } = createRequire(import.meta.url)('playwright');
export const S = '__S__/e';
export async function open({ w = 1440, h = 900, phone, quiet } = {}) {
  const b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] }), c = await b.newContext(phone ? { ...devices[phone], acceptDownloads: true } : { viewport: { width: w, height: h }, acceptDownloads: true }), p = await c.newPage(), errors = [];
  p.on('console', (m) => { if (['error', 'warning'].includes(m.type()) && !/GPU stall|GL Driver/.test(m.text())) { errors.push(m.text()); console.log('CONSOLA', m.type(), m.text().slice(0, 500)); } }); p.on('pageerror', (e) => { errors.push(e.message); console.log('ERROR', e.stack?.slice(0, 700)); });
  await p.goto(`file://${S}/editor.html`); await p.waitForFunction(() => window.editor); await p.evaluate(() => window.editor.ready); const wait = async (ms = 250) => { await p.evaluate(async () => { const e = window.editor; await e.settled(); await e.chain; await e.settled(); await e.chain; }); await p.waitForTimeout(ms); };
  const go = async (a, g) => { await p.evaluate(([a, g]) => window.editor.visit(a, g), [a, g]); await wait(60); }, shot = (n, o = {}) => p.screenshot({ path: `${S}/${n}.png`, ...o }); await wait(quiet ?? 700); return { b, p, errors, wait, go, shot };
}
