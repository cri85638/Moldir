# ver.sh salida "t0 t1 fps" lado alto_encuadre y columnas   (figura seguida; VRM=)
S=__S__; cd $S/baile; set -- $1 "$2" $3 $4 $5 $6; rm -rf w_$1; read a b c <<< "$2"; Y=$5 node shoot2.mjs ${VRM:-vera.vrm} w_$1 $a $b $c 400 ${ALTO:-440} 1 $3 $4 | grep -v "^{" ; python3 - "$1" "$2" $6 <<'PY'
import sys,glob;from PIL import Image,ImageDraw
k,(a,b,c),n=sys.argv[1],map(float,sys.argv[2].split()),int(sys.argv[3]);f=sorted(glob.glob(f'w_{k}/*.jpg'));m=[Image.open(x) for x in f];w,h=m[0].size;o=Image.new('RGB',(w*n,h*(-(-len(m)//n))))
for i,x in enumerate(m):ImageDraw.Draw(x).text((6,6),f'{a+i/c:.2f}',fill='red');o.paste(x,(i%n*w,i//n*h))
o.save(f'w_{k}.png')
PY
