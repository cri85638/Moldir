// Puts the editor into one file that opens without a server or network:
//   npm i three@0.170 @pixiv/three-vrm@3 esbuild   (anywhere node can resolve them from this folder)
//   node extras/anime-editor/build.mjs editor.html [engine.wasm]
// Without an engine it makes one for speed, nearly twice as quick as wasm/sculta.wasm, which is made small.
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';

const here = dirname(fileURLToPath(import.meta.url)), root = resolve(here, '../..');
const deps = process.env.EDITOR_DEPS ?? here;
function quick() {
  const env = { ...process.env, CARGO_PROFILE_WASM_RELEASE_OPT_LEVEL: '2', RUSTFLAGS: `--remap-path-prefix=${homedir()}=/home -C target-feature=+simd128` };
  execFileSync('cargo', ['build', '--locked', '--profile', 'wasm-release', '--target', 'wasm32-unknown-unknown', '-p', 'sculta-wasm', '--target-dir', 'target/editor'], { cwd: root, env, stdio: 'inherit' });
  return join(root, 'target/editor/wasm32-unknown-unknown/wasm-release/sculta_wasm.wasm');
}
const engine = process.argv[3] ?? quick();
const { buildSync } = createRequire(join(deps, 'x.js'))('esbuild');
const app = buildSync({ entryPoints: [join(here, 'app.js')], bundle: true, minify: true, format: 'iife', write: false, nodePaths: [join(deps, 'node_modules')], target: 'es2022' }).outputFiles[0].text;
const measures = process.env.MEASURES ? readFileSync(process.env.MEASURES, 'utf8').trim() : execFileSync('cargo', ['run', '-q', '--profile', 'ci', '-p', 'sculta-anime', '--example', 'measures'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 }).trim();
const worker = `let WASM="${gzipSync(readFileSync(engine), { level: 9 }).toString('base64')}";\n${readFileSync(join(here, 'worker.js'), 'utf8')}`;
const cast = readFileSync(join(here, 'cast.json'), 'utf8').trim(), font = readFileSync(join(here, 'mplus1.woff2')).toString('base64');
const safe = (s) => s.replaceAll('</script', '<\\/script');
const page = readFileSync(join(here, 'page.html'), 'utf8')
  .replace('/*FONT*/', () => `data:font/woff2;base64,${font}`)
  .replace('/*DATA*/', () => safe(`const MEASURES=${measures},CAST=${cast},WORKER=${JSON.stringify(worker)};`))
  .replace('/*APP*/', () => safe(app));
writeFileSync(process.argv[2] ?? 'editor.html', page);
console.log(`${process.argv[2] ?? 'editor.html'}: ${(page.length / 1e6).toFixed(1)} MB`);
