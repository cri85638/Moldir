# extremos.py base salida ang "parte.clave=v,v;..." [ancho]   una fila por control, una columna por valor (y el normal), cara con pelo y ropa
import sys, os, subprocess
from PIL import Image, ImageDraw, ImageFont
S='__S__'; base,out,angs,spec=sys.argv[1:5]; c=int(sys.argv[5]) if len(sys.argv)>5 else 250; extra=sys.argv[6] if len(sys.argv)>6 else ''; V=os.environ.get('VISTA','face')
F=lambda s,b=True: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),s)
rows=[]; lines=[f'n0 {base}'+(' | '+extra if extra else '')]
for i,r in enumerate(spec.split(';')):
    k,vs=r.split('='); p,q=k.strip().split('.'); vs=vs.split(','); cells=[]
    for j,v in enumerate(vs):
        n=f'r{i}_{j}'; cells.append((n,v)); lines.append(f'{n} {base}'+(' | '+extra if extra else '')+f' | {p} {q}={v}')
    rows.append((k,cells))
d=f'{S}/ex/{os.path.basename(out)}'; os.makedirs(d,exist_ok=True); f=f'{S}/lab/_ex_{os.path.basename(out)}.txt'; open(f,'w').write('\n'.join(lines)+'\n')
A=angs.split(','); subprocess.run([f'{S}/lab/target/release/lab',f,d,V+':'+angs],env={**os.environ,'SIZE':str(int(c*1.2))},check=True)
n=max(len(r[1]) for r in rows); w=len(A)*c; g=Image.new('RGB',(120+(n+1)*(w+6),24+len(rows)*(c+4)),'white'); D=ImageDraw.Draw(g); D.text((130,4),'normal',font=F(14),fill=(40,90,150))
for i,(k,cells) in enumerate(rows):
    y=24+i*(c+4); D.text((4,y+c/2-16),k.split('.')[0],font=F(13),fill=(60,60,80)); D.text((4,y+c/2),k.split('.')[1],font=F(15),fill=(180,40,40))
    for j,(m,v) in enumerate([('n0','')]+cells):
        for a,ang in enumerate(A): g.paste(Image.open(f'{d}/{m}_{V}_{ang}_0.png').convert('RGB').resize((c,c),Image.LANCZOS),(120+j*(w+6)+a*c,y))
        D.text((124+j*(w+6),y+2),v,font=F(14),fill=(20,20,20))
g.save((out if out.startswith('/') else S+'/'+out).removesuffix('.png')+'.png'); print(g.size)
