from PIL import Image, ImageDraw, ImageFont
S='__S__/'; f=ImageFont.load_default(30); g=Image.new('RGB',(2000,2260),'white'); d=ImageDraw.Draw(g)
def crop(im,k): w,h=im.size; return im.crop(tuple(int(v*w) for v in k)).resize((660,530),Image.LANCZOS)
for r,(t,n,p,k) in enumerate((('ORIGINAL: Sakurada','K',0,(.18,.42,.82,.934)),('NUESTRO: hombre','k',1,(.16,.36,.84,.906)),('ORIGINAL: Shino','W1',0,(.16,.32,.84,.866)),('NUESTRA: mujer','w',1,(.16,.36,.84,.906)))):
    d.text((12,r*565+1),t,fill=(0,90,30) if p else (170,0,0),font=f)
    for c,a in enumerate((45,60,90)):
        g.paste(crop(Image.open(S+(f'hd/{n}_bald_{a}_0.png' if p else f'pro/{n}/bald_toon_{a}.png')).convert('RGB'),k),(c*667,r*565+35))
g.save(S+'mandibula.png')
