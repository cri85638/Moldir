# campos.py OUT.bin   Las demas cabezas CC0 de VRoid como movimiento de las dos nuestras (Shino y Sakurada).
# Todas comparten malla: el mismo punto de la imagen de la piel es el mismo punto de la cara, tambien de
# mujer a hombre. De cada una se guarda cuanto se mueve cada punto, en una red de splines cubicos, y sus
# pestanas y cejas dibujadas, llevadas a la cabeza sin mover. Los .vrm van en __S__/cc0 :
#   f_shino f_base f_dark2 f_vita f_rubin f_vivi m_sakurada m_base m_hairm
# De https://opengameart.org/content/vroid-studio-cc0-models: f_base = Base_Female, m_base = Base_Male, f_dark2 = AvatarSample_D_Darkness,
#   f_shino = Sendagaya Shino, m_sakurada = Sakurada Fumiriya. De github.com/madjin/vrm-samples (vroid/beta): f_vita = Vita,
#   f_rubin = Victoria_Rubin, f_vivi = Vivi, m_hairm = HairSample_Male. De karindou.itch.io/vroid (VRM_Files_V.03.zip, que subio el dueno):
#   n_fleur = FLEUR_V2, n_vanasya = VANASYA_V1, n_vulpek = VULPEK_V2, n_yueji = YUEJI. Todas CC0. Hace falta numpy, scipy, pillow,
#   opencv-python-headless y mapbox_earcut. Las n_ son de la version estable de VRoid: otra malla, el mismo mapa de la piel (strange_net).
import sys; sys.path.insert(0,'__S__/tools')
import struct, numpy as np, gltf, cv2, mapbox_earcut as ec
R='__S__/cc0/'; SHIFT={'m':-.400,'f':-.330}; BASE={'f':'f_shino','m':'m_sakurada'}
LO=np.array([0,-.20,-.86]); HI=np.array([.44,1.06,.20]); STEP=.08

def load(n):
    P,hb,img,j=gltf.load(R+n+'.vrm'); skin=[p for p in P if 'SKIN' in p['mat']]; cnt=lambda p:len(np.unique(p['tri']))
    face=[p for p in skin if 'Face_00' in p['mat'] and cnt(p)>250][0]; body=[p for p in skin if 'Body' in p['mat']]
    skull=[p for p in body if cnt(p)<200][0]; trunk=max((p for p in body if cnt(p)>2000),key=lambda p:p['pos'][np.unique(p['tri'])][:,1].max())
    fv=face['pos'][np.unique(face['tri'])]; crown=skull['pos'][np.unique(skull['tri'])][:,1].max(); m=fv[abs(fv[:,0])<.004]; chin=m[m[:,2]>m[:,2].max()-.045][:,1].min()
    d=dict(n=n,P=P,img=img,face=face,skull=skull,trunk=trunk,o=np.array([(fv[:,0].max()+fv[:,0].min())/2,chin,0]),H=crown-chin,z=SHIFT[n[0]])
    return d
def at(d,p): return (p-d['o'])/d['H']+[0,0,d['z']]
KEYS=('face','skull','trunk')
def same(b,d,k):
    # los puntos de b[k] y los mismos en d
    ib=np.unique(b[k]['tri']); m={tuple(d[k]['uv'][i].round(6)):i for i in np.unique(d[k]['tri'])}
    return at(b,b[k]['pos'][ib]),at(d,d[k]['pos'][[m[tuple(b[k]['uv'][i].round(6))] for i in ib]])
def moves(b,d):
    a,c=same(b,d,'trunk'); q=(a[:,1]>-.16)&(a[:,1]<-.02); d['z']-=(c[q]-a[q])[:,2].mean()   # los cuellos, uno sobre otro
    out=[same(b,d,k) for k in KEYS]; a=np.concatenate([o[0] for o in out]); c=np.concatenate([o[1] for o in out]); q=a[:,1]>-.2; return a[q],(c-a)[q]
