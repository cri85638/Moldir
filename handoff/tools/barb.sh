#!/usr/bin/env bash
# barb.sh SALIDA caras… : cada cara con tip=0, 0.5 y 1, la parte baja de la cara de frente y a tres cuartos
S=__S__; cd $S/lab; e=$(cargo build --release --example foto 2>&1 | grep -E "^error" -A6); [ -z "$e" ] || { echo "$e"; exit 1; }
o=$1; shift; a=(); for l in "$@"; do for p in ${TIPS:-0 0.35 0.7 1}; do a+=("${QUIEN:-girl} pose=relaxed tela=no | head $l tip=$p"); done; done; rm -f $o
timeout 100 ./target/release/examples/foto $S/bb.png 760 "face:0,face:30" "${a[@]}" 2>&1 | grep -A2 panick
python3 -c "
from PIL import Image
i=Image.open('$S/bb.png').convert('RGB'); n=${#a[@]}; w=766; o=Image.new('RGB',(n*400,2*300))
for k in range(n):
  for r in range(2): o.paste(i.crop((k*w+180,r*766+430,k*w+580,r*766+730)),(k*400,r*300))
o.save('$o')"
