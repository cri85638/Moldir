import sys; from PIL import Image,ImageDraw,ImageFont
S=sys.argv[1]; F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',28); C=640
o=Image.new('RGB',(3*C+20,50+2*C+10+50+2*C+10),'white'); d=ImageDraw.Draw(o); op=lambda p:Image.open(p).convert('RGB').resize((C,C),3)
for i,t in enumerate(['Anime','Prueba 1 (no te convencía)','Prueba 2 (nueva)']): d.text((i*(C+10)+10,10),t,font=F,fill=(20,20,30))
for j,n in enumerate('sk'):
    for i,p in enumerate([f'fino/{n}A',f'fino/{n}F',f'fino2/{n}F']): o.paste(op(f'{S}/{p}.png'),(i*(C+10),50+j*(C+5)))
y=50+2*C+10; d.text((10,y+10),'También con los peinados medievales, trenzas incluidas',font=F,fill=(20,20,30))
for i,p in enumerate(['pF','hF','vF','rF','mF','zF']): o.paste(op(f'{S}/fino2/{p}.png'),(i%3*(C+10),y+50+i//3*(C+5)))
o.save(S+'/pelo_fino_2.png')
