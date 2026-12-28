# caraslamina.py  laminas con nombre de las doce caras vestidas. Antes: SIZE=560 lab/target/release/lab lab/caraslamina.txt lam face:12
from PIL import Image,ImageDraw,ImageFont
S='__S__/'
F=lambda s,b=True: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf'%('-Bold' if b else ''),s)
N=[('soft','Suave','la de siempre'),('plain','Natural','copiada'),('sharp','Afilada','copiada'),('lively','Vivaz','copiada'),('doll','De muñeca','copiada'),('little','De niño','copiada · solo Chica/Chico'),('keen','Decidida','copiada'),('mature','Madura','mezcla'),('elegant','Elegante','mezcla'),('feline','Felina','mezcla'),('merry','Alegre','mezcla'),('gentle','Dulce','mezcla')]
HIS={'soft':'la de siempre','plain':'copiada','keen':'copiada'}; HER={'keen':'rasgos de hombre'}
w=400; top=64
for q,t in(('w','Mujeres'),('m','Hombres')):
    g=Image.new('RGB',(w*6,top+2*(w+58)),(250,250,252)); d=ImageDraw.Draw(g); d.text((18,14),f'{t}: 12 caras',font=F(30),fill=(30,34,60))
    for i,(n,es,how) in enumerate(N):
        if q=='m' and n not in HIS and how.startswith('copiada'): how='rasgos llevados al hombre'+(' · solo Chico' if n=='little' else '')
        if q=='w' and n in HER: how=HER[n]+' llevados a la mujer'
        x,y=i%6*w,top+i//6*(w+58); im=Image.open(f'{S}lam/{q}_{n}_face_12_0.png').convert('RGB').resize((w-8,w-8),3); g.paste(im,(x+4,y)); d.text((x+12,y+w-2),es,font=F(22),fill=(30,34,60)); d.text((x+12,y+w+26),how,font=F(15,False),fill=(110,114,140))
    g.save(f'{S}lam/{t.lower()}.png'); print(g.size)
