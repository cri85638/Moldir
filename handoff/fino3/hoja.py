import sys; from PIL import Image,ImageDraw,ImageFont
S=sys.argv[1]; F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',28); C=640; W=3*C+20; T=(W-30)//4
o=Image.new('RGB',(W,50+3*(C+5)+100+T),'white'); d=ImageDraw.Draw(o); op=lambda p,c=C:Image.open(f'{S}/{p}.png').convert('RGB').resize((c,c),3)
d.text((10,10),'Prueba 2 (la que te gustó)',font=F,fill=(20,20,30))
for i,n in enumerate(['sF','kF','rF']): o.paste(op('fino2/'+n),(i*(C+10),50))
y=50+C+5; d.rectangle([0,y,W,y+46],fill='white'); d.text((10,y+7),'Prueba 3 (nueva)',font=F,fill=(20,20,30)); y+=48
for i,n in enumerate(['sF','kF','rF']): o.paste(op('fino3/'+n),(i*(C+10),y))
y+=C+5
for i,n in enumerate(['pF','bF','hF']): o.paste(op('fino3/'+n),(i*(C+10),y))
y+=C+5; d.rectangle([0,y,W,y+46],fill='white'); d.text((10,y+7),'Cualquier tono',font=F,fill=(20,20,30)); y+=48
for i,n in enumerate(['t1','t2','t3','t4']): o.paste(op('fino3/'+n,T),(i*(T+10),y))
o.crop((0,0,W,y+T)).save(S+'/pelo_fino_3.png'); print(W,y+T)
