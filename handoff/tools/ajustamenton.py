# Busca los numeros del campo "barbilla redonda" que devuelven el contorno aprobado. Copia en numpy de bend.rs (piel).
import sys, os, numpy as np; sys.path.insert(0,'__S__/tools'); import menton as M
S='__S__/ex/'
ramp=lambda a,b,t:(lambda x:x*x*(3-2*x))(np.clip((t-a)/(b-a),0,1))
def plain(n):
    P,T=M.load(S+f'vB/{n}.vrm'); return P,T
# cabeza llana: chica (kin 0). Pasar a alturas de cabeza con la barbilla en 0
P,T=plain('chica'); top=P[:,1].max(); mid=P[abs(P[:,0])<.002]; zf=mid[:,2].max(); chin=mid[mid[:,2]>zf-0.045][:,1].min(); H=(top-chin); 
# coordenadas propias: el punto (0, y, z) con y=.232 z max es la nariz: z_cara = z + desfase
Q=(P-[0,chin,0])/H*0.998; nose=Q[(abs(Q[:,0])<.004)&(abs(Q[:,1]-.234)<.02)][:,2].max(); Q[:,2]+=0.142-nose; Q[:,1]+=0.002
face=Q[:,2]>-0.55
def pull(p,at,i,o): return ramp(o,i,np.linalg.norm(p-np.array(at),axis=1))
def bend(p,f,k):
    s=np.sign(p[:,0]); q=np.abs(p)*[1,0,0]+p*[0,1,1]; d=np.zeros_like(p); W,D,C,K,J,N,pt=[f.get(x,1.0) for x in ('width','depth','crown','cheeks','jaw','chin')]+[f.get('point',.5)]
    d[:,0]+=s*((W-1)*q[:,0]*(.62+.38*ramp(.08,.34,q[:,0]))*ramp(-.10,.16,p[:,1])); ch=.36*(K-1)*pull(q,[.285,.225,-.07],.02,.27); jw=.30*(J-1)*pull(q,[.25,.115,-.19],.03,.26)
    d[:,0]+=s*(.93*ch+jw); d[:,1]+=-.22*jw; d[:,2]+=.36*ch
    flat=q*[.42,1,1]; lg=.13*(N-1)*pull(flat,[0,.005,-.01],.035,.27); d[:,1]-=lg; d[:,2]+=.16*lg
    th=pt-.5; long=max(N-1,0)
    if th<0 or long>0:
        a=-min(th,0); r=a
        d[:,0]+=k[1]*r*p[:,0]*pull(q,[0,k[2],-.01],k[3],k[4]); d[:,1]-=k[5]*r*pull(q,[k[6],k[7],-.05],k[8],k[9])
    free=np.maximum(ramp(-.06,.045,p[:,1]),ramp(-.15,-.06,p[:,2])); return p+d*free[:,None]
def outline(p):
    m=p[abs(p[:,0])<.004]; zf=m[:,2].max(); c=m[m[:,2]>zf-0.18][:,1].min(); e=(p-[0,c,0])[T]; out=[]
    for y in Y:
        s=e[:,:,1]-y; r=[]
        for a,b in ((0,1),(1,2),(2,0)):
            m=(s[:,a]*s[:,b]<0); t=s[m,a]/(s[m,a]-s[m,b]); r.append(e[m,a]+(e[m,b]-e[m,a])*t[:,None])
        r=np.concatenate(r); r=r[r[:,2]>zf-0.50]; out.append(1000*r[:,0].max())
    return np.array(out)
Y=[.006,.012,.02,.03,.045,.06,.08,.10,.13,.16]; M.Y=Y
C={'aoi':dict(width=1.03,chin=.88,point=.3,cheeks=1.05),'yuki':dict(width=.965,chin=1.05,point=.3,cheeks=.96),'sora':dict(width=.98,jaw=.97,chin=1.07,point=.3,cheeks=.95),'rei':dict(width=.98,chin=1.04,point=.25),'mujer':dict(chin=1.03,point=.35)}
goal={n:M.outline(S+f'vA/{n}.vrm') for n in C}; w=np.array([.5,1,1.2,1.3,1.4,1.4,1.3,1.2,1,.7])
def err(k): 
    if k[4]>.34 or k[3]>=k[4]-.02 or k[8]>=k[9]-.02 or min(k[3],k[8])<0: return 1e9
    return sum((lambda d:(w*np.where(d<1,3,1)*(d-1.5)**2).sum())(outline(bend(Q,f,k))-goal[n]) for n,f in C.items())+3*max(0,k[5]-.2)**2*1e4
if __name__=='__main__':
    print('llana',outline(Q).round()); 
    k=np.array([.6,1.0,.05,.06,.24,.06,.12,.06,.02,.17]); st=np.array([.3,.3,.02,.02,.04,.03,.03,.02,.015,.04]); X=[k]+[k+st*np.eye(10)[i] for i in range(1,10)]; F=[err(x) for x in X]
    for it in range(420):
        o=np.argsort(F); X=[X[i] for i in o]; F=[F[i] for i in o]; c=np.mean(X[:-1],0); r=c+(c-X[-1]); fr=err(r)
        if fr<F[0]: e=c+2*(c-X[-1]); fe=err(e); X[-1],F[-1]=(e,fe) if fe<fr else (r,fr)
        elif fr<F[-2]: X[-1],F[-1]=r,fr
        else:
            q=c+.5*(X[-1]-c); fq=err(q)
            if fq<F[-1]: X[-1],F[-1]=q,fq
            else: X=[X[0]]+[X[0]+.5*(x-X[0]) for x in X[1:]]; F=[F[0]]+[err(x) for x in X[1:]]
    k=X[int(np.argmin(F))]; print('error',min(F),'k',k.round(4).tolist())
    for n,f in C.items(): o=outline(bend(Q,f,k)); print(n,'dif',(o-goal[n]).round().astype(int).tolist())
