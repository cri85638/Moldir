#!/bin/bash
# azar.sh semilla   13 adultos al azar, uno por cuerpo: S/azar/{mujeres,hombres,caras}.png, .vrm y recetas .sculta
S=__S__; cd $S/lab; cargo build --release 2>&1 | grep -E "^error" -A9; rm -rf ../azar; python3 ../tools/azar.py $1 > ../azar.log; FIJO=1 TALL=1 VRM=1 SIZE=1000 ./target/release/lab azar.txt ../azar full:20,180 face:20
python3 -I - <<'P'
from PIL import Image, ImageDraw, ImageFont
S='__S__/'; F=lambda s,b=True: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),s)
es=dict(slim='delgad',athletic='atlétic',muscular='musculos',curvy='con curvas',stout='robust',petite='menud'); L=[l.split() for l in open(S+'lab/azar.txt')]; T=[]
for l in L:
    b=l[l.index('body')+1]; o='a' if l[1]=='woman' else 'o'; T.append((l[0],l[1],'normal' if b not in es else es[b]+('' if b=='curvy' else o),[float(x) for x in open(f'{S}azar/{l[0]}.tall').read().split()]))
for who,name,title in (('woman','mujeres','Siete mujeres adultas al azar, una por tipo de cuerpo'),('man','hombres','Seis hombres adultos al azar, uno por tipo de cuerpo')):
    X=[t for t in T if t[1]==who]; w=322; h=round(w*1666/714); g=Image.new('RGB',(len(X)*w,118+2*h),'white'); d=ImageDraw.Draw(g); d.text((14,10),title,font=F(28),fill=(30,30,50))
    for i,(n,_,b,t) in enumerate(X):
        d.text((i*w+w/2,56),n.capitalize(),font=F(22),fill=(40,90,150),anchor='ma'); d.text((i*w+w/2,86),f'{b}, {t[1]:.2f} m'.replace('.',','),font=F(16,False),fill=(80,80,100),anchor='ma')
        for j,a in enumerate((20,180)): g.paste(Image.open(f'{S}azar/{n}_full_{a}_0.png').convert('RGB').resize((w,h),Image.LANCZOS),(i*w,116+j*h))
    g.save(f'{S}azar/{name}.png')
c=420; g=Image.new('RGB',(5*c,3*(c+40)+60),'white'); d=ImageDraw.Draw(g); d.text((14,10),'Las trece caras',font=F(28),fill=(30,30,50))
for i,(n,_,b,_t) in enumerate(T): g.paste(Image.open(f'{S}azar/{n}_face_20_0.png').convert('RGB').resize((c,c),Image.LANCZOS),(i%5*c,60+i//5*(c+40))); d.text((i%5*c+c/2,66+i//5*(c+40)+c),f'{n.capitalize()} ({b})',font=F(18),fill=(40,90,150),anchor='ma')
g.save(S+'azar/caras.png')
P
