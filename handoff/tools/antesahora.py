# antesahora.py salida "nombres" "vistas" ancho   compara ex/antes con lo de ahora (reparto lab/castb.txt)
import sys, os, subprocess
from PIL import Image, ImageDraw, ImageFont
S='__S__'; out,names,views,c=sys.argv[1],sys.argv[2].split(),sys.argv[3].split(),int(sys.argv[4])
F=lambda s: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',s); d=S+'/ex/ahora'
kinds={}
for v in views: k,a=v.split(':'); kinds.setdefault(k,[]).append(a)
subprocess.run([S+'/lab/target/release/lab',S+'/lab/castb.txt',d]+[f'{k}:{",".join(a)}' for k,a in kinds.items()],env={**os.environ,'SIZE':'420','ONLY':','.join(names)},check=True)
V=[v.split(':') for v in views]; g=Image.new('RGB',(70+2*len(V)*c+10,24+len(names)*(c+4)),'white'); D=ImageDraw.Draw(g); D.text((80,4),'ANTES',font=F(14),fill=(180,40,40)); D.text((80+len(V)*c+10,4),'AHORA',font=F(14),fill=(40,120,60))
for j,n in enumerate(names):
    D.text((4,24+j*(c+4)+c/2),n,font=F(13),fill=(40,40,60))
    for q,dd in enumerate((S+'/ex/antes',d)):
        for i,(k,a) in enumerate(V): g.paste(Image.open(f'{dd}/{n}_{k}_{a}_0.png').convert('RGB').resize((c,c),Image.LANCZOS),(70+q*(len(V)*c+10)+i*c,24+j*(c+4)))
g.save(out if out.startswith('/') else '__S__/'+out); print(g.size)
