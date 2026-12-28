#!/bin/bash
S=__S__; cd $S/lab; cargo build --release --example foto 2>&1 | grep -E "^error" -A9 && exit 1
./target/release/examples/foto ../k1.png 1100 full:180,full:150,full:20 "girl pose=relaxed | wear kimono puff=1.2 color=#4a6a9a trim=#e8c060" "woman pose=relaxed | wear kimono"  "girl pose=wave | wear kimono puff=1.2 color=#4a9a6a trim=#e8c060" "girl pose=t | wear kimono puff=1.2 color=#9a6a9a trim=#e8c060" 2>&1 | grep panicked; python3 -c "
from PIL import Image
i=Image.open('../k1.png'); n=4; w=i.width//n; h=i.height//3; print(i.size)
o=Image.new('RGB',(2000,1500),'white')
for c in range(n):
  for r in range(3):
    m=60 if c>1 else 120
    x=i.crop((c*w+m,r*h+150,c*w+w-m,r*h+700)); s=min(495/x.width,495/x.height); o.paste(x.resize((int(x.width*s),int(x.height*s))),(c*500,r*500))
o.save('../k1z.png')"
