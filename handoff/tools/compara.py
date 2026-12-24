# compara.py salida.png titulo  fila "etiqueta|ruta1|ruta2.."  ; primera fila: "|columna1|columna2.."   sin rutas: "=Seccion"
import sys; from PIL import Image, ImageDraw, ImageFont
out,title,cw,*rows=sys.argv[1:]; cw=int(cw); F=lambda s,b=True: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),s)
rows=[r.split('|') for r in rows]; n=max(map(len,rows))-1; W=n*(cw+10)+10; ims=[]; y=64
for r in rows: ims.append(y); y+= 40 if len(r)<3 and r[0].startswith('=') else (30 if r[0]=='' else cw+40)
g=Image.new('RGB',(W,y+6),'white'); d=ImageDraw.Draw(g); d.text((12,14),title,font=F(28),fill=(30,30,50))
for r,y in zip(rows,ims):
    if r[0].startswith('='): d.text((12,y+6),r[0][1:],font=F(24),fill=(180,40,40)); continue
    if r[0]=='':
        for i,t in enumerate(r[1:]): d.text((10+i*(cw+10)+cw/2,y+4),t,font=F(19,False),fill=(70,70,90),anchor='ma')
        continue
    d.text((12,y+4),r[0],font=F(22),fill=(30,30,50))
    for i,p in enumerate(r[1:]): im=Image.open(p).convert('RGB'); g.paste(im.resize((cw,cw),Image.LANCZOS),(10+i*(cw+10),y+34))
g.save(out)
