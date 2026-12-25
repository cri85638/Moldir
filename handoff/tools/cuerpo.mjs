// node cuerpo.mjs model.vrm out   cuerpo entero y primeros planos en barro, brazos a 60 grados
import { stage } from './lib.mjs'; import { writeFileSync, mkdirSync } from 'node:fs';
const [,, file, out] = process.argv; mkdirSync(out,{recursive:true});
const { p, info, close } = await stage(file);
await p.evaluate(()=>window.arms(60));
const B=info.bones, lo=info.box.lo[1], neck=B.neck[1]-lo; // escala: suelo a base del cuello
const solo=process.env.SOLO; const shot=async(n,o)=>(!solo||n.startsWith(solo)||(solo==='mano'&&n.startsWith('brazo')))&&writeFileSync(`${out}/${n}.png`, Buffer.from((await p.evaluate((o)=>window.shoot(o),{hair:false,mode:'clay',...o})).split(',')[1],'base64'));
for (const a of [0,45,90,135,180]) await shot(`todo_${a}`,{around:a,at:[0,lo+neck*0.60,B.hips[2]],tall:neck*1.30,w:480,h:960});
const mid=(k)=>[0,lo+neck*k,B.hips[2]];
for (const a of [0,45,90,135,180]) { await shot(`torso_${a}`,{around:a,at:mid(0.80),tall:neck*0.50}); await shot(`cadera_${a}`,{around:a,at:mid(0.57),tall:neck*0.36}); await shot(`pierna_${a}`,{around:a,at:mid(0.30),tall:neck*0.62}); }
const f=B.leftFoot; for (const [a,u] of [[0,20],[45,25],[90,0],[180,10]]) await shot(`pie_${a}`,{around:a,up:u,at:[f[0],f[1]-neck*0.02,f[2]+neck*0.04],tall:neck*0.20});
await p.evaluate(()=>window.arms(0));
const e=await p.evaluate(()=>window.where('leftLowerArm')),h=await p.evaluate(()=>window.where('leftHand')); const L=h[0]-e[0];
for (const [n,a,u] of [['frente',0,0],['arriba',0,89],['abajo',0,-89]]) { await shot(`brazo_${n}`,{around:a,up:u,at:[e[0]+0.1*L,e[1],e[2]],tall:L*2.7}); }
for (const [n,a,u] of [['dorso',0,89],['palma',0,-89],['canto',0,0],['oblicua',45,40]]) await shot(`mano_${n}`,{around:a,up:u,at:[h[0]+0.36*L,h[1],h[2]],tall:L*1.05});
writeFileSync(out+'/info.json',JSON.stringify(info)); await close();
