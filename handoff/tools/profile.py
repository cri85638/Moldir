# overlay of vertical cuts: x = 0, .10, .20 and the 45-degree plane, plus horizontal cuts; blue = pros, red = ours
import sys; sys.path.insert(0,'__S__/tools')
from head_measure import *
from PIL import Image, ImageDraw
out=sys.argv[1]; names=sys.argv[2:]
cols={0:(30,90,220),1:(20,160,160),2:(130,60,200),3:(220,30,30)}
W=560; im=Image.new('RGB',(W*4,W*2),'white'); dr=ImageDraw.Draw(im)
def px(k,u,v): 
    c,r=k%4,k//4
    return (c*W+W*0.5+u*W*0.72, r*W+W*0.80-v*W*0.66) if k<4 else (c*W+W*0.5+u*W*0.95, r*W+W*0.5-v*W*0.95)
def segs(T,n,c):
    s=T@n-c; m=(s.min(1)<0)&(s.max(1)>0); T=T[m]; s=s[m]; o=[]
    for t,q in zip(T,s):
        p=[t[a]+(t[b]-t[a])*(q[a]/(q[a]-q[b])) for a,b in ((0,1),(1,2),(2,0)) if q[a]*q[b]<0]
        if len(p)==2: o.append(p)
    return o
for f in names:
    own=f.startswith(('old','new','man')); d,F,B,mid,chin,crown,hb=head(f); H=crown-chin
    T=np.concatenate([tri(d,r'^(face|body)$') if own else tri(d,r'Face_00_SKIN|HairBack|Body_00_SKIN')])
    T=(T-np.array([0,chin,hb[2]]))/H; T=T[(T[:,:,1].min(1)>-0.55)&(abs(T[:,:,0]).max(1)<0.6)]
    col=(220,30,30) if own else {'fem_vroid':(30,90,220),'pro_A':(20,160,160),'masc_vroid':(150,90,200),'pro_C':(150,90,200)}.get(f,(90,90,90))
    q=2**-.5
    for k,(n,c,u) in enumerate([((1,0,0),1e-4,lambda p:p[2]),((1,0,0),.1,lambda p:p[2]),((1,0,0),.2,lambda p:p[2]),((q,0,-q),.0,lambda p:(p[0]+p[2])*q)]):
        for a,b in segs(T,np.array(n,float),c): dr.line([px(k,u(a),a[1]),px(k,u(b),b[1])],fill=col,width=2)
    for k,y in enumerate([.06,.14,.28,-.12]):
        for a,b in segs(T,np.array([0,1.,0]),y): dr.line([px(4+k,a[0],a[2]),px(4+k,b[0],b[2])],fill=col,width=2)
for k,t in enumerate(['side x=0','side x=.1','side x=.2','plane 45','y=.06','y=.14','y=.28','y=-.12 neck']): dr.text((k%4*W+8,k//4*W+8),t,fill=(0,0,0))
im.save(out)
