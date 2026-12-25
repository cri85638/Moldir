# ridge.py: sharp edges of the two reference heads around the jaw, seen from the side (green outline = ear).
from refhead import *
from PIL import Image, ImageDraw
SHIFT={'K':-.400,'W':-.330}; W=900

F=np.load(S+'fit.npy'); g0=np.loadtxt(S+'grid0.txt')[:,2:].reshape(39,23,3)
im=Image.new('RGB',(W*2,W),'white'); d=ImageDraw.Draw(im)
for n,k in enumerate('KW'):
    P,face,ear,skull,body,o,H,hb,img=ref(k); px=lambda p:(n*W+(p[2]+.62)*W*1.35,W-60-(p[1]+.12)*W*1.35)
    T=np.concatenate([tris(face,o,H)]+[tris(b,o,H) for b in body])+[0,0,SHIFT[k]]; T=T[(T[:,:,0].min(1)>-.001)&(T[:,:,1].min(1)>-.12)&(T[:,:,1].max(1)<.5)]
    N=np.cross(T[:,1]-T[:,0],T[:,2]-T[:,0]); L=np.linalg.norm(N,axis=1); T=T[L>1e-9]; N=N[L>1e-9]/L[L>1e-9][:,None]
    E={}
    for i,t in enumerate(T):
        for a,b in((0,1),(1,2),(2,0)): E.setdefault(tuple(sorted((tuple(np.round(t[a],4)),tuple(np.round(t[b],4))))),[]).append(i)
    for (a,b),f in E.items():
        if len(f)==1: d.line([px(a),px(b)],fill=(255,140,0),width=2)
        else:
            c=np.degrees(np.arccos(np.clip(N[f[0]]@N[f[1]],-1,1))); mid=(np.array(a)+b)/2; conv=(np.mean([T[f[1]].mean(0)],0)-T[f[0]].mean(0))@N[f[0]]<0
            col=(200,200,200) if c<18 else ((220,0,0) if conv else (0,0,230)); d.line([px(a),px(b)],fill=col,width=1 if c<18 else (2 if c<35 else 4))
    for t in tris(ear,o,H)+[0,0,SHIFT[k]]:
        if t[:,0].min()>0: d.line([px(p) for p in(*t,t[0])],fill=(170,220,170))
    r4=(g0+F[n])[8]; d.line([px(p) for p in r4],fill=(150,0,150),width=3); [d.ellipse([px(p)[0]-3,px(p)[1]-3,px(p)[0]+3,px(p)[1]+3],fill=(150,0,150)) for p in r4]
    for v in np.arange(0,.5,.1): d.text((n*W+4,px((0,v,0))[1]),'y%.1f'%v,fill=(0,0,0)); d.line([(n*W,px((0,v,0))[1]),(n*W+30,px((0,v,0))[1])],fill=(0,0,0))
    for v in np.arange(-.6,.1,.1): d.text((px((0,0,v))[0],W-16),'z%.1f'%v,fill=(0,0,0))
im.save(S+'ridge.png')
