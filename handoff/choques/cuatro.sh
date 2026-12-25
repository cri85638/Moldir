S=__S__; cd $S/baile; bash pk.sh || exit 1; i=0; while read -r t b a e h; do i=$((i+1)); (mkdir -p u$i; cp page2.bundle.js lupa.mjs u$i/; cd u$i; VRM=../${VRM:-vera.vrm} node lupa.mjs $t $b $a $e $h "") & done; wait; python3 -c "
from PIL import Image
n=$i;c=4;o=Image.new('RGB',(520*c,520*(-(-n//c))))
for i in range(n):o.paste(Image.open(f'u{i+1}/lupa.png'),(i%c*520,i//c*520))
o.save('lupa.png')"
