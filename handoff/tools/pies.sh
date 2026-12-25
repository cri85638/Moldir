S=__S__; cd $S/lab; cargo build --release 2>&1 | grep -E "^error" -A9; rm -rf ../pi; SIZE=380 ./target/release/lab pies.txt ../pi knee:0,90,150,180; cd ..; python3 -I - <<'P'
from PIL import Image
g=Image.new('RGB',(8*260,4*300),'white')
for i in range(8):
    for j,a in enumerate((0,90,150,180)): g.paste(Image.open(f'__S__/pi/p{i+1}_knee_{a}_0.png').convert('RGB').crop((60,40,320,340)),(i*260,j*300))
g.save('__S__/pi/h.png')
P
