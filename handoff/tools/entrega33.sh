#!/usr/bin/env bash
# entrega33.sh CARPETA : la barbilla de seis caras con el control en 0, de fábrica y al máximo (1_barbilla.png), y ropa una sobre otra en vivo (4_ropa.png)
S=__S__; o=$1; mkdir -p $o; cd $S/lab; cargo build --release --example foto --example vivofoto 2>&1 | grep ^error -A5
i=0; for t in "tip=0" "" "tip=1"; do i=$((i+1)); a=(); for q in "girl soft" "girl doll" "woman elegant" "woman sharp" "boy keen" "man mature"; do set -- $q; a+=("$1 pose=relaxed tela=no | head $2 $t"); done; timeout 100 ./target/release/examples/foto $o/b$i.png 620 "face:0" "${a[@]}" 2>&1 | grep -A2 panick; done
timeout 120 ./target/release/examples/vivofoto $o/r.png 520 "hip:20,hip:180" "woman pose=relaxed | wear tshirt | wear shorts" "girl pose=walk | wear tshirt | wear shorts | wear cardigan" "man pose=walk | wear shirt | wear pants | wear vest" "woman pose=relaxed | wear bikini_top | wear bikini_bottom | wear shorts" 2>&1 | grep -A2 panick
python3 - "$o" <<'P'
import sys; from PIL import Image, ImageDraw, ImageFont
o=sys.argv[1]; F=lambda n: ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',n)
rows=[('Barbilla redonda en 0: como era antes','b1'),('Ahora de fábrica (0.5)','b2'),('Al máximo (1)','b3')]; w,h,top=330,300,48; c=Image.new('RGB',(6*w,3*(h+top)),'#eef1f6'); d=ImageDraw.Draw(c)
for r,(t,f) in enumerate(rows):
    i=Image.open(f'{o}/{f}.png').convert('RGB'); d.text((16,r*(h+top)+10),t,font=F(24),fill=['#8a3b3b','#1f7a4d','#39404d'][r])
    for k in range(6): c.paste(i.crop((k*626+145,215,k*626+475,515)),(k*w,r*(h+top)+top))
c.save(f'{o}/1_barbilla.png'); i=Image.open(f'{o}/r.png').convert('RGB'); i.save(f'{o}/4_ropa.png')
P
