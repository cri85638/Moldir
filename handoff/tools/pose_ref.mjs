// node pose_ref.mjs model.vrm out names   clay views of the shoulder with the arm at several heights
import { stage } from './lib.mjs'; import { writeFileSync, mkdirSync } from 'node:fs';
const [,, file, out, only='body|skin|face', cx='0.6'] = process.argv; mkdirSync(out,{recursive:true});
const { p, info, close } = await stage(file);
console.log(JSON.stringify(info.names));
for (const [n,deg] of [['abajo',70],['medio',45],['cruz',0],['alto',-60]]) {
  const b = await p.evaluate((d)=>window.arms(d), deg);
  const H = info.box.hi[1]-info.box.lo[1]; const at=[b[0],b[1]-0.035*H,b[2]];
  for (const [a,u] of [[0,0],[45,0],[45,-30],[90,0],[135,0],[180,0]]) writeFileSync(`${out}/${n}_${a}_${u}.png`, Buffer.from((await p.evaluate((o)=>window.shoot(o),{around:a,up:u,at,tall:0.19*H,w:400,h:400,hair:false,mode:'clay',only})).split(',')[1],'base64'));
}
await close();
