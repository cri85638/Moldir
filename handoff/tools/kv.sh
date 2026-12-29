#!/usr/bin/env bash
# kv.sh SALIDA : cuatro faldas largas en .vrm caminando, y cuánta pierna asoma (anda.mjs)
S=__S__; cd $S/lab; cargo build --release --example vrm 2>&1 | grep -E "^error" -A9
./target/release/examples/vrm $S/kv "kimono=girl | wear kimono color=#a8344a" "capa=girl | wear skirt | wear shirt | wear apron | wear cape" "faja=girl | wear skirt | wear shirt | wear apron" "kimono2=girl | wear kimono | wear apron" > /dev/null
cd $S/tools/taller; timeout 280 node anda.mjs $S/v1.png $S/kv/kimono.vrm $S/kv/capa.vrm $S/kv/faja.vrm $S/kv/kimono2.vrm 2>&1 | tail -6; python3 -c "
from PIL import Image
i=Image.open('$S/v1.png'); w,h=i.size; o=Image.new('RGB',(w//2,2*h)); o.paste(i.crop((0,0,w//2,h)),(0,0)); o.paste(i.crop((w//2,0,w,h)),(0,h)); o.thumbnail((2000,1600)); o.save('$1')"
