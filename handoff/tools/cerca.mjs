// node cerca.mjs modelo.vrm salida alto(0-1 del suelo al cuello) tam "ang^sub,ang.." [brazo]   primeros planos grandes en barro
import { stage } from './lib.mjs'; import { writeFileSync, mkdirSync } from 'node:fs';
const [,, file, out, y, tall, angs, arm='60', px='700'] = process.argv; mkdirSync(out,{recursive:true});
const { p, info, close } = await stage(file); await p.evaluate((a)=>window.arms(a),+arm);
const lo=info.box.lo[1], N=info.bones.neck[1]-lo;
for (const s of angs.split(',')) { const [a,u=0]=s.split('^').map(Number); writeFileSync(`${out}/z_${a}_${u}.png`, Buffer.from((await p.evaluate((o)=>window.shoot(o),{hair:false,mode:'clay',around:a,up:u,at:[0,lo+N*y,info.bones.hips[2]],tall:N*tall,w:+px,h:+px})).split(',')[1],'base64')); }
await close();
