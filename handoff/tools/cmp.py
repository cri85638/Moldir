from PIL import Image
A=(0,45,60,90); g=Image.new('RGB',(2000,2000),'white')
for r,(n,p) in enumerate((('K',0),('k',1),('W1',0),('w',1))):
    for c,a in enumerate(A):
        im=Image.open(f'hd/{n}_bald_{a}_0.png' if p else f'pro/{n}/bald_toon_{a}.png').convert('RGB')
        im=im.crop((60,60,640,640)) if p else im.crop((60,60,440,440)) if False else im
        g.paste(im.resize((500,500),Image.LANCZOS),(c*500,r*500))
g.save('cmp1.png')