def across(b,other):
    # para cada punto de b, el que tiene el mismo sitio en la malla de la otra base
    P=[];Q=[]
    for k in KEYS:
        i=np.unique(b[k]['tri']); T=other[k]['tri']; U=other[k]['uv'][T]; V=at(other,other[k]['pos'])[T]; a=U[:,0]; e1=U[:,1]-a; e2=U[:,2]-a; den=e1[:,0]*e2[:,1]-e2[:,0]*e1[:,1]; ok=abs(den)>1e-12; den=np.where(ok,den,1)
        for n in i:
            w=b[k]['uv'][n]-a; u=np.where(ok,(w[:,0]*e2[:,1]-e2[:,0]*w[:,1])/den,-9); v=np.where(ok,(e1[:,0]*w[:,1]-w[:,0]*e1[:,1])/den,-9); t=np.maximum(np.maximum(-u,-v),u+v-1).argmin()
            u,v=np.clip(u[t],0,1),np.clip(v[t],0,1); P.append(at(b,b[k]['pos'][n])); Q.append(V[t,0]*(1-u-v)+V[t,1]*u+V[t,2]*v)
    P,Q=np.array(P),np.array(Q); m=P[:,1]>-.2; return P[m],Q[m]

# ---- cabezas de la version estable de VRoid: otra malla, el mismo mapa de la piel ----
def where(T,U,uv):
    # triangulo y pesos de cada sitio del mapa, y cuanto cae fuera
    A=U[T]; a=A[:,0]; e1=A[:,1]-a; e2=A[:,2]-a; d=e1[:,0]*e2[:,1]-e2[:,0]*e1[:,1]; ok=abs(d)>1e-12; d=np.where(ok,d,1); out=[]
    for q in uv:
        w=q-a; u=np.where(ok,(w[:,0]*e2[:,1]-e2[:,0]*w[:,1])/d,-9); v=np.where(ok,(e1[:,0]*w[:,1]-w[:,0]*e1[:,1])/d,-9); inn=np.maximum(np.maximum(-u,-v),u+v-1)<=1e-6
        if inn.any(): i=np.where(inn)[0][0]; out.append((i,1-u[i]-v[i],u[i],v[i],0.)); continue
        best=(9,None)
        for p,r in((0,1),(1,2),(2,0)):
            s=A[:,p]; e=A[:,r]-s; k=np.clip(((q-s)*e).sum(1)/np.maximum((e*e).sum(1),1e-12),0,1); far=np.hypot(*(s+e*k[:,None]-q).T); i=far.argmin()
            if far[i]<best[0]: ws=[0,0,0]; ws[p]=1-k[i]; ws[r]=k[i]; best=(far[i],(i,*ws))
        out.append((*best[1],best[0]))
    return np.array(out)
def take(V,T,w): i=w[:,0].astype(int); return V[T[i,0]]*w[:,1:2]+V[T[i,1]]*w[:,2:3]+V[T[i,2]]*w[:,3:4]
def edges(V,T):
    # los bordes de la malla: ojos y boca
    key={}; id=[key.setdefault(tuple(np.round(v,5)),len(key)) for v in V]; one={}
    for k,v in enumerate(id): one.setdefault(v,k)
    E={(id[t[a]],id[t[b]]) for t in T for a,b in((0,1),(1,2),(2,0))}; nx={a:b for a,b in E if (b,a) not in E}; seen=set(); out=[]
    for s in list(nx):
        if s in seen: continue
        L=[s]; seen.add(s)
        while nx.get(L[-1]) is not None and nx[L[-1]] not in seen: L.append(nx[L[-1]]); seen.add(L[-1])
        out.append([one[i] for i in L])
    return out
def holes(V,T):
    # ojo izquierdo, ojo derecho y boca
    got={}
    for L in edges(V,T):
        q=V[L]; lo,hi=q.min(0),q.max(0)
        if 16<=len(L)<=28 and lo[0]>.03 and hi[1]<.6 and hi[0]-lo[0]<.2 and .2<lo[1]: got['izq']=L
        elif 16<=len(L)<=28 and hi[0]<-.03 and hi[1]<.6 and hi[0]-lo[0]<.2 and .2<lo[1]: got['der']=L
        elif 12<=len(L)<=40 and lo[0]<0<hi[0] and hi[1]-lo[1]<.02 and hi[1]<.25: got['boca']=L
    return got
def sides(q):
    # arriba y abajo de un borde, de la esquina de dentro a la de fuera: puntos y parte del camino
    n=len(q); i,j=abs(q[:,0]).argmin(),abs(q[:,0]).argmax()
    if q[:,0].min()<0<q[:,0].max(): i,j=q[:,0].argmin(),q[:,0].argmax()
    A=[(i+m)%n for m in range((j-i)%n+1)]; B=[(i-m)%n for m in range((i-j)%n+1)]; A,B=(A,B) if q[A][:,1].mean()>q[B][:,1].mean() else (B,A)
    way=lambda I:(lambda d:d/d[-1])(np.r_[0,np.cumsum(np.linalg.norm(np.diff(q[I],axis=0),axis=1))]); return [(I,way(I)) for I in(A,B)]
