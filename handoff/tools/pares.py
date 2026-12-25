# pares.py salida titulo alto "col:archivo" ...  -- filas: "Etiqueta=carpeta"
import sys; from PIL import Image, ImageDraw, ImageFont
out,title,h,cols,*rows=sys.argv[1:]; h=int(h); F=lambda s: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',s)
cols=[c.split(':') for c in cols.split(',')]; ims=[[Image.open(f"{r.split('=')[1]}/{f}.png").convert('RGB') for _,f in cols] for r in rows]
ims=[[i.resize((round(i.width*h/i.height),h),Image.LANCZOS) for i in l] for l in ims]
W=sum(i.width+8 for i in ims[0])+8; H=56+28+len(rows)*(h+38); g=Image.new('RGB',(W,H),'white'); d=ImageDraw.Draw(g); d.text((10,12),title,font=F(26),fill=(30,30,50)); x=8
for (t,_),i in zip(cols,ims[0]): d.text((x+i.width/2,58),t,font=F(17),fill=(90,90,110),anchor='ma'); x+=i.width+8
y=84
for r,l in zip(rows,ims):
    d.text((10,y+4),r.split('=')[0],font=F(21),fill=(180,40,40) if 'NUESTR' in r else (40,90,150)); x=8
    for i in l: g.paste(i,(x,y+34)); x+=i.width+8
    y+=h+38
g.save(out)
