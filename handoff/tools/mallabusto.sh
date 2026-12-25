#!/bin/bash
# mallabusto.sh salida.png   lamina de la malla (solo lineas) del torso de la Mujer con cinco tallas. Solo si el usuario la pide.
S=__S__; cd $S/lab && cargo build -q --release; cd $S; for b in 0.5 1 1.6 2.3 3; do echo "m${b/./_} woman pose=t | body bust=$b"; done > lab/_malla.txt; mkdir -p ma; MANVRM=1 SIZE=64 ./lab/target/release/lab lab/_malla.txt ma body:0 >/dev/null 2>&1; for b in 0_5 1 1_6 2_3 3; do node tools/mallatorso.mjs ma/m${b}_man.vrm ma/$b "0,45,90" & done; wait
python3 -I - $S/ma/ $1 <<'P'
import sys; from PIL import Image,ImageDraw,ImageFont
S=sys.argv[1]; L=[('0_5','0.5'),('1','1 (normal)'),('1_6','1.6'),('2_3','2.3'),('3','3 (máximo)')]; W=460
g=Image.new('RGB',(5*W,3*W+50),'white'); D=ImageDraw.Draw(g); F=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',26)
for i,(n,t) in enumerate(L):
    D.text((i*W+20,10),'Busto '+t,font=F,fill=(40,50,80))
    for j,a in enumerate((0,45,90)): g.paste(Image.open(f'{S}{n}/t_{a}.png').convert('RGB').resize((W,W),Image.LANCZOS),(i*W,50+j*W))
g.save(sys.argv[2])
P
