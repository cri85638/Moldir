from PIL import Image, ImageDraw, ImageFont
import glob
S='__S__/'; T=1000
F=(glob.glob('/usr/share/fonts/**/DejaVuSans-Bold.ttf',recursive=True)+glob.glob('/usr/share/fonts/**/*Bold*.ttf',recursive=True))[0]
f1,f2=ImageFont.truetype(F,46),ImageFont.truetype(F,28)
a=Image.open(S+'ex/op.png'); names=[('A','Actual'),('B','Menos retraída'),('C','Proyección natural')]
W,top=720,110; g=Image.new('RGB',(3*W,top+720+720+620),(255,255,255)); d=ImageDraw.Draw(g)
for c,(k,n) in enumerate(names):
    d.text((c*W+24,14),k,fill=(122,47,52),font=f1); d.text((c*W+76,28),n,fill=(50,50,60),font=f2)
    p=a.crop((c*T,2*T+280,c*T+720,3*T)); g.paste(p,(c*W,top))
    g.paste(a.crop((c*T,T+280,c*T+720,2*T)),(c*W,top+720))
    g.paste(a.crop((c*T+140,380,c*T+140+720,1000)),(c*W,top+1440))
for c in (1,2): d.line((c*W,0,c*W,g.size[1]),fill=(255,255,255),width=6)
g.save('/tmp/claude-0/s/087709990887/scratchpad/mandibulas.png'); print(g.size)
