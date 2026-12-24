// node malla.mjs modelo.vrm salida alto tam "ang^sub,.." [brazo] [px]   solo lineas de la malla
import { stage } from './lib.mjs'; import { writeFileSync, mkdirSync } from 'node:fs';
const [,, file, out, y, tall, angs, arm='60', px='1000', x='0'] = process.argv; mkdirSync(out,{recursive:true});
const { p, info, close } = await stage(file); await p.evaluate((a)=>window.arms(a),+arm); const only=process.env.PARTE;
const lo=info.box.lo[1], N=info.bones.neck[1]-lo;
for (const s of angs.split(',')) { const [a,u=0]=s.split('^').map(Number); writeFileSync(`${out}/m_${a}_${u}.png`, Buffer.from((await p.evaluate((o)=>window.wire(o),{around:a,up:u,at:[N*x,lo+N*y,info.bones.hips[2]],tall:N*tall,w:+px,h:+px,...(only?{only}:{})})).split(',')[1],'base64')); }
await close();
