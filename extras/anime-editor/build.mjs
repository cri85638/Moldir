// Puts the editor into one file that opens without a server or network:
//   npm i three@0.170 @pixiv/three-vrm@3 esbuild   (anywhere node can resolve them from this folder)
//   node extras/anime-editor/build.mjs editor.html
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url)), root = resolve(here, '../..');
const deps = process.env.EDITOR_DEPS ?? here;
const { buildSync } = createRequire(join(deps, 'x.js'))('esbuild');
const app = buildSync({ entryPoints: [join(here, 'app.js')], bundle: true, minify: true, format: 'iife', write: false, nodePaths: [join(deps, 'node_modules')] }).outputFiles[0].text;
const measures = execFileSync('cargo', ['run', '-q', '--profile', 'ci', '-p', 'sculta-anime', '--example', 'measures'], { cwd: root, encoding: 'utf8' }).trim();
const worker = `let WASM="${readFileSync(join(root, 'wasm/sculta.wasm')).toString('base64')}";\n${readFileSync(join(here, 'worker.js'), 'utf8')}`;
const cast = readFileSync(join(here, 'cast.json'), 'utf8').trim();
const safe = (s) => s.replaceAll('</script', '<\\/script');
const page = readFileSync(join(here, 'page.html'), 'utf8')
  .replace('/*DATA*/', () => safe(`const MEASURES=${measures},CAST=${cast},WORKER=${JSON.stringify(worker)};`))
  .replace('/*APP*/', () => safe(app));
writeFileSync(process.argv[2] ?? 'editor.html', page);
