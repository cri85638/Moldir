# reparto.py salida titulo ancho_celda "ang:Etiqueta,.." "nombre|linea 2|carpeta" ...   columnas = figuras, filas = angulos
import sys; from PIL import Image, ImageDraw, ImageFont
out,title,w,angs,*cols=sys.argv[1:]; w=int(w); h=2*w; F=lambda s,b=True: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),s)
angs=[a.split(':') for a in angs.split(',')]; cols=[c.split('|') for c in cols]; cut=0
g=Image.new('RGB',(len(cols)*w+16,118+len(angs)*(h-2*cut)),'white'); d=ImageDraw.Draw(g); d.text((12,10),title,font=F(28),fill=(30,30,50))
for i,(n,l,f) in enumerate(cols):
    x=8+i*w+w/2; d.text((x,56),n,font=F(20),fill=(40,90,150),anchor='ma'); d.text((x,82),l,font=F(14,False),fill=(90,90,110),anchor='ma')
    for j,(a,_) in enumerate(angs):
        im=Image.open(f'{f}/f_{a}.png').convert('RGB').resize((w,h),Image.LANCZOS).crop((0,cut,w,h-cut)); g.paste(im,(8+i*w,112+j*(h-2*cut)))
for j,(a,t) in enumerate(angs): d.text((12,116+j*(h-2*cut)),t,font=F(15),fill=(180,40,40))
g.save(out); print(g.size)
