# Calca el trazo rojo del usuario (IMG_3760) sobre el render de perfil (vista cara, 90 grados), y lo pone al lado de su foto.
from PIL import Image, ImageDraw
import numpy as np, sys
S='__S__/'; src=sys.argv[1]; size=int(sys.argv[2])
i=Image.open('/root/.claude/uploads/c63c69a8-6c1e-5a98-9f92-60e7765238a1/ff9848fa-image.jpg').convert('RGB'); a=np.asarray(i).astype(int); f=i.size[0]/924
r,g,b=a[...,0],a[...,1],a[...,2]; red=(r>200)&(g<95)&(b<90); red[:int(1470*f)]=False
ys,xs=np.where(red); X,Y=xs/f,ys/f
h=.285-(Y-1633)/1142; z=.034-(X-162)/1142
im=Image.open(src).convert('RGB'); k=size/1.02
px=size/2-(z-ZC if False else z-float(sys.argv[3]))*k; py=size/2-(h-float(sys.argv[4]))*k
big=4; im2=im.resize((size*big//2,size*big//2),3); d=ImageDraw.Draw(im2); s=big/2
for x,y in zip(px*s,py*s): d.point((x,y),fill=(255,0,0))
c=im2.crop([int(v*s) for v in (size*.02,size*.50,size*.42,size*1.0)]); 
o=i.crop([int(v*f) for v in (40,1440,440,1990)]); o=o.resize((int(o.size[0]*c.size[1]/o.size[1]),c.size[1]))
g=Image.new('RGB',(c.size[0]+o.size[0],c.size[1])); g.paste(o,(0,0)); g.paste(c,(o.size[0],0)); g.save(S+'ex/zz.png'); print(g.size)
