// node mallavarias.mjs modelo.vrm salida brazos "ang,.." [todo]   cuerpo entero a escala fija (2.05 m de alto de imagen), suelo abajo; con "todo", ropa y pelo tambien
import { stage } from './lib.mjs'; import { writeFileSync, mkdirSync } from 'node:fs';
const [,, file, out, arm, angs, todo] = process.argv; mkdirSync(out,{recursive:true}); const { p, info, close } = await stage(file);
await p.evaluate((a)=>window.arms(a),+arm); const lo=info.box.lo[1];
for (const a of angs.split(',').map(Number)) writeFileSync(`${out}/f_${a}.png`,Buffer.from((await p.evaluate((o)=>window.wire(o),{around:a,at:[0,lo+0.955,info.bones.hips[2]],tall:2.0,w:900,h:1800,only:todo?'.':'body|neck|face',hair:!!todo})).split(',')[1],'base64'));
await close();
