from PIL import Image, ImageDraw, ImageFont
import sys
S='__S__/e/cal/'
def hoja(out,cols,size=640):
    n=len(cols); W=size*n; H=size*2+110; O=Image.new('RGB',(W,H),(255,255,255)); d=ImageDraw.Draw(O); f=ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',34)
    d.text((18,8),'Antes',fill=(120,120,130),font=f); d.text((18,size+63),'Ahora',fill=(30,90,200),font=f)
    for i,(c,b) in enumerate(cols):
        for k,t in enumerate(('antes','ahora')):
            m=Image.open(f'{S}{t}/{c}.png').convert('RGB'); w,h=m.size; x0,y0,q=b; m=m.crop((int(x0*w),int(y0*h),int((x0+q)*w),int((y0+q)*h))).resize((size,size),Image.LANCZOS); O.paste(m,(i*size,55+k*(size+55)))
    O.save(out)
hoja(S+'ad_ropa.png',[('vera-ropa',(0.12,0,0.76)),('aoi-ropa',(0.05,0.18,0.80)),('nova-ropa',(0.05,0.05,0.85)),('yuki-ropa',(0.12,0.05,0.76))])
hoja(S+'ad_pelo.png',[('yuki-pelo',(0,0,1)),('mio-pelo',(0,0,1)),('aoi-pelo',(0,0.25,0.75)),('nova-lado',(0,0,0.8))])
