# bakehead.py OUT.bin   Everything our adjustable head takes from the two CC0 heads, in one small file.
# Order of the heads: 0 the woman (Sendagaya Shino), 1 the man (Sakurada Fumiriya).
import struct, cv2, mapbox_earcut as ec
from refhead import *
from features import raster, SHIFT
fit=np.load(S+'fit.npy'); out=bytearray()
def i16(a): return np.clip(np.round(np.asarray(a,float)*20000),-32767,32767).astype('<i2').tobytes()
def nums(a): a=np.asarray(a); out.extend(struct.pack('<HH',len(a),a.shape[1] if a.ndim>1 else 1)); out.extend(i16(a))
def ints(a): a=np.asarray(a).reshape(-1); out.extend(struct.pack('<HH',len(a),0)); out.extend(a.astype('<u2').tobytes())
def pic(a): a=np.asarray(a); h,w=a.shape[:2]; out.extend(struct.pack('<HH',w,h)); out.extend(np.clip(np.round(a*200),0,255).astype('u1').tobytes())
def rim(face,o,H):
    V=(face['pos']-o)/H; key={}; id=[key.setdefault(tuple(np.round(v,5)),len(key)) for v in V]; pts=dict(zip(id,V)); E=set()
    for t in face['tri']:
        for a,b in((0,1),(1,2),(2,0)): E.add((id[t[a]],id[t[b]]))
    nx={a:b for a,b in E if (b,a) not in E}; seen=set()
    for s in list(nx):
        if s in seen: continue
        L=[s]; seen.add(s)
        while nx.get(L[-1]) is not None and nx[L[-1]] not in seen: L.append(nx[L[-1]]); seen.add(L[-1])
        q=np.array([pts[i] for i in L])
        if 20<=len(L)<=28 and q[:,0].min()>.05: return q[:,:2]
def resample(p,n):
    d=np.r_[0,np.cumsum(np.linalg.norm(np.diff(p,axis=0),axis=1))]; return np.stack([np.interp(np.linspace(0,d[-1],n),d,p[:,i]) for i in(0,1)],1)
def shape(A,eps,least,x0,y1,px):
    M=cv2.GaussianBlur((A>.5).astype('f4'),(0,0),1.0); cs,h=cv2.findContours((M>.5).astype('u1'),cv2.RETR_CCOMP,cv2.CHAIN_APPROX_NONE); V=[];T=[];n=0
    for i,c in enumerate(cs):
        if h[0][i][3]>=0 or cv2.contourArea(c)<least: continue
        rings=[c]+[cs[k] for k in range(len(cs)) if h[0][k][3]==i and cv2.contourArea(cs[k])>least]
        P=[cv2.approxPolyDP(r,eps,True)[:,0].astype('f4') for r in rings]; P=[p for p in P if len(p)>2]; v=np.concatenate(P); t=ec.triangulate_float32(v,np.cumsum([len(p) for p in P]).astype('u4'))
        V.append(v); T.append(np.asarray(t).reshape(-1,3).astype(int)+n); n+=len(v)
    v=np.concatenate(V); v=np.stack([x0+(v[:,0]+.5)/px,y1-(v[:,1]+.5)/px],1); t=np.concatenate(T)
    a=v[t]; s=(a[:,1,0]-a[:,0,0])*(a[:,2,1]-a[:,0,1])-(a[:,2,0]-a[:,0,0])*(a[:,1,1]-a[:,0,1]); t[s<0]=t[s<0][:,::-1]
    # No edge longer than this, so the shape can follow a round surface.
    v=[tuple(p) for p in v]; t=[tuple(x) for x in t]; mid={}
    while True:
        E=[(np.hypot(v[x[i]][0]-v[x[(i+1)%3]][0],v[x[i]][1]-v[x[(i+1)%3]][1]),tuple(sorted((x[i],x[(i+1)%3])))) for x in t for i in range(3)]
        L,e=max(E)
        if L<.022: break
        v.append(((v[e[0]][0]+v[e[1]][0])/2,(v[e[0]][1]+v[e[1]][1])/2)); m=len(v)-1; n=[]
        for x in t:
            for i in range(3):
                if tuple(sorted((x[i],x[(i+1)%3])))==e: n+=[(x[i],m,x[(i+2)%3]),(m,x[(i+1)%3],x[(i+2)%3])]; break
            else: n.append(x)
        t=n
    return np.array(v),np.array(t)
