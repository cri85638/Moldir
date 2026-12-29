#!/usr/bin/env bash
# todos_trajes.sh SALIDA palabra "tipos…" : cada tipo con el brazo a un lado y al frente, por delante y por detrás
S=__S__; cd $S/lab; o=$1; w=$2; shift 2; k=($*); f=()
for ((i=0;i<${#k[@]};i+=7)); do a=(); for t in "${k[@]:i:7}"; do b="wear $w kind=$t"; [ "$w" = bikini_top ] && b="$b | wear bikini_bottom"; a+=("${QUIEN:-woman} pose=relaxed tela=no | $b | reach hand_l at=0.70,-0.05,1.30 | reach hand_r at=-0.42,-0.30,1.0"); done; timeout 100 ./target/release/examples/foto $o.$i.png 285 "bust:20^5,bust:160^5" "${a[@]}" 2>&1 | grep -A3 "panick\|CUBRE"; f+=($o.$i.png); done
python3 -c "
import sys
from PIL import Image
a=[Image.open(p).convert('RGB') for p in sys.argv[1:]]; w=max(i.width for i in a); o=Image.new('RGB',(w,sum(i.height for i in a)),'white'); y=0
for i in a: o.paste(i,(0,y)); y+=i.height
o.save('$o')" "${f[@]}"; rm -f "${f[@]}"; echo "${k[@]}"
