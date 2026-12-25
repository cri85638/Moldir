import sys; from PIL import Image
S,o,c,*n=sys.argv[1:]; c=int(c); a=[Image.open(f'{S}/fino3/{x}.png' if '/' not in x else f'{S}/{x}.png').convert('RGB') for x in n]; w=a[0].size[0]
r=-(-len(a)//c); im=Image.new('RGB',(w*c,w*r)); [im.paste(x.resize((w,w)),(i%c*w,i//c*w)) for i,x in enumerate(a)]; im.save(f'{S}/{o}.png'); print(im.size)
