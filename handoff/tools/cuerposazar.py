# cuerposazar.py base salida n semilla [extremos]   cuerpos con TODAS las medidas al azar en el rango del lenguaje, SIEMPRE vestidos (camiseta y short o pantalon)
import sys, os, subprocess, random
from PIL import Image, ImageDraw, ImageFont
S='__S__'; base,out,n,seed=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4]); ex=len(sys.argv)>5; R=random.Random(seed)
C=dict(heads=(5.5,8.2),legs=(.75,1.2),shoulders=(.75,1.35),chest=(.85,1.25),bust=(0,3),glutes=(0,3),muscle=(0,2),waist=(.75,1.4),hips=(.85,1.25),arms=(.8,1.2),arm_width=(.7,1.6),leg_width=(.7,1.5),neck=(.75,1.4),hands=(.7,1.4),feet=(.7,1.4),male=(0,.5) if base=='woman' else (.5,1))
if base in('woman','man'): C['heads']=(6.8,8.2)
L=[]
for i in range(n):
    w=R.choice(['','slim','athletic','muscular','stout','petite']+(['curvy'] if base=='woman' else [])) if not ex else ''
    v=' '.join(f'{k}={round(R.choice(r) if ex else R.uniform(*r),3)}' for k,r in C.items())
    ropa=R.choice(['wear tshirt | wear shorts','wear tshirt | wear pants','wear shirt | wear pants','wear shirt | wear skirt'] if base in('woman','girl') else ['wear tshirt | wear shorts','wear tshirt | wear pants','wear shirt | wear pants'])
    L.append(f"c{i} {base} | body {w} {v} | hair {'ponytail' if base in('woman','girl') else 'short'} | {ropa}")
f=f'{S}/lab/_ca_{os.path.basename(out)}.txt'; open(f,'w').write('\n'.join(L)+'\n'); d=f'{S}/ex/ca_{os.path.basename(out)}'
subprocess.run([S+'/lab/target/release/lab',f,d,'full:0,75'],env={**os.environ,'SIZE':'420'},check=True)
im=Image.open(f'{d}/c0_full_0_0.png'); w=150; h=round(w*im.height/im.width); m=9; g=Image.new('RGB',(m*(2*w+6),(n+m-1)//m*(h+6)),'white'); D=ImageDraw.Draw(g); F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',14)
for i in range(n):
    x,y=i%m*(2*w+6),i//m*(h+6)
    for a,ang in enumerate(('0','75')): g.paste(Image.open(f'{d}/c{i}_full_{ang}_0.png').convert('RGB').resize((w,h),Image.LANCZOS),(x+a*w,y))
    D.text((x+4,y+2),str(i),font=F,fill=(200,30,30))
g.save((out if out.startswith('/') else S+'/'+out)+'.png'); print(g.size)
