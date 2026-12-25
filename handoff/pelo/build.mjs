import { createRequire } from 'node:module'; import { readFileSync, writeFileSync } from 'node:fs';
const S='__S__/', { buildSync } = createRequire(S+'deps/x.js')('esbuild');
const app = buildSync({ entryPoints: [S+'pelo/pelo.js'], bundle: true, minify: true, format: 'iife', write: false, nodePaths: [S+'deps/node_modules'] }).outputFiles[0].text;
const safe = (s) => s.replaceAll('</script', '<\\/script'), f = (n) => readFileSync(S+'pelo/'+n, 'utf8');
writeFileSync(S+'pelo/pelo.html', f('page.html').replace('/*DATA*/', () => `const NINA="${readFileSync(S+'pelo/nina.vrm').toString('base64')}",FRAME=${f('nina.json')},SHINO=${f('shino_raw.json')};`).replace('/*APP*/', () => safe(app)));
