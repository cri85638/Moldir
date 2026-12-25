import sys; sys.path.insert(0,'__S__/tools')
import mh, numpy as np
from head_measure import tri, load
from PIL import Image, ImageDraw
def segs(T,n,c):
    s=T@n-c; m=(s.min(1)<0)&(s.max(1)>0); T=T[m]; s=s[m]; o=[]
    for t,q in zip(T,s):
        p=[t[a]+(t[b]-t[a])*(q[a]/(q[a]-q[b])) for a,b in ((0,1),(1,2),(2,0)) if q[a]*q[b]<0]
        if len(p)==2: o.append(p)
    return np.array(o)
def ours(f):
    d=load(f); T=np.concatenate([tri(d,r'^(body|neck|face)$')]); lo=min(np.array(t['pos'])[:,1].min() for t in d['tris']); H=T[:,:,1].max()-lo
    return (T-np.array([0,lo,0]))/H
def get(k):
    if k.startswith('mh'): return mh.get(k)
    if k.startswith('our'): return ours(k)
    d=load(k); T=tri(d,r'Face_00_SKIN|HairBack|Body_00_SKIN'); lo=T[:,:,1].min(); H=tri(d,r'HairBack')[:,:,1].max()-lo; T=T[(T[:,:,1].max(1)<lo+H*1.001)]; return (T-np.array([0,lo,0]))/H
def ankle(T):
    p=T.reshape(-1,3); q=p[(abs(p[:,1]-.055)<.012)&(p[:,0]>0)&(p[:,0]<.12)]; return (q[:,2].min()+q[:,2].max())/2
C=[(220,30,30),(30,90,220),(20,150,120),(150,90,200)]
def draw(out,names,cuts=(0.0,.035)):
    W=760; im=Image.new('RGB',(W*len(cuts)//2*1+0,1500),'white'); im=Image.new('RGB',(560*len(cuts),1500),'white'); dr=ImageDraw.Draw(im)
    for j,n in enumerate(names):
        T=get(n); T=T-np.array([0,0,ankle(T)])
        for i,x in enumerate(cuts):
            for a,b in segs(T,np.array([1.,0,0]),x+1e-5):
                f=lambda p:(560*i+280+p[2]*1400,1470-p[1]*1430); dr.line([f(a),f(b)],fill=C[j],width=2)
        dr.text((8,8+14*j),n,fill=C[j])
    dr.line([(280,0),(280,1500)],fill=(200,200,200)); im.save(out)
if __name__=='__main__': draw(sys.argv[1],sys.argv[2].split(','),tuple(float(x) for x in sys.argv[3].split(',')))
