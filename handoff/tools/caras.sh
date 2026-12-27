#!/bin/bash
# caras.sh  -> S/lk/w.png y S/lk/m.png: las doce caras de head("..."), de mujer y de hombre, sin pelo, de frente y a 45 grados
S=__S__; cd $S; (cd lab && cargo build --release 2>&1 | grep -E "^(error|warning)|-->" -A6 | head -40)
SIZE=460 ./lab/target/release/lab lab/caras.txt lk bald:0,45 || exit 1
python3 -I - <<'P'
from PIL import Image,ImageDraw
N="soft plain sharp lively doll little keen mature elegant feline merry gentle".split(); w=400
for q in 'wm':
    g=Image.new('RGB',(w*6,w*4))
    for i,n in enumerate(N):
        for j,a in enumerate((0,45)):
            im=Image.open(f'__S__/lk/{q}_{n}_bald_{a}_0.png').convert('RGB'); s=im.width; im=im.crop((int(.16*s),int(.12*s),int(.84*s),int(.84*s))).resize((w,w),3); g.paste(im,(i%6*w,(i//6*2+j)*w)); ImageDraw.Draw(g).text((i%6*w+4,(i//6*2+j)*w+3),n,fill=(200,0,0))
    g.save(f'__S__/lk/{q}.png')
P
