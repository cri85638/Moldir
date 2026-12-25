// Packs skills/sculta-anime into a folder that needs nothing else, and into the zip that Claude takes:
//   npm run build:wasm
//   npm --prefix DEPS i three@0.170 @pixiv/three-vrm@3 esbuild
//   PAGE_DEPS=DEPS node scripts/pack_anime_skill.mjs OUT      ->  OUT/sculta-anime/, OUT/sculta-anime.zip
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { deflateRawSync } from 'node:zlib';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const from = join(root, 'skills/sculta-anime');
const out = resolve(process.argv[2] ?? join(root, 'dist'));
const to = join(out, 'sculta-anime');
rmSync(to, { recursive: true, force: true });
mkdirSync(join(to, 'engine'), { recursive: true });
for (const f of ['SKILL.md', 'references', 'scripts']) cpSync(join(from, f), join(to, f), { recursive: true, dereference: true });
cpSync(join(root, 'wasm/sculta.wasm'), join(to, 'engine/sculta.wasm'));
cpSync(join(root, 'LICENSE'), join(to, 'LICENSE.txt'));
mkdirSync(join(to, 'examples'));
for (const f of ['yuki', 'kai', 'vera', 'rudeus']) cpSync(join(root, `examples/anime/${f}.sculta`), join(to, `examples/${f}.sculta`));
cpSync(join(root, 'examples/anime/rudeus.hair.json'), join(to, 'examples/rudeus.hair.json'));

// The page to turn a model round, in one file.
const deps = process.env.PAGE_DEPS ?? root;
const { buildSync } = createRequire(join(deps, 'x.js'))('esbuild');
const app = buildSync({ entryPoints: [join(from, 'page/page.js')], bundle: true, minify: true, format: 'iife', write: false, legalComments: 'inline', nodePaths: [join(deps, 'node_modules')] }).outputFiles[0].text;
writeFileSync(join(to, 'engine/page.html'), readFileSync(join(from, 'page/page.html'), 'utf8').replace('/*APP*/', () => app.replaceAll('</script', '<\\/script')));

const files = [];
(function walk(d) {
  for (const f of readdirSync(d).sort()) (statSync(join(d, f)).isDirectory() ? walk(join(d, f)) : files.push(join(d, f)));
})(to);
const table = Array.from({ length: 256 }, (_, n) => { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; return c >>> 0; });
const sum = (b) => { let c = 0xffffffff; for (const v of b) c = table[(c ^ v) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
const body = [], index = [];
let at = 0;
for (const f of files) {
  const raw = readFileSync(f), z = deflateRawSync(raw, { level: 9 }), name = Buffer.from(relative(out, f).split('\\').join('/'));
  const head = Buffer.alloc(26);
  // Version, UTF-8 names, deflate, a fixed date so that the same content gives the same zip.
  [20, 0x800, 8, 0, 0x5a21].forEach((v, i) => head.writeUInt16LE(v, i * 2));
  [sum(raw), z.length, raw.length].forEach((v, i) => head.writeUInt32LE(v, 10 + i * 4));
  head.writeUInt16LE(name.length, 22);
  body.push(Buffer.from('PK\x03\x04', 'latin1'), head, name, z);
  const tail = Buffer.alloc(14);
  tail.writeUInt32LE(((f.endsWith('.py') || f.endsWith('.mjs') ? 0o100755 : 0o100644) << 16) >>> 0, 6);
  tail.writeUInt32LE(at, 10);
  index.push(Buffer.from('PK\x01\x02\x14\x03', 'latin1'), head, tail, name);
  at += 30 + name.length + z.length;
}
const list = Buffer.concat(index), end = Buffer.alloc(22);
end.write('PK\x05\x06', 'latin1');
end.writeUInt16LE(files.length, 8);
end.writeUInt16LE(files.length, 10);
end.writeUInt32LE(list.length, 12);
end.writeUInt32LE(at, 16);
writeFileSync(join(out, 'sculta-anime.zip'), Buffer.concat([...body, list, end]));
const size = files.reduce((s, f) => s + statSync(f).size, 0);
console.log(`${files.length} files, ${(size / 1e6).toFixed(1)} MB unpacked, zip ${(statSync(join(out, 'sculta-anime.zip')).size / 1e6).toFixed(1)} MB -> ${out}`);
if (size > 30e6) throw new Error('Claude takes skills of up to 30 MB');
