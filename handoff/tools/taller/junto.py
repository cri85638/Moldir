# junto.py SALIDA ALTO imgs... : las pone una bajo otra, al mismo ancho
import sys
from PIL import Image
W=2000; r=[Image.open(i).convert('RGB') for i in sys.argv[2:]]; r=[i.resize((W,int(i.height*W/i.width))) if i.width>W else i for i in r]
o=Image.new('RGB',(W,sum(i.height for i in r)),'white'); y=0
for i in r: o.paste(i,(0,y)); y+=i.height
o.save(sys.argv[1]); print(o.size)