def strange(b,n):
    # otra cabeza sobre la base b: donde va cada punto. El menton en 0, lo alto de la frente y los lados donde los de la base
    P,hb,img,j=gltf.load(R+n+'.vrm'); f=[p for p in P if 'Face_00_SKIN' in p['mat']][0]; ib=np.unique(b['face']['tri']); a=at(b,b['face']['pos'][ib])
    w=where(f['tri'],f['uv'],b['face']['uv'][ib]); good=w[:,4]<.004; q=take(f['pos'],f['tri'],w); m=good&(abs(q[:,0])<.004)&(q[:,2]>q[good,2].max()-.05); chin=q[m,1].min()
    top=good&(a[:,1]>.80); s=a[top,1].mean()/(q[top,1]-chin).mean()
    # Con craneo, el alto es el de la coronilla; a alguna se lo quitaron bajo el pelo, y se queda el nuestro.
    crown=max(p['pos'][np.unique(p['tri'])][:,1].max() for p in P if 'Body_00_SKIN' in p['mat']); whole=crown>q[good,1].max()
    if whole: s=1/(crown-chin)
    q=(q-[0,chin,0])*s; side=good&(a[:,2]<b['z']+.11)&(a[:,1]>.35); z=(a[side]-q[side])[:,2].mean(); q[:,2]+=z
    d=dict(n=n,P=P,img=img,face=f,o=np.array([0,chin,0]),H=1/s,z=z); D=q-a; hb=holes(at(b,b['face']['pos']),b['face']['tri']); hn=holes(at(d,f['pos']),f['tri'])
    # Los bordes de ojos y boca tienen el mapa en otro sitio: van uno sobre otro por su camino de esquina a esquina.
    pb,pD=[],[]; Vb,Vn=at(b,b['face']['pos']),at(d,f['pos']); rims=set()
    for k in('izq','der','boca'):
        qb,qn=Vb[hb[k]],Vn[hn[k]]; rims|=set(hb[k]); lids=[]
        for (I,ti),(J,tj) in zip(sides(qb),sides(qn)):
            c=np.stack([np.interp(ti,tj,qn[J][:,x]) for x in range(3)],1)-qb[I]
            # Una boca caida o risuena es un gesto, no una cara: la linea sube o baja entera.
            if k=='boca': c[:,1]=qn[:,1].mean()-qb[:,1].mean()
            pb.append(qb[I]); pD.append(c); s=np.linspace(.06,.94,12); lids.append([np.stack([np.interp(s,ti,x[:,y]) for y in range(3)],1) for x in(qb[I],c)])
        # Dentro del ojo todo se aprieta por igual entre un parpado y el otro.
        if k!='boca':
            for g in(.2,.4,.6,.8): pb.append(lids[0][0]*g+lids[1][0]*(1-g)); pD.append(lids[0][1]*g+lids[1][1]*(1-g))
    pb,pD=np.concatenate(pb),np.concatenate(pD); near={tuple(p) for p in Vb[list(rims)].round(4)}; good&=np.array([tuple(p) not in near for p in a.round(4)])
    if not whole: k=at(b,b['skull']['pos'][np.unique(b['skull']['tri'])]); k=k[k[:,1]>.80]; pb=np.concatenate([pb,k]); pD=np.concatenate([pD,0*k])
    # Nuca y cuello se quedan donde estan.
    back=np.concatenate([at(b,b[k]['pos'][np.unique(b[k]['tri'])]) for k in('skull','trunk')]); back=back[(back[:,1]>-.2)&(back[:,2]<b['z']+.02)]
    return d,a[good],D[good],np.concatenate([pb]*4),np.concatenate([pD]*4),back

def deep(p,D):
    # Alrededor de los ojos todo se mueve igual a cualquier profundidad: parpados con su pared, globo y pestanas.
    m=(np.abs(np.abs(p[:,0])-.19)<.14)&(np.abs(p[:,1]-.39)<.13)&(p[:,2]>-.16); return np.concatenate([p]+[p[m]+[0,0,z] for z in(.03,-.025,-.05,-.075)]),np.concatenate([D]+[D[m]]*4)

