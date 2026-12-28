# campos.py OUT.bin   Las demas cabezas CC0 de VRoid como movimiento de las dos nuestras (Shino y Sakurada).
# Todas comparten malla: el mismo punto de la imagen de la piel es el mismo punto de la cara, tambien de
# mujer a hombre. De cada una se guarda cuanto se mueve cada punto, en una red de splines cubicos, y sus
# pestanas y cejas dibujadas, llevadas a la cabeza sin mover. Los .vrm van en __S__/cc0 :
#   f_shino f_base f_dark2 f_vita f_rubin f_vivi m_sakurada m_base m_hairm
# De https://opengameart.org/content/vroid-studio-cc0-models: f_base = Base_Female, m_base = Base_Male, f_dark2 = AvatarSample_D_Darkness,
#   f_shino = Sendagaya Shino, m_sakurada = Sakurada Fumiriya. De github.com/madjin/vrm-samples (vroid/beta): f_vita = Vita,
#   f_rubin = Victoria_Rubin, f_vivi = Vivi, m_hairm = HairSample_Male. Todas CC0. Hace falta numpy, pillow, opencv-python-headless y mapbox_earcut.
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
        S=np.where(p[:,0]<0,-1.,1.); out=[]; E=1e-9*np.eye(int(np.prod(s.n))); key=p.tobytes()
        if getattr(s,'key',None)!=key:
            mid=np.zeros(len(E)); mid[:s.n[1]*s.n[2]]=1e7   # lo del medio no se va a un lado
            s.key=key; s.A=[s.matrix(p,o) for o in(True,False)]; s.G=[np.linalg.inv(A.T@A+lam*L+E+np.diag(m)) for A,L,m in zip(s.A,s.R,(mid,0*mid))]
        for c in range(3): k=0 if c==0 else 1; out.append(s.G[k]@(s.A[k].T@(D[:,c]*(S if c==0 else 1))))
        return np.stack(out,1)
    def at(s,C,p):
        S=np.where(p[:,0]<0,-1.,1.); O,E=s.matrix(p,True),s.matrix(p,False); return np.stack([(O@C[:,0])*S,E@C[:,1],E@C[:,2]],1)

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
        P=[cv2.approxPolyDP(r,eps,True)[:,0].astype('f4') for r in rings]; P=[p for p in P if len(p)>2]; v=np.concatenate(P); t=ec.triangulate_float32(v,np.cumsum([len(p) for p in P]).astype('u4'))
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
def iris(d):
    A=raster(d,['EyeIris'],(.02,.42,.22,.62),1000); ys,xs=np.where(A>.5); return np.array([np.ptp(xs)+1,np.ptp(ys)+1])/2000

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
    order=['f_base','f_dark2','f_vita','f_rubin','f_vivi']; nets=[C[n] for n in order]+[T['m_hairm']]+[C['m_base']]+[T[n] for n in order[1:]]+[C['m_hairm']]
    print('red',net.n,'redes',len(nets)); out.extend(struct.pack('<HHHH',*net.n,len(nets))); [out.extend(i16(c)) for c in nets]
    # Cuanto mas ancho y mas alto es el iris de cada una que el de la cabeza de la que parte la red. El de la
    # mujer corriente es muy bajo: comparados con el, los de los hombres saldrian mas altos que el ojo.
    I={n:iris(H[n]) for n in H}; big=lambda a,b:I[a]/I[b]; ratio=[big(n,'f_shino') for n in order]+[big('m_hairm','m_base'),big('m_base','m_sakurada')]+[big(n,'f_shino') for n in order[1:]]+[big('m_hairm','m_sakurada')]
    print(np.round(ratio,3).tolist()); nums(ratio)
    # Pestanas y cejas, donde estarian en la cabeza sin mover.
    for n in order+['m_hairm']:
        d=H[n]; b=H[BASE[n[0]]]; front=at(b,b['face']['pos'][np.unique(b['face']['tri'])]); front=front[front[:,2]>-.12]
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
