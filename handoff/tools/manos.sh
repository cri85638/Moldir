#!/bin/bash
# manos.sh salida base "formas" "angulos"   cada forma de la mano de cerca (personaje VESTIDO, manga larga, brazos en T)
S=__S__; cd $S; F=lab/_ma_$1.txt; : > $F; for h in $3; do echo "$h $2 pose=${POSE:-t} hands=$h | wear shirt | wear pants" >> $F; done; mkdir -p ex/ma_$1; v=""; for a in ${4//,/ }; do v+="$a,"; done
SIZE=${SIZE:-300} ./lab/target/release/lab $F ex/ma_$1 hand:${v%,} || exit 1
python3 -I - "$1" "$3" "$4" <<'P'
import sys; from PIL import Image,ImageDraw
S='__S__/ex/'; n=sys.argv[2].split(); A=sys.argv[3].split(','); f=lambda h,a:Image.open(f"{S}ma_{sys.argv[1]}/{h}_hand_{a.split('^')[0]}_{a.split('^')[1] if '^' in a else 0}.png").convert('RGB')
w=f(n[0],A[0]).width; g=Image.new('RGB',(len(n)*w,len(A)*w+16),'white'); D=ImageDraw.Draw(g)
for i,h in enumerate(n):
    D.text((i*w+4,2),h,fill=(180,30,30))
    for j,a in enumerate(A): g.paste(f(h,a),(i*w,16+j*w))
g.save(S+sys.argv[1]+'.png'); print(g.size)
P