class Net:
    def __init__(s,h=STEP):
        s.h=h; s.n=[int(np.ceil((HI[k]-LO[k])/h))+3 for k in range(3)]; s.n[0]-=1   # en x, el nudo -1 es el espejo del 1
        s.R=[s.rough(o) for o in(True,False)]
    def matrix(s,p,odd):
        q=np.stack([np.abs(p[:,0]),p[:,1],p[:,2]],1); u=(np.clip(q,LO,HI)-LO)/s.h; i=np.minimum(u.astype(int),[s.n[0]-3,s.n[1]-4,s.n[2]-4]); t=u-i
        w=np.stack([(1-t)**3,3*t**3-6*t**2+4,-3*t**3+3*t**2+3*t+1,t**3],-1)/6; A=np.zeros((len(p),np.prod(s.n))); r=np.arange(len(p))
        for a in range(4):
            ix=i[:,0]+a-1; sg=np.where((ix<0)&odd,-1.,1.); ix=np.abs(ix)
            for b in range(4):
                for c in range(4): np.add.at(A,(r,(ix*s.n[1]+i[:,1]+b)*s.n[2]+i[:,2]+c),w[:,0,a]*sg*w[:,1,b]*w[:,2,c])
        return A
    def rough(s,odd):
        n=s.n; N=int(np.prod(n)); I=np.meshgrid(*[np.arange(m) for m in n],indexing='ij'); idx=lambda q:((q[0]*n[1]+q[1])*n[2]+q[2]).ravel(); L=0
        for d in range(3):
            lo=[p.copy() for p in I]; hi=[p.copy() for p in I]; lo[d]-=1; hi[d]+=1; sg=np.ones(N); ok=(hi[d]<n[d]).ravel()
            if d==0: sg[((lo[0]<0).ravel())&odd]=-1; lo[0]=np.abs(lo[0])
            else: ok&=(lo[d]>=0).ravel()
            M=np.zeros((N,N)); r=np.arange(N)[ok]; M[r,idx(I)[ok]]-=2; np.add.at(M,(r,idx(lo)[ok]),sg[ok]); np.add.at(M,(r,idx(hi)[ok]),1); L=L+M.T@M
        return L
    def fit(s,p,D,lam=1e-3):
        S=np.where(p[:,0]<0,-1.,1.); out=[]; E=1e-9*np.eye(int(np.prod(s.n))); key=(lam,p.tobytes())
        if getattr(s,'key',None)!=key:
            mid=np.zeros(len(E)); mid[:s.n[1]*s.n[2]]=1e7   # lo del medio no se va a un lado
            s.key=key; s.A=[s.matrix(p,o) for o in(True,False)]; s.G=[np.linalg.inv(A.T@A+lam*L+E+np.diag(m)) for A,L,m in zip(s.A,s.R,(mid,0*mid))]
        for c in range(3): k=0 if c==0 else 1; out.append(s.G[k]@(s.A[k].T@(D[:,c]*(S if c==0 else 1))))
        return np.stack(out,1)
    def at(s,C,p):
        S=np.where(p[:,0]<0,-1.,1.); key=p.tobytes(); kept=s.__dict__.setdefault('kept',{})
        if key not in kept:
            if len(kept)>6: kept.clear()
            kept[key]=(s.matrix(p,True),s.matrix(p,False))
        O,E=kept[key]; return np.stack([(O@C[:,0])*S,E@C[:,1],E@C[:,2]],1)