for n,k in enumerate('WK'):
    P,face,ear,skull,body,o,H,hb,img=ref(k); nums(fit['KW'.index(k)].reshape(-1,3))
    # Eye opening: centre and half size, upper and lower lid from the inner to the outer corner.
    q=rim(face,o,H); lo,hi=q.min(0),q.max(0); c,s=(lo+hi)/2,(hi-lo)/2; i,j=q[:,0].argmin(),q[:,0].argmax(); L=len(q)
    a=np.array([q[(i+m)%L] for m in range((j-i)%L+1)]); b=np.array([q[(i-m)%L] for m in range((i-j)%L+1)])
    up,low=(a,b) if a[:,1].mean()>b[:,1].mean() else (b,a); up,low=resample(up,9),resample(low,9)
    nums([c,s]); nums((up-c)/s/2); nums((low-c)/s/2)
    A,_,_=raster(P,img,o,H,['Eyeline','Eyelash'],(.02,.42,.22,.62),2000)
    v,t=shape(A,1.0,12,.02,.62,2000); print(k,'lash',len(v),len(t)); nums(v); ints(t)
    A,_,_=raster(P,img,o,H,['Brow'],(.02,.42,.22,.62),2000); v,t=shape(A,.9,10,.02,.62,2000); print(k,'brow',len(v),len(t)); nums(v); ints(t)
    # The left ear, its picture and the colour behind it.
    e=(ear['pos']-o)/H+[0,0,SHIFT[k]]; left=np.array([t for t in ear['tri'] if e[t][:,0].mean()>0]); u,inv=np.unique(left,return_inverse=True); uv=ear['uv'][u]
    front=uv[:,1]<.5; print(k,'ear',len(u),len(left),'uv',uv[front].min(0),uv[front].max(0),uv[~front].min(0) if (~front).any() else '')
    T=cv2.GaussianBlur(np.asarray(img(face['img']).convert('RGB')).astype('f4')/255,(0,0),2.0); h,w=T.shape[:2]
    # Plain skin: the lightest calm place of the cheeks.
    base=np.median(T[int(.66*h):int(.72*h),int(.33*w):int(.40*w)].reshape(-1,3),0); print(k,'skin',(base*255).round())
    f0,f1=uv[front].min(0),uv[front].max(0); st=np.where(front[:,None],(uv-f0)/(f1-f0),-1); nums(e[u]); ints(inv); nums(st)
    gx,gy=np.meshgrid(np.linspace(f0[0],f1[0],40),np.linspace(f0[1],f1[1],28)); pic(T[(gy*h).astype(int).clip(0,h-1),(gx*w).astype(int).clip(0,w-1)]/base)
    # Colour of the skin over the face as seen from the front, left half, bottom row first.
    N=(40,80); X=np.zeros((N[1],N[0],3)); W=np.zeros(X.shape[:2]); px=200
    im=cv2.medianBlur((np.asarray(img(face['img']).convert('RGB'))).copy(),21).astype('f4')/255
    C=np.zeros((px,px,3)); Z=np.full((px,px),-9.); V=(face['pos']-o)/H
    for tri in face['tri']:
        p=V[tri]; uvt=face['uv'][tri]; xs,ys=p[:,0]*px*2,p[:,1]*px; a0,a1=max(int(xs.min()),0),min(int(xs.max())+2,px); b0,b1=max(int(ys.min()),0),min(int(ys.max())+2,px)
        d=(xs[1]-xs[0])*(ys[2]-ys[0])-(xs[2]-xs[0])*(ys[1]-ys[0])
        if a0>=a1 or b0>=b1 or d<=1e-9: continue
        gx,gy=np.meshgrid(np.arange(a0,a1)+.5,np.arange(b0,b1)+.5); l1=((gx-xs[0])*(ys[2]-ys[0])-(xs[2]-xs[0])*(gy-ys[0]))/d; l2=((xs[1]-xs[0])*(gy-ys[0])-(gx-xs[0])*(ys[1]-ys[0]))/d; l0=1-l1-l2; m=(l0>=0)&(l1>=0)&(l2>=0)
        z=l0*p[0,2]+l1*p[1,2]+l2*p[2,2]; sub=(slice(b0,b1),slice(a0,a1)); m&=z>Z[sub]
        uu=l0*uvt[0,0]+l1*uvt[1,0]+l2*uvt[2,0]; vv=l0*uvt[0,1]+l1*uvt[1,1]+l2*uvt[2,1]; col=im[(vv*h).astype(int).clip(0,h-1),(uu*w).astype(int).clip(0,w-1)]/base
        C[sub]=np.where(m[:,:,None],col,C[sub]); Z[sub]=np.where(m,z,Z[sub])
    ok=(Z>-5).astype('f4'); num,den=C*ok[:,:,None],ok
    for sg in(2,5,12,30,60):
        g=cv2.GaussianBlur(num.astype('f4'),(0,0),sg)/np.maximum(cv2.GaussianBlur(den,(0,0),sg),1e-6)[:,:,None]; w2=cv2.GaussianBlur(den,(0,0),sg)
        fill=(ok==0)&(w2>.02); C[fill]=g[fill]; num=C*((ok>0)|fill)[:,:,None]; ok=((ok>0)|fill).astype('f4'); den=ok
    pic(cv2.resize(C.astype('f4'),N,interpolation=cv2.INTER_AREA))
open(sys.argv[1],'wb').write(out); print(len(out),'bytes')
