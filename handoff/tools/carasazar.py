# carasazar.py base salida n semilla [modo]   caras con TODOS los controles de cabeza, nariz, boca, ojos, pestanas y cejas al azar en el rango del lenguaje
# modo: uniforme | extremos (cada control a un extremo o al otro)
import sys, os, subprocess, random
from PIL import Image, ImageDraw, ImageFont
S='__S__'; base,out,n,seed=sys.argv[1],sys.argv[2],int(sys.argv[3]),int(sys.argv[4]); modo=sys.argv[5] if len(sys.argv)>5 else 'uniforme'; R=random.Random(seed)
C={'head':dict(width=(.85,1.15),depth=(.85,1.15),crown=(.85,1.2),cheeks=(.88,1.15),jaw=(.85,1.2),chin=(.6,1.5),point=(0,1),ears=(.6,1.5),blush=(0,1)),'nose':dict(size=(0,1.8),y=(-4,4)),'mouth':dict(width=(.5,1.8),y=(-4,4)),
 'eyes':dict(width=(.7,1.4),height=(.55,1.8),gap=(.85,1.2),y=(-5,5),tilt=(-12,12),lid=(0,.6),peak=(-1,1),top=(-1,1),bottom=(-1,1),inner=(-.6,.6),outer=(-.6,.6),iris=(.7,1.25),pupil=(.4,1.7),shine=(0,1.7),fold=(0,2)),
 'lashes':dict(size=(.4,1.7),flick=(-.6,.8),band=(.3,2),wing=(0,2),long=(0,2),lower=(0,2)),'brows':dict(size=(0,2.8),y=(-4,5),tilt=(-20,20),arch=(-1,2),peak=(.15,.9),corner=(0,1),length=(.2,1.4),inner=(0,2),outer=(0,2))}
EY='round almond doe bright child gentle droopy sleepy hooded cat upturned fox sharp stern hero narrow elegant flat smiling siren vixen languid regal doll fluffy bambi idol block blade serpent lady owl simple glam diva magical puppet sly button smoky'.split()
BR='natural soft straight flat arched high angled round thin thick bushy sharp fierce stern gentle worried long short tapered ribbon leaf bow comma dot bean slash corner wistful slit'.split()
IR='sky sapphire navy ice aqua teal mint emerald jade lime olive gold amber honey hazel brown coffee ruby coral rose violet lavender silver sunset ocean aurora galaxy flame copper wine'.split()
HA=['bob','long','ponytail','twin_tails','messy','wolf','short','hime','braid','curly'] if base in('girl','woman') else ['short','messy','spiky','wolf','slick','undercut','curly','page']
def val(a,b): return round(R.uniform(a,b) if modo=='uniforme' else R.choice((a,b)),3)
L=[]
for i in range(n):
    p=[]
    for k,d in C.items():
        w={'eyes':R.choice(EY),'brows':R.choice(BR)}.get(k,''); p.append(f"{k} {w} "+' '.join(f'{q}={val(*r)}' for q,r in d.items()))
    p.insert(3,'iris '+R.choice(IR)); h=R.choice(HA); p.append(f'hair {h} color=#{R.choice(["5a3a28","2f3558","b8763c","8a4a6a","d8c08a","6a6f7a","a8483a","3d6b5c"])} seed={R.randint(1,60)}'); p.append('bangs '+R.choice(['none','parted','swept','parted']))
    L.append(f'c{i} {base} | '+' | '.join(p))
f=f'{S}/lab/_az_{os.path.basename(out)}.txt'; open(f,'w').write('\n'.join(L)+'\n'); d=f'{S}/ex/az_{os.path.basename(out)}'
subprocess.run([S+'/lab/target/release/lab',f,d,'cara:0,35'],env={**os.environ,'SIZE':'330'},check=True)
c=200; m=6; g=Image.new('RGB',(m*(2*c+6),(n+m-1)//m*(c+6)),'white'); D=ImageDraw.Draw(g); F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',14)
for i in range(n):
    x,y=i%m*(2*c+6),i//m*(c+6)
    for a,ang in enumerate(('0','35')): g.paste(Image.open(f'{d}/c{i}_cara_{ang}_0.png').convert('RGB').resize((c,c),Image.LANCZOS),(x+a*c,y))
    D.text((x+4,y+2),str(i),font=F,fill=(200,30,30))
g.save((out if out.startswith('/') else S+'/'+out)+'.png'); print(g.size)
