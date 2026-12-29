#!/usr/bin/env bash
# caras22.sh SALIDA BASE caras… : de fábrica antes (tip=0) arriba y ahora abajo, de frente
S=__S__; cd $S/lab; o=$1; b=$2; shift 2; f=(); for p in "tip=0" "tip=0.4"; do a=(); for l in "$@"; do a+=("$b pose=relaxed tela=no | head $l $p"); done; timeout 100 ./target/release/examples/foto $S/c22_$b$p.png 420 "face:0" "${a[@]}" 2>&1 | grep -A2 panick & done; wait
python3 -c "
from PIL import Image
a=[Image.open('$S/c22_$b'+p+'.png').convert('RGB') for p in ('tip=0','tip=0.4')]; n=$#; o=Image.new('RGB',(n*230,2*230)); w=a[0].width/n
for r in range(2):
  for k in range(n):
    x=int(k*w+w/2-115); o.paste(a[r].crop((x,150,x+230,380)),(k*230,r*230))
o.save('$o')"
