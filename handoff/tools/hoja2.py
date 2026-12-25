# Hoja de la maxila: mujer (C, media, completa) y hombre (actual, maxila), de perfil, tres cuartos y frente. Usa ex/ex.png (ax.sh ex _ex.txt cara "0,40,90" 1000)
from PIL import Image, ImageDraw, ImageFont
import glob
S='__S__/'; T=1000
F=(glob.glob('/usr/share/fonts/**/DejaVuSans-Bold.ttf',recursive=True)+glob.glob('/usr/share/fonts/**/*Bold*.ttf',recursive=True))[0]
f1,f2=ImageFont.truetype(F,40),ImageFont.truetype(F,24)
a=Image.open(S+'ex/ex.png'); names=[('C','Mandíbula natural'),('D','Maxila a la mitad'),('E','Maxila completa'),('1','Hombre actual'),('2','Hombre con maxila')]
W,top=600,96; X=[c*W+(40 if c>2 else 0) for c in range(5)]; g=Image.new('RGB',(5*W+40,top+3*W-60),(255,255,255)); d=ImageDraw.Draw(g)
for c,(k,n) in enumerate(names):
    d.text((X[c]+20,18),k,fill=(122,47,52) if c<3 else (57,67,92),font=f1); d.text((X[c]+66,33),n,fill=(50,50,60),font=f2)
    for r,b in enumerate([(20,2*T+280,740,3*T),(0,T+280,720,2*T),(100,340,850,1000)]):
        i=a.crop((c*T+b[0],b[1],c*T+b[2],b[3])); i=i.resize((W-6,int(i.size[1]*(W-6)/i.size[0])),3); g.paste(i,(X[c],top+r*W))
g.save('/tmp/claude-0/s/087709990887/scratchpad/maxila.png'); print(g.size)
