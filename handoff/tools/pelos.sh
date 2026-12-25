#!/bin/bash
# pelos.sh salida "nombres" "angulos"  -> hoja compacta de peinados (3 por fila)
S=__S__; cd /; CAST=${CAST:-hairs.txt} SIZE=${SIZE:-480} $S/tools/go.sh ha 260 "$2" bust "$3" || exit 1
python3 -I - "$S" "$1" <<'P'
import sys; from PIL import Image
S,o=sys.argv[1:]; g=Image.open(S+'/ha/g.png').convert('RGB'); w,h=g.size; n=h//260; c=max(1,2600//w); r=-(-n//c)
im=Image.new('RGB',(w*c,260*r),'white')
for i in range(n): im.paste(g.crop((0,i*260,w,(i+1)*260)),((i%c)*w,(i//c)*260))
im.save(f'{S}/{o}.png'); print(im.size)
P
