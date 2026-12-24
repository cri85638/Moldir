#!/bin/bash
# vestidos.sh salida "base | partes ; base | partes..." "angulos" [vista] [ancho]   una fila por angulo, una columna por figura, SIEMPRE vestidas
S=__S__; cd $S; V=${4:-bust}; C=${5:-300}; F=lab/_ve_$(basename $1).txt; : > $F; i=0; IFS=';' read -ra L <<<"$2"; for l in "${L[@]}"; do echo "v$i pose=${POSE:-relaxed} $l" | sed -E 's/^(v[0-9]+) (pose=[a-z]+) *([a-z]+)/\1 \3 \2/' >> $F; i=$((i+1)); done
mkdir -p ex/ve_$(basename $1); SIZE=${SIZE:-420} ./lab/target/release/lab $F ex/ve_$(basename $1) $V:$3 || exit 1
python3 -I - "$1" "$3" $i $V $C <<'P'
import sys; from PIL import Image, ImageDraw, ImageFont
S='__S__/'; out,angs,n,V,C=sys.argv[1],sys.argv[2].split(','),int(sys.argv[3]),sys.argv[4],int(sys.argv[5]); import os
f=lambda i,a: f'{d}/v{i}_{V}_{a.split("^")[0]}_{a.split("^")[1] if "^" in a else 0}.png'
d=S+'ex/ve_'+os.path.basename(out); L=[l.split(None,2) for l in open(f'{S}lab/_ve_{os.path.basename(out)}.txt')]
im=Image.open(f(0,angs[0])); w=C; h=round(C*im.height/im.width); F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',12)
g=Image.new('RGB',(n*(w+4),22+len(angs)*(h+4)),'white'); D=ImageDraw.Draw(g)
for i in range(n):
    D.text((i*(w+4)+4,4),(L[i][2] if len(L[i])>2 else '').strip()[:44],font=F,fill=(180,40,40))
    for j,a in enumerate(angs): g.paste(Image.open(f(i,a)).convert('RGB').resize((w,h),Image.LANCZOS),(i*(w+4),22+j*(h+4)))
g.save(S+out+'.png'); print(g.size)
P
