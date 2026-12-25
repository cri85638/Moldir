// node mallatorso.mjs modelo.vrm salida "ang,ang.."   torso en malla de cerca
import { stage } from './lib.mjs'; import { writeFileSync, mkdirSync } from 'node:fs';
const [,, file, out, angs] = process.argv; mkdirSync(out,{recursive:true}); const { p, info, close } = await stage(file); await p.evaluate(()=>window.arms(55)); const lo=info.box.lo[1], N=info.bones.neck[1]-lo;
for (const a of angs.split(',').map(Number)) writeFileSync(`${out}/t_${a}.png`,Buffer.from((await p.evaluate((o)=>window.wire(o),{around:a,at:[0,lo+0.80*N,info.bones.hips[2]],tall:0.50*N,w:900,h:900,only:'body|neck|face'})).split(',')[1],'base64')); await close();
