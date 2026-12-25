from PIL import Image
D='/root/.claude/uploads/c63c69a8-6c1e-5a98-9f92-60e7765238a1/'; S='__S__/ex/ex.png'
a=Image.open(S); T=a.size[1]//3
def ref(n,b,w,flip=False):
    i=Image.open(D+n).convert('RGB'); f=i.size[0]/w; c=i.crop([int(v*f) for v in b]); return c.transpose(Image.FLIP_LEFT_RIGHT) if flip else c
def our(c,r,b): return a.crop([int(c*T+b[0]*T),int(r*T+b[1]*T),int(c*T+b[2]*T),int(r*T+b[3]*T)])
H=640; rows=[[ref('e71adee0-image.jpg',(250,320,470,610),1168,True),our(2,2,(.04,.42,.54,1.0)),ref('e71adee0-image.jpg',(660,300,1010,580),1168),our(2,0,(.05,.36,.98,1.0))],
 [ref('0d58fbd6-image.png',(180,600,640,1090),924),ref('1473e39c-image.png',(30,400,270,620),924),our(4,2,(.0,.42,.62,1.0)),our(4,0,(.05,.36,.98,1.0))]]
g=Image.new('RGB',(2700,2*H),'white')
for j,r in enumerate(rows):
    x=0
    for c in r: c=c.resize((int(c.size[0]*H/c.size[1]),H),3); g.paste(c,(x,j*H)); x+=c.size[0]+8
g.save('__S__/ex/zz.png')
