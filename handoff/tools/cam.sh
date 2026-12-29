#!/usr/bin/env bash
# cam.sh : mide la tela en vivo con falda corta, y deja en v3.png dónde asoma la pierna (rojo) sobre la falda (azul)
S=__S__; cd $S/lab; e=$(cargo build --release --example camina 2>&1 | grep -E "^error" -A9 | head -40); [ -z "$e" ] || { echo "$e"; exit 1; }
rm -rf $S/tf/c; mkdir -p $S/tf/c; FOTO=$S/tf/c ./target/release/examples/camina 60 "woman | wear skirt | wear shirt"; [ -n "$1" ] && ./target/release/examples/camina 60 "girl" "woman | wear maxi_dress" "woman | wear kimono" "woman | wear gown"
python3 -c "
from PIL import Image
import glob
o=Image.new('RGB',(4*220*2,3*220*2))
for r,n in enumerate(['quieto','caminar','correr']):
  for t in range(4):
    f=sorted(glob.glob('$S/tf/c/%s_%d_*.png'%(n,t)))[2]; o.paste(Image.open(f).convert('RGB').resize((440,440),0),(t*440,r*440))
o=o.crop((0,150,o.width,o.height)); o.save('$S/v3.png')"
