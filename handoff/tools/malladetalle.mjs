// node malladetalle.mjs modelo.vrm salida   malla de cerca: axila en cuatro posturas, mano y pie
import { stage } from './lib.mjs'; import { writeFileSync, mkdirSync } from 'node:fs';
const [,, file, out] = process.argv; mkdirSync(out,{recursive:true}); const { p, info, close } = await stage(file);
const N=info.bones.neck[1]-info.box.lo[1]; const w=async(n,o)=>writeFileSync(`${out}/d_${n}.png`,Buffer.from((await p.evaluate((o)=>window.wire(o),{w:900,h:900,...o})).split(',')[1],'base64')); const at=(n)=>p.evaluate((n)=>window.where(n),n);
for (const [n,g,a,u] of [['abajo',70,40,0],['medio',45,40,0],['cruz',0,40,-25],['alto',-60,40,0]]) { const b=await p.evaluate((g)=>window.arms(g),g); await w(n,{around:a,up:u,at:[b[0]*0.95,b[1]-0.05*N,b[2]],tall:0.24*N}); }
await p.evaluate(()=>window.arms(0)); const h=await at('leftHand'), f=await at('leftFoot');
await w('dorso',{up:89,at:[h[0]+0.055*N,h[1],h[2]+0.012*N],tall:0.17*N}); await w('palma',{up:-89,at:[h[0]+0.055*N,h[1],h[2]+0.012*N],tall:0.17*N});
await w('pie',{around:50,up:25,at:[f[0]-0.01*N,f[1]-0.03*N,f[2]+0.035*N],tall:0.19*N}); await close();
