// node cabezas.mjs a.vrm b.vrm …  -> ref/NOMBRE_*.png: la cabeza de cada modelo con pelo (h), sin pelo (b) y en barro (c), a 0, 45 y 90 grados
import { stage } from './lib.mjs';
import { writeFileSync, mkdirSync } from 'node:fs';
for (const file of process.argv.slice(2)) {
  const n = file.split('/').pop().replace('.vrm',''); mkdirSync('ref', { recursive: true });
  try {
    const { p, info, close } = await stage(file);
    const H = info.box.hi[1] - info.box.lo[1];
    const save = async (k, o) => writeFileSync(`ref/${n}_${k}.png`, Buffer.from((await p.evaluate((o) => window.shoot(o), o)).split(',')[1], 'base64'));
    const at = [0, info.head[1] + 0.055 * H, info.head[2] + 0.005 * H], tall = 0.19 * H;
    for (const a of [0, 45, 90]) { await save('b' + a, { around: a, at, tall, hair: false }); await save('h' + a, { around: a, at, tall: 0.23 * H }); await save('c' + a, { around: a, at, tall, hair: false, mode: 'clay' }); }
    console.log(n, info.names.filter((x) => !x[3]).map((x) => x[1] + ':' + x[2]).join(' ').slice(0, 400)); await close();
  } catch (e) { console.log(n, 'fallo', String(e).slice(0, 200)); }
}
process.exit(0);
