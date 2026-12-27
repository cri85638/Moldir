# hoja.py salida.png columnas img…
import sys; from PIL import Image
o,c,*f=sys.argv[1:]; c=int(c); i=[Image.open(x).convert('RGB') for x in f]; w,h=i[0].size; r=-(-len(i)//c)
O=Image.new('RGB',(w*c,h*r),'white'); [O.paste(x.resize((w,h)),(w*(k%c),h*(k//c))) for k,x in enumerate(i)]; O.save(o); print(O.size)
