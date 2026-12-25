# ver.sh salida archivo... : cada figura de frente, medio perfil y de cerca
S=__S__; B=${B:-__R__/target/release/sculta}; cd $S/ropa; out=$1; shift; for f in "$@"; do n=$(basename $f .sculta); for v in "front@0,0.03,1.02,0.95" "iso@0,0.03,0.98,0.75" "back@0,0.03,1.02,0.95"; do echo "$B eval --strict --size 640 --view '$v' --render $S/ropa/_${n}_${v%%@*}.png $f"; done; done | xargs -P4 -I{} sh -c '{} > /dev/null'
python3 - $out "$@" <<'PY'
import sys,os;from PIL import Image
S='__S__/ropa/';rows=[]
for f in sys.argv[2:]:
    n=os.path.basename(f)[:-7];rows.append([Image.open(f'{S}_{n}_{v}.png').convert('RGB') for v in('front','iso','back')])
w=max(sum(x.width for x in r) for r in rows);h=rows[0][0].height;c=2 if len(rows)>2 else 1;o=Image.new('RGB',(w*c,h*(-(-len(rows)//c))))
for i,r in enumerate(rows):
    x=(i%c)*w
    for im in r:o.paste(im,(x,i//c*h));x+=im.width
o.save(sys.argv[1])
PY
