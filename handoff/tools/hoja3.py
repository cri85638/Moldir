from PIL import Image, ImageDraw, ImageFont
import glob
S='__S__/'; F=(glob.glob('/usr/share/fonts/**/DejaVuSans-Bold.ttf',recursive=True)+glob.glob('/usr/share/fonts/**/*Bold*.ttf',recursive=True))[0]; f=ImageFont.truetype(F,34)
a,b=Image.open(S+'ex/pl0.png'),Image.open(S+'ex/pl.png'); W=700; g=Image.new('RGB',(4*W,2*(W+64)),'white'); d=ImageDraw.Draw(g)
for j,(im,t) in enumerate(((a,'Antes'),(b,'Ahora'))):
    d.text((20,j*(W+64)+12),t,fill=(57,67,92),font=f)
    for r in range(4): g.paste(im.crop((60,r*800+100,760,r*800+800)),(r*W,j*(W+64)+64))
g.save('/tmp/claude-0/s/087709990887/scratchpad/hombre_antes_y_ahora.png')
g,h=Image.open(S+'ex/ge.png'),Image.open(S+'ex/gh.png'); T=1300; s=640; o=Image.new('RGB',(5*s,2*s+110),'white'); d=ImageDraw.Draw(o)
for c,n in enumerate(('Alegre','Enojo','Tristeza','Sorpresa','Hablando')):
    d.text((c*s+20,10),n,fill=(57,67,92),font=f)
    for j,im in enumerate((g,h)): o.paste(im.crop((c*T,0,c*T+T,T)).resize((s,s),3),(c*s,60+j*s))
o.crop((0,0,5*s,60+2*s)).save('/tmp/claude-0/s/087709990887/scratchpad/gestos.png')
e=[Image.open(S+f'ca_{n}_a.png').convert('RGB') for n in ('pc','movil')]; k=Image.new('RGB',(1240+412,860),'white'); k.paste(e[0],(0,0)); k.paste(e[1],(1240,0)); k.save(S+'ex/zz.png')
