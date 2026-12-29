# rotula.py SALIDA fila.png "nombre|nombre…" [fila.png "…"]… : pone una fila bajo otra con el nombre de cada figura
import sys
from PIL import Image, ImageDraw, ImageFont
F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',30)
rows=[]
for p,n in zip(sys.argv[2::2],sys.argv[3::2]):
    p=Image.open(p).convert('RGB'); i=Image.new('RGB',(p.width,p.height+56),(232,236,243)); i.paste(p,(0,0)); d=ImageDraw.Draw(i); names=n.split('|'); w=(i.width)/len(names)
    for k,t in enumerate(names):
        b=d.textbbox((0,0),t,font=F); x=(k+0.5)*w-(b[2]-b[0])/2; y=i.height-54; d.rounded_rectangle((x-14,y,x+b[2]-b[0]+14,y+48),12,fill=(255,255,255)); d.text((x,y+4),t,font=F,fill=(40,50,80))
    rows.append(i)
W=max(i.width for i in rows); o=Image.new('RGB',(W,sum(i.height for i in rows)),'white'); y=0
for i in rows: o.paste(i,(0,y)); y+=i.height
o.save(sys.argv[1]); print(o.size)
