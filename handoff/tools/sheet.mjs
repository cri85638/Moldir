// node sheet.mjs model.vrm outprefix  -> outprefix_head.png parts & json
import { stage } from './lib.mjs';
import { writeFileSync, mkdirSync } from 'node:fs';
const [,, file, out, what = 'all'] = process.argv;
mkdirSync(out, { recursive: true });
const { p, info, close } = await stage(file);
const H = info.box.hi[1] - info.box.lo[1];
writeFileSync(out + '/info.json', JSON.stringify(info, null, 1));
const save = async (n, o) => writeFileSync(`${out}/${n}.png`, Buffer.from((await p.evaluate((o) => window.shoot(o), o)).split(',')[1], 'base64'));
const eye = info.bones.leftEye ?? [0, info.head[1] + 0.05 * H, info.head[2]];
const at = [0, info.head[1] + 0.040 * H, info.head[2] + 0.005 * H], tall = 0.235 * H;
if (what !== 'body') for (const a of [0, 30, 45, 60, 90, 180, -45]) {
  await save(`head_toon_${a}`, { around: a, at, tall });
  if (a !== 180) { await save(`bald_clay_${a}`, { around: a, at, tall, hair: false, mode: 'clay' }); await save(`bald_toon_${a}`, { around: a, at, tall, hair: false }); }
}
if (what !== 'body') { await save('bald_toon_45low', { around: 45, up: -15, at, tall, hair: false }); await save('head_toon_45low', { around: 45, up: -15, at, tall }); await save('head_toon_45high', { around: 45, up: 20, at, tall }); }
const mid = [0, (info.box.hi[1] + info.box.lo[1]) / 2, info.hips[2]];
if (what !== 'head') for (const a of [0, 45, 90, 180]) { await save(`body_toon_${a}`, { around: a, at: mid, tall: H * 1.04, w: 420, h: 840 }); await save(`body_clay_${a}`, { around: a, at: mid, tall: H * 1.04, w: 420, h: 840, mode: 'clay' }); }
await close();
