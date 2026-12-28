#!/usr/bin/env bash
# entrega.sh carpeta : las hojas de la ropa (telas, tensión, faldas, capas y kimono), siempre vestidas
S=__S__; cd $S/lab; F="nice -n 10 ./target/release/examples/foto"; O=$1; mkdir -p $O; H="hair long color=#3a2c34 | eyes gentle"
D="wear dress color=#7d3448 hem=0.30 neckline=scoop sleeves=short"
nice -n 10 ./target/release/examples/tension $O/t 1000 "front@0,0,0.9,1.9" "woman pose=hips | $H | wear shirt | wear pants | photo look=tension" "man pose=strong | wear tshirt fit=0.6 | wear pants fabric=denim | photo look=tension" "girl pose=walk | wear sweater | wear skirt | photo look=tension" > $O/tension.txt
$F $O/telas.png 1100 full:22 "woman pose=relaxed | $H | $D fabric=silk" "woman pose=relaxed | $H | $D fabric=cotton" "woman pose=relaxed | $H | $D fabric=wool" "woman pose=relaxed | $H | $D fabric=denim" "woman pose=relaxed | $H | $D fabric=leather" 2>&1 | grep panicked
$F $O/faldas.png 1000 full,full:90 "girl pose=relaxed | wear sweater | wear skirt pattern=plaid color=#7a3b4a" "girl pose=walk | wear shirt | wear skirt pleats=false hem=0.36 color=#3a4a7a" "woman pose=relaxed | wear top | wear skirt pleats=false hem=0.22 color=#5a7a5a fabric=satin" "woman pose=relaxed | wear gown" 2>&1 | grep panicked
$F $O/capas.png 1000 full:180,full:20 "girl pose=stand | wear tunic hem=0.36 color=#6a5a7e trim=#d9c39a | wear hose | wear cape color=#4a78a8 trim=#e8d070 hem=0.21" "woman pose=relaxed | wear kimono color=#a8344a" "girl pose=relaxed | wear kimono puff=1.2 color=#4a6a9a trim=#e8c060" "man pose=walk | wear blazer | wear pants | wear coat" 2>&1 | grep panicked
python3 - $O <<'P'
import sys, glob; from PIL import Image
f = sorted(glob.glob(sys.argv[1] + '/t*_0.png')); im = [Image.open(x).convert('RGB') for x in f]; print([i.size for i in im]); im = [i.crop((int(i.width*0.22), 0, int(i.width*0.78), i.height)) for i in im]
o = Image.new('RGB', (sum(i.width for i in im) + 8*(len(im)-1), im[0].height), 'white'); x = 0
for i in im: o.paste(i, (x, 0)); x += i.width + 8
o.save(sys.argv[1] + '/tension.png')
P