def raster(d,mats,box,px):
    x0,x1,y0,y1=box; w=round((x1-x0)*px); h=round((y1-y0)*px); A=np.zeros((h,w))
    for p in d['P']:
        if not any(m in p['mat'] for m in mats): continue
        t=np.asarray(d['img'](p['img']).convert('RGBA'))[:,:,3].astype(float)/255; th,tw=t.shape; V=at(d,p['pos'])
        for tri in p['tri']:
            q=V[tri]; uv=p['uv'][tri]; X=(q[:,0]-x0)*px; Y=(y1-q[:,1])*px; a=max(int(X.min()),0),min(int(X.max())+2,w); b=max(int(Y.min()),0),min(int(Y.max())+2,h)
            if a[0]>=a[1] or b[0]>=b[1]: continue
            gx,gy=np.meshgrid(np.arange(*a)+.5,np.arange(*b)+.5); D=(X[1]-X[0])*(Y[2]-Y[0])-(X[2]-X[0])*(Y[1]-Y[0])
            if abs(D)<1e-9: continue
            l1=((gx-X[0])*(Y[2]-Y[0])-(X[2]-X[0])*(gy-Y[0]))/D; l2=((X[1]-X[0])*(gy-Y[0])-(gx-X[0])*(Y[1]-Y[0]))/D; l0=1-l1-l2; m=(l0>=0)&(l1>=0)&(l2>=0)
            u=(l0*uv[0,0]+l1*uv[1,0]+l2*uv[2,0])%1; v=(l0*uv[0,1]+l1*uv[1,1]+l2*uv[2,1])%1; s=t[(v*th).astype(int).clip(0,th-1),(u*tw).astype(int).clip(0,tw-1)]
            sub=(slice(*b),slice(*a)); A[sub]=np.where(m,np.maximum(A[sub],s),A[sub])
    return A
def shape(A,eps,least,x0,y1,px):
    # el dibujo como puntos y triangulos; ninguna arista mas larga que .022, para que siga una superficie redonda
    M=cv2.GaussianBlur((A>.5).astype('f4'),(0,0),1.0); cs,h=cv2.findContours((M>.5).astype('u1'),cv2.RETR_CCOMP,cv2.CHAIN_APPROX_NONE); V=[];T=[];n=0
    for i,c in enumerate(cs):
        if h[0][i][3]>=0 or cv2.contourArea(c)<least: continue
        rings=[c]+[cs[k] for k in range(len(cs)) if h[0][k][3]==i and cv2.contourArea(cs[k])>least]
        P=[cv2.approxPolyDP(r,eps,True)[:,0].astype('f4') for r in rings]; P=[p for p in P if len(p)>2]
        if not P: continue
        v=np.concatenate(P); t=ec.triangulate_float32(v,np.cumsum([len(p) for p in P]).astype('u4'))
        V.append(v); T.append(np.asarray(t).reshape(-1,3).astype(int)+n); n+=len(v)
    v=np.concatenate(V); v=np.stack([x0+(v[:,0]+.5)/px,y1-(v[:,1]+.5)/px],1); t=np.concatenate(T)
    a=v[t]; s=(a[:,1,0]-a[:,0,0])*(a[:,2,1]-a[:,0,1])-(a[:,2,0]-a[:,0,0])*(a[:,1,1]-a[:,0,1]); t[s<0]=t[s<0][:,::-1]; v=[tuple(p) for p in v]; t=[tuple(x) for x in t]
    while True:
        L,e=max((np.hypot(v[x[i]][0]-v[x[(i+1)%3]][0],v[x[i]][1]-v[x[(i+1)%3]][1]),tuple(sorted((x[i],x[(i+1)%3])))) for x in t for i in range(3))
        if L<.022: break
        v.append(((v[e[0]][0]+v[e[1]][0])/2,(v[e[0]][1]+v[e[1]][1])/2)); m=len(v)-1; n=[]
        for x in t:
            for i in range(3):
                if tuple(sorted((x[i],x[(i+1)%3])))==e: n+=[(x[i],m,x[(i+2)%3]),(m,x[(i+1)%3],x[(i+2)%3])]; break
            else: n.append(x)
        t=n
    return np.array(v),np.array(t)
def iris_at(d): A=raster(d,['EyeIris'],(.02,.42,.22,.62),1000); ys,xs=np.where(A>.5); return np.array([(xs.min()+xs.max())/2000+.02,.62-(ys.min()+ys.max())/2000])
def lift(net,C,b,d):
    # cuanto mas alla de donde lo dejaria la red esta el iris de verdad
    m=iris_at(b); V=at(b,b['face']['pos']); V=V[V[:,2]>-.12]; z=V[np.hypot(V[:,0]-m[0],V[:,1]-m[1]).argsort()[:3],2].mean(); return iris_at(d)-(m+net.at(C,np.array([[*m,z]]))[0,:2])
def iris(d):
    A=raster(d,['EyeIris'],(.02,.42,.22,.62),1000); ys,xs=np.where(A>.5); return np.array([np.ptp(xs)+1,np.ptp(ys)+1])/2000

