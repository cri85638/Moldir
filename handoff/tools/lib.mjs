import { createRequire } from 'node:module';
import { createServer } from 'node:http';
import { readFileSync } from 'node:fs';
const require = createRequire('/tmp/x.js');
const { chromium } = require('playwright');
const here = '__S__/tools';
export async function stage(file) {
  const srv = createServer((q, s) => {
    if (q.url === '/') { s.setHeader('content-type', 'text/html'); return s.end('<body style="margin:0"><script src="/b.js"></script>'); }
    s.end(readFileSync(q.url === '/b.js' ? here + '/stage.bundle.js' : file));
  }).listen(0);
  const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'] });
  const p = await b.newPage();
  p.on('pageerror', (e) => console.error('page:', e.message));
  await p.goto(`http://127.0.0.1:${srv.address().port}/`);
  await p.waitForFunction('window.isReady');
  const info = await p.evaluate(() => window.load('/m.vrm'));
  return { p, info, close: async () => { await b.close(); srv.close(); } };
}
