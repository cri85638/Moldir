S=__S__; cd $S/lab && cargo build --release 2>&1 | grep -E "^error" -A6; rm -rf ../fa; SIZE=520 ./target/release/lab faldas.txt ../fa full:0,35,90,-35; python3 -I - <<'P'
from PIL import Image
S='__S__/fa/'; A=(0,35,90,-35)
w,h=Image.open(S+'g1_full_0_0.png').size; y0,y1=int(h*.15),int(h*.62)
g=Image.new('RGB',(8*int(w*.8),4*(y1-y0)),'white')
for j,a in enumerate(A):
    for i in range(8): g.paste(Image.open(f'{S}g{i+1}_full_{a}_0.png').convert('RGB').crop((int(w*.1),y0,int(w*.9),y1)),(i*int(w*.8),j*(y1-y0)))
g.save(S+'hoja.png')
P
