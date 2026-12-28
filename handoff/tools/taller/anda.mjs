// anda.mjs salida.png archivo.vrm… : una fila por archivo, caminando; y cuánta pierna asoma por la falda
import { createRequire } from 'node:module'; import { readFileSync, writeFileSync } from 'node:fs'; import { execSync } from 'node:child_process'; const { chromium } = createRequire(import.meta.url)('playwright');
const S = '__S__', [out, ...fs] = process.argv.slice(2); execSync(`${S}/deps/node_modules/.bin/esbuild ${S}/tools/taller/anda_app.js --bundle --outfile=${S}/e/anda.min.js --minify --log-level=error`, { env: { ...process.env, NODE_PATH: `${S}/deps/node_modules` }, stdio: 'inherit' });
const b = await chromium.launch({ args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] });
const rows = await Promise.all(fs.map(async (f) => { const p = await b.newPage(); p.on('pageerror', (e) => console.log(e.message)); await p.setContent('<body></body>'); await p.addScriptTag({ path: `${S}/e/anda.min.js` }); await p.evaluate((x) => window.load(x), readFileSync(f).toString('base64')); const row = [], m = []; for (let i = 0; i < 6; i++) { await p.evaluate((s) => window.go(s), i ? 1 / 6 : 1.2); m.push(await p.evaluate(() => window.poke())); if (i < 4) row.push(await p.evaluate((a) => window.shot(...a), [[20, 60, 20, 160][i], 0.78, 1.75, 380, 720])); } console.log(f.split('/').pop(), 'fuera/total/peor mm:', m.map((x) => x?.join('/')).join('  ')); return row; }));
await b.close(); writeFileSync(`${S}/e/filas.json`, JSON.stringify(rows)); execSync(`python3 -c "
import json,base64,io
from PIL import Image
r=json.load(open('${S}/e/filas.json')); g=Image.new('RGB',(4*380*len(r),720),'white')
for i,l in enumerate(r):
    for j,d in enumerate(l): g.paste(Image.open(io.BytesIO(base64.b64decode(d.split(',')[1]))).convert('RGB'),((i*4+j)*380,0))
g.save('${out}')"`);
