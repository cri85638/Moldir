# fithead.py: how far each point of our plain head (grid0.txt) must move to lie on the two CC0 heads.
# The surface is drawn onto theirs step by step, stiff at first and softer later. Writes fit.npy (2,39,23,3).
import sys; sys.path.insert(0,'__S__/tools')
from refhead import *
g=np.loadtxt(S+'grid0.txt')[:,2:].reshape(39,23,3); SHIFT={'K':-.400,'W':-.330}
def nearest(p,T):
    a=T[:,0]; ab=T[:,1]-a; ac=T[:,2]-a; best=np.full(len(p),9.); out=p.copy()
    n=np.cross(ab,ac); L=np.linalg.norm(n,axis=1); ok=L>1e-10; a,ab,ac,n=a[ok],ab[ok],ac[ok],n[ok]/L[ok][:,None]
    d00=(ab*ab).sum(1); d01=(ab*ac).sum(1); d11=(ac*ac).sum(1); den=d00*d11-d01**2
    for i,q in enumerate(p):
        w=q-a; d20=(w*ab).sum(1); d21=(w*ac).sum(1); v=(d11*d20-d01*d21)/den; u=(d00*d21-d01*d20)/den
        # inside the face, otherwise on an edge
        c=[a+ab*v[:,None]+ac*u[:,None]]; bad=(v<0)|(u<0)|(u+v>1); D=np.linalg.norm(c[0]-q,axis=1); D[bad]=9
        for s,e,l in((a,ab,d00),(a,ac,d11),(a+ab,ac-ab,((ac-ab)**2).sum(1))):
            t=np.clip(((q-s)*e).sum(1)/l,0,1); r=s+e*t[:,None]; dd=np.linalg.norm(r-q,axis=1); m=dd<D; D=np.where(m,dd,D); c[0][m]=r[m]
        k=D.argmin(); out[i]=c[0][k]; best[i]=D[k]
    return out,best
def smooth(F,l):
    m=np.concatenate([F[:,1:2]*[-1,1,1],F,F[:,-2:-1]*[-1,1,1]],1); m=np.concatenate([m[:1],m,m[-1:]],0); return F*(1-l)+l*(m[:-2,1:-1]+m[2:,1:-1]+m[1:-1,:-2]+m[1:-1,2:])/4
def front(p,T):
    # the outermost place straight ahead
    a,b,c=T[:,0],T[:,1],T[:,2]; d=(b[:,0]-a[:,0])*(c[:,1]-a[:,1])-(c[:,0]-a[:,0])*(b[:,1]-a[:,1]); ok=abs(d)>1e-12; a,b,c,d=a[ok],b[ok],c[ok],d[ok]
    u=((p[0]-a[:,0])*(c[:,1]-a[:,1])-(c[:,0]-a[:,0])*(p[1]-a[:,1]))/d; v=((b[:,0]-a[:,0])*(p[1]-a[:,1])-(p[0]-a[:,0])*(b[:,1]-a[:,1]))/d; m=(u>=0)&(v>=0)&(u+v<=1)
    return (a[m,2]+u[m]*(b[m,2]-a[m,2])+v[m]*(c[m,2]-a[m,2])).max() if m.any() else None
out=[]
for k in 'KW':
    P,face,ear,skull,body,o,H,hb,img=ref(k); R=np.concatenate([tris(face,o,H)]+[tris(b,o,H) for b in body]); R=R[R[:,:,1].min(1)>-.16]+[0,0,SHIFT[k]]
    Ri=R[(abs(R[:,:,0]).min(1)<.45)]; Ri=np.concatenate([Ri,Ri*[-1,1,1]])
    F=np.zeros(g.shape); rr=np.arange(39)*.5; act=np.clip((rr-.4)/2.0,0,1)[:,None,None]; flat=np.clip((rr-1.6)/.8,0,1)[:,None]
    for it in range(26):
        q=(g+F).reshape(-1,3); t,d=nearest(q,Ri); t=t.reshape(g.shape); dd=(t-q.reshape(g.shape))*act; dd[:,:,1]*=flat; F=F+dd
        lam=max(0,.9*(1-it/20)); n=max(1,int(9*(1-it/22)))
        for _ in range(n if it<22 else 0): F=smooth(F,lam)
        F[:,0,0]=0; F[:,-1,0]=0
    # The front of the face keeps its places seen from ahead: only the depth is theirs.
    for j in range(8,37):
        for i in range(17):
            p=g[j,i]; ss=lambda t:(lambda t:t*t*(3-2*t))(np.clip(t,0,1)); w=ss((p[1]-.02)/.09)*ss((.315-p[0])/.115)*ss((.86-p[1])/.20)
            if w>0:
                z=front(p,Ri)
                hole=(.095<p[0]<.275) and (.31<p[1]<.475)
                if z is not None and not hole and abs(z-p[2])<.13: F[j,i]=F[j,i]*(1-w)+np.array([0,0,z-p[2]])*w
                elif hole: F[j,i]=np.nan
    bad=np.isnan(F[:,:,0]); X=np.where(bad[:,:,None],0,F)
    for _ in range(600):
        A=np.pad(X,((1,1),(1,1),(0,0)),'edge'); X=np.where(bad[:,:,None],(A[:-2,1:-1]+A[2:,1:-1]+A[1:-1,:-2]+A[1:-1,2:])/4,X)
    F=X
    # Calm everything but the middle of the face, where nose and lips are.
    calm=np.clip((g[:,:,0]-.05)/.05,0,1); calm[g[:,:,1]>.45]=1; calm[g[:,:,1]<.05]=1
    for _ in range(3): F=F+(smooth(F,.5)-F)*calm[:,:,None]
    F[:,0,0]=0; F[:,-1,0]=0
    q=g+F; a=np.cross(q[:-1,1:]-q[:-1,:-1],q[1:,:-1]-q[:-1,:-1]); b=np.cross(g[:-1,1:]-g[:-1,:-1],g[1:,:-1]-g[:-1,:-1]); print('turned over',int(((a*b).sum(2)<0)[6:].sum()))
    _,d=nearest((g+F)[6:].reshape(-1,3),Ri); print(k,'left between them: mean %.4f max %.4f'%(d.mean(),d.max())); out.append(F)
np.save(S+'fit.npy',np.array(out))