def nearest(p,T,many=48):
    # el punto mas cercano de una malla de triangulos, para cada punto: se mira en los de centro mas cercano
    from scipy.spatial import cKDTree
    near=cKDTree(T.mean(1)).query(p,min(many,len(T)))[1]; A=T[near]; a=A[:,:,0]; ab=A[:,:,1]-a; ac=A[:,:,2]-a; q=p[:,None]; dot=lambda u,v:(u*v).sum(2); w=q-a
    d00,d01,d11,d20,d21=dot(ab,ab),dot(ab,ac),dot(ac,ac),dot(w,ab),dot(w,ac); den=np.maximum(d00*d11-d01**2,1e-18); v=(d11*d20-d01*d21)/den; u=(d00*d21-d01*d20)/den
    best=a+ab*v[...,None]+ac*u[...,None]; D=np.where((v<0)|(u<0)|(u+v>1),9,np.linalg.norm(best-q,axis=2))
    for s,e in((a,ab),(a,ac),(a+ab,ac-ab)):
        k=np.clip(dot(q-s,e)/np.maximum(dot(e,e),1e-18),0,1); r=s+e*k[...,None]; x=np.linalg.norm(r-q,axis=2); m=x<D; D=np.where(m,x,D); best=np.where(m[...,None],r,best)
    k=D.argmin(1); i=np.arange(len(p)); return best[i,k],D[i,k]
def strange_net(net,b,n):
    d,a,D,pb,pD,back=strange(b,n); keep=np.ones(len(a),bool); hold=back[back[:,1]<-.10]
    for _ in range(3):
        # Lo que no va con sus vecinos cae en otra parte del mapa: fuera.
        C=net.fit(*deep(np.concatenate([a[keep],pb,hold]),np.concatenate([D[keep],pD,0*hold])),lam=1e-2); keep=np.linalg.norm(net.at(C,a)-D,axis=1)<.02
    # Los dos mapas no coinciden del todo. Desde ahi, cada punto de cara, craneo y bajo la mandibula se posa en la piel de
    # la otra cabeza y resbala por ella hasta que nada queda apretado; ojos, boca y punta de nariz se quedan en lo suyo.
    skin=[d['face']]+[p for p in d['P'] if 'Body_00_SKIN' in p['mat']]; S=np.concatenate([at(d,p['pos'])[p['tri']] for p in skin]); S=S[S[:,:,1].min(1)>-.14]
    rest=np.concatenate([at(b,b[k]['pos'][np.unique(b[k]['tri'])]) for k in('skull','trunk')]); rest=rest[rest[:,1]>-.10]; q=np.concatenate([a,rest]); tip=q[:,2].argmax(); w=(a[:,2]<a[tip,2]-.02)
    nose=a[~w]; nD=net.at(C,nose); q=np.concatenate([a[w],rest]); pin=np.concatenate([pb,hold,nose,nose]); pinD=np.concatenate([pD,0*hold,nD,nD]); G=net.at(C,q)
    for k in range(40):
        on,far=nearest(q+G,S); G=np.where((far<.035)[:,None],on-q,G); C=net.fit(*deep(np.concatenate([q,pin]),np.concatenate([G,pinD])),lam=2e-2 if k<34 else 2e-3); G=net.at(C,q)
    _,far=nearest(q+G,S); face=far[:w.sum()]; r=np.linalg.norm(net.at(C,pb)-pD,axis=1); print(f'{n:10s} sobre {b["n"]:10s} se mueve {np.linalg.norm(G,axis=1).mean():.4f}, a la superficie: cara {face.mean():.4f} {np.quantile(face,.95):.4f}; bordes {r.mean():.4f} {r.max():.4f}'); return d,C

