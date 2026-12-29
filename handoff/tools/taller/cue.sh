#!/usr/bin/env bash
# cue.sh : cuellos de los trajes con cuello, hombre y mujer, en v4.png
S=__S__
ANCHO=560 $S/pl.sh $S/v3.png cuello:15,cuello:80,cuello:180 man "wear trunks kind=boxer | wear rash_guard kind=long | wear barefoot" "wear wetsuit kind=long | wear barefoot" & ANCHO=560 $S/pl.sh $S/v2.png cuello:15,cuello:80,cuello:180 woman "wear bikini_bottom | wear bikini_top kind=high_neck | wear barefoot" "wear bikini_bottom | wear bikini_top kind=zip | wear barefoot" & wait
python3 - <<P
from PIL import Image
a,b=[Image.open('$S/v%d.png'%i) for i in (3,2)]
o=Image.new('RGB',(a.width+b.width,a.height)); o.paste(a,(0,0)); o.paste(b,(a.width,0)); o.save('$S/v4.png')
P
