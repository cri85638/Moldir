# bash mix.sh salida.png < lineas "vrm act t hueso giro alto tam" : 4 a la vez
out=$1; rm -rf o8; mkdir o8; i=0; while read -r v m t b a u h; do i=$((i+1)); mkdir o8/$i; cp page2.bundle.js lupa.mjs o8/$i/; echo "$v $m $t $b $a $u $h" > o8/$i/q; done
run() { cd o8/$1; read -r v m t b a u h < q; ACT=$m VRM=$(realpath ../../$v.vrm) node lupa.mjs $t $b $a $u $h "" > log 2>&1; cd ../..; }
for g in "1 2 3 4" "5 6 7 8"; do for k in $g; do [ -d o8/$k ] && run $k & done; wait; done
python3 - "$out" $i <<'PY'
import sys; from PIL import Image
n=int(sys.argv[2]); c=min(4,n); o=Image.new('RGB',(520*c,520*((n+3)//4)))
for i in range(n): o.paste(Image.open(f'o8/{i+1}/lupa.png').resize((520,520)),(520*(i%4),520*(i//4)))
o.save(sys.argv[1])
PY