if __name__=='__main__':
    out=bytearray(); i16=lambda a:np.clip(np.round(np.asarray(a,float)*20000),-32767,32767).astype('<i2').tobytes()
    def nums(a): a=np.asarray(a); out.extend(struct.pack('<HH',len(a),a.shape[1])); out.extend(i16(a))
    def ints(a): a=np.asarray(a).reshape(-1); out.extend(struct.pack('<HH',len(a),0)); out.extend(a.astype('<u2').tobytes())
    net=Net(); H={n:load(n) for n in('f_shino','f_base','f_dark2','f_vita','f_rubin','f_vivi','m_sakurada','m_base','m_hairm')}; C={}
    for n in H:
        b=H[BASE[n[0]]]
        if n!=b['n']:
            p,D=moves(b,H[n]); C[n]=net.fit(*deep(p,D)); e=np.linalg.norm(net.at(C[n],p)-D,axis=1); print(f'{n:9s} se mueve {np.linalg.norm(D,axis=1).mean():.4f}, error medio {e.mean():.4f}, maximo {e.max():.4f}')
    # Lo que distingue a cada una de la cabeza corriente de su sexo, llevado al otro.
    F,M=H['f_shino'],H['m_sakurada']; pm,qf=across(M,F); pf,qm=across(F,M); T={}
    for n in('f_dark2','f_vita','f_rubin','f_vivi'): T[n]=net.fit(*deep(pm,net.at(C[n]-C['f_base'],qf)))
    T['m_hairm']=net.fit(*deep(pf,net.at(C['m_hairm']-C['m_base'],qm)))
    # Las de Karindou, cada una desde la base de su sexo.
    NEW={'n_fleur':'f_shino','n_vanasya':'f_shino','n_yueji':'f_shino','n_vulpek':'m_sakurada'}; hers=['n_fleur','n_vanasya','n_yueji']
    for n,b in NEW.items(): H[n],C[n]=strange_net(net,H[b],n)
    # Y otra vez, desde la base del otro sexo: son caras que valen tal cual para los dos.
    for n,b in NEW.items(): o='x'+n[1:]; H[o],C[o]=strange_net(net,F if b=='m_sakurada' else M,n); T[n]=C[o]
    for n,b in list(NEW.items()): NEW['x'+n[1:]]='f_shino' if b=='m_sakurada' else 'm_sakurada'
    order=['f_base','f_dark2','f_vita','f_rubin','f_vivi']; nets=[C[n] for n in order]+[T['m_hairm']]+[C['m_base']]+[T[n] for n in order[1:]]+[C['m_hairm']]+[C[n] for n in hers]+[T['n_vulpek']]+[T[n] for n in hers]+[C['n_vulpek']]
    print('red',net.n,'redes',len(nets)); out.extend(struct.pack('<HHHH',*net.n,len(nets))); [out.extend(i16(c)) for c in nets]
    # Cuanto mas ancho y mas alto es el iris de cada una que el de la cabeza de la que parte la red. El de la
    # mujer corriente es muy bajo: comparados con el, los de los hombres saldrian mas altos que el ojo.
    I={n:iris(H[n]) for n in H}; big=lambda a,b:I[a]/I[b]; ratio=[big(n,'f_shino') for n in order]+[big('m_hairm','m_base'),big('m_base','m_sakurada')]+[big(n,'f_shino') for n in order[1:]]+[big('m_hairm','m_sakurada')]
    side=hers+['x_vulpek','x_fleur','x_vanasya','x_yueji','n_vulpek']; ratio+=[big(n,NEW[n]) for n in side]
    # Y cuanto mas alla cae su centro. En las primeras doce, nada: su sitio es el nuestro.
    move={n:lift(net,C[n],H[NEW[n]],H[n]) for n in NEW}; away=[[0,0]]*12+[move[n] for n in side]
    print(np.round(ratio,3).tolist(),{n:m.round(4).tolist() for n,m in move.items()}); nums(np.c_[ratio,away])
    # Pestanas y cejas, donde estarian en la cabeza sin mover.
    # Las de Vanasya sobre un hombre no se usan: lleva las nuestras.
    for n in order+['m_hairm']+[n for n in NEW if n!='x_vanasya']:
        d=H[n]; b=H[NEW.get(n) or BASE[n[0]]]; front=at(b,b['face']['pos'][np.unique(b['face']['tri'])]); front=front[front[:,2]>-.12]
        def home(v):
            q=v.copy()
            for _ in range(30):
                z=np.array([front[np.hypot(front[:,0]-x,front[:,1]-y).argsort()[:3],2].mean() for x,y in q]); q=v-net.at(C[n],np.c_[q,z])[:,:2]
            return q
        # Las cejas acaban en trazos suaves: con el corte a la mitad se quedarian en un hilo.
        for mats,eps,least,thin in((['Eyeline','Eyelash'],1.0,12,0),(['Brow'],.9,10,.36 if n=='m_hairm' else .2)):
            v,t=shape(raster(d,mats,(.02,.42,.22,.62),2000)+thin,eps,least,.02,.62,2000); nums(home(v)); ints(t); print(n,mats[-1],len(v),len(t),end=' ')
        print()
    open(sys.argv[1],'wb').write(out); print(len(out),'bytes')
