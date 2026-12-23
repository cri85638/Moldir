import { stage } from './lib.mjs'; import { writeFileSync } from 'node:fs';
const [,, file, out] = process.argv; const { p, info, close } = await stage(file);
writeFileSync(out, JSON.stringify({ info, tris: await p.evaluate(() => window.tris('.')) })); await close();
