// Puts the editor into one file that opens without a server or network:
//   EDITOR_DEPS=/tmp/editor-deps node extras/swimsuit-editor/build.mjs editor.html
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url)), root = resolve(here, '../..');
const deps = process.env.EDITOR_DEPS ?? here;
const { buildSync } = createRequire(join(deps, 'x.js'))('esbuild');
const app = buildSync({ entryPoints: [join(here, 'app.js')], bundle: true, minify: true, format: 'iife', write: false, legalComments: 'inline', nodePaths: [join(deps, 'node_modules')] }).outputFiles[0].text;
const from = join(root, 'examples/anime/caro.sculta');
const tmp = mkdtempSync(join(tmpdir(), 'swimsuit-'));
execFileSync(process.execPath, [join(root, 'skills/sculta-anime/scripts/anime.mjs'), 'make', from, '--out', tmp], { stdio: 'inherit' });
const model = readFileSync(join(tmp, 'caro.vrm')).toString('base64');
rmSync(tmp, { recursive: true });
const worker = `let WASM="${readFileSync(join(root, 'wasm/sculta.wasm')).toString('base64')}";\nconst RECIPE=${JSON.stringify(readFileSync(from, 'utf8'))};\n${readFileSync(join(here, 'worker.js'), 'utf8')}`;
const safe = (s) => s.replaceAll('</script', '<\\/script');
const page = readFileSync(join(here, 'page.html'), 'utf8')
  .replace('/*DATA*/', () => safe(`const MODEL="${model}",POSES=${readFileSync(join(here, 'poses.json'), 'utf8').trim()},WORKER=${JSON.stringify(worker)};`))
  .replace('/*APP*/', () => safe(app));
writeFileSync(process.argv[2] ?? 'swimsuit.html', page);
