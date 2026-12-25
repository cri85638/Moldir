# horneacuerpo.py salida.bin   Cuerpos CC0 de VRoid (HairSample_Female y HairSample_Male) -> media malla en cuadros, normalizada por suelo-cuello.
# Escribe tambien tablas TORSO, LEG, ARM y huesos para body.rs en cuerpo_tablas.txt
import sys; sys.path.insert(0,'__S__/tools'); from cuerpos import load; import numpy as np, struct
from collections import defaultdict,Counter
V='__S__/vrm-samples/vroid/beta/'
def weld(P,T,W,G,tol):
    # une puntos de piezas distintas que casi coinciden
    n=len(P); to=np.arange(n); grp=[set() for _ in range(n)]
    for t,g in zip(T,G):
        for v in t: grp[v].add(g)
    e=Counter(tuple(sorted(x)) for t in T for x in ((t[0],t[1]),(t[1],t[2]),(t[2],t[0]))); b=np.array(sorted({v for k,c in e.items() if c==1 for v in k}))
    for i in b:
        d=np.linalg.norm(P[b]-P[i],axis=1); 
        for j in b[np.argsort(d)][1:4]:
            if np.linalg.norm(P[j]-P[i])<tol and j<i and not(grp[i]&grp[j]): to[i]=to[j]; break
    T=to[T]; return T
def half(d,toe=None):
    P,T,W,G=d['pos'].copy(),d['tri'],d['w'],d['grp']; P[:,0]-=(P[:,0].max()+P[:,0].min())/2
    T=weld(P,T,W,G,.002*d['bones']['neck'][1])
    # simetria exacta: centro y media de los dos lados
    P[np.abs(P[:,0])<1.2e-3,0]=0; M=P*[-1,1,1]; near=np.array([np.linalg.norm(P-m,axis=1).argmin() for m in M]); P=(P+P[near]*[-1,1,1])/2
    c=P[T].mean(1)[:,0]>0; T,G=T[c],G[c]; assert P[T].min(axis=(0,1))[0]>-1e-6, P[T].min(axis=(0,1))
    return P,T,W,G
def quads(P,T,G):
    n=np.cross(P[T[:,1]]-P[T[:,0]],P[T[:,2]]-P[T[:,0]]); n/=np.linalg.norm(n,axis=1)[:,None]+1e-12
    E=defaultdict(list)
    for i,t in enumerate(T):
        for k in range(3): E[tuple(sorted((t[k],t[(k+1)%3])))].append((i,k))
    c=[]
    for e,l in E.items():
        if len(l)!=2: continue
        (i,k),(j,m)=l
        q=[T[i][(k+1)%3],T[i][(k+2)%3],T[i][k],T[j][(m+2)%3]]; X=P[q]
        a=[]
        for z in range(4):
            u,v=X[z-1]-X[z],X[(z+1)%4]-X[z]; a.append(np.degrees(np.arccos(np.clip(u@v/(np.linalg.norm(u)*np.linalg.norm(v)+1e-12),-1,1))))
        s=max(abs(x-90) for x in a)+40*(1-n[i]@n[j])-(12 if abs(i-j)==1 else 0)
        if max(a)<168: c.append((s,i,j,q))
    c.sort(key=lambda x:x[0]); used=set(); Q=[]; g=[]
    for s,i,j,q in c:
        if i in used or j in used or G[i]!=G[j]: continue
        used|={i,j}; Q.append(q); g.append(G[i])
    for i,t in enumerate(T):
        if i not in used: Q.append([t[0],t[1],t[2],t[2]]); g.append(G[i])
    return np.array(Q),np.array(g)
def ring(T,G,a,b,P):
    r=sorted({v for t in T[G==a] for v in t}&{v for t in T[G==b] for v in t}); return r
F=load(V+'HairSample_Female.vrm'); M=load(V+'HairSample_Male.vrm')
def norm(d): lo=d['pos'][:,1].min(); N=d['bones']['neck'][1]-lo; return lo,N
def ready(d):
    lo,N=norm(d); P,T,W,G=half(d); P=(P-[0,lo,0])/N; B={k:(v-[0,lo,0])/N for k,v in d['bones'].items()}; B={k:v*[1,1,1] for k,v in B.items()}
    return P,T,W,G,B,list(d['names'])
fP,fT,fW,fG,fB,fn=ready(F); mP,mT,mW,mG,mB,mn=ready(M)
# Los dedos del pie del hombre: el pie de la mujer, a su tamano.
fr,mr=ring(fT,fG,0,1,fP),ring(mT,mG,0,1,mP); print('aros del tobillo',len(fr),len(mr))
def order(P,r): c=P[r].mean(0); return [r[i] for i in np.argsort(np.arctan2(P[r][:,2]-c[2],P[r][:,0]-c[0]))]
fr,mr=order(fP,fr),order(mP,mr)
if len(fr)==len(mr):
    k=min(range(len(fr)),key=lambda s:sum(np.linalg.norm((fP[fr[(i+s)%len(fr)]]-fP[fr].mean(0))-(mP[mr[i]]-mP[mr].mean(0))) for i in range(len(fr)))); fr=[fr[(i+k)%len(fr)] for i in range(len(fr))]
    foot=np.unique(fT[fG==1]); mf=np.unique(mT[mG==1]); sz=np.ptp(mP[mf],axis=0)/np.ptp(fP[foot],axis=0); print('escala del pie',sz.round(3))
    q=(fP[foot]-fP[fr].mean(0))*sz*[1,1,1]; q[:,1]*= mP[mr].mean(0)[1]/ (fP[fr].mean(0)[1]*sz[1]); q+=mP[mr].mean(0)
    at={v:i for i,v in enumerate(foot)}; res=np.array([mP[m]-q[at[f]] for f,m in zip(fr,mr)]); print('ajuste del aro max',np.abs(res).max().round(4))
    r0=q[[at[f] for f in fr]]; w=np.exp(-((q[:,None]-r0[None])**2).sum(2)/.012**2); q+= (w[:,:,None]*res[None]).sum(1)/np.maximum(w.sum(1),1)[:,None]
    base=len(mP); ids={v:base+i for i,v in enumerate(foot)}; ids.update({f:m for f,m in zip(fr,mr)})
    nn=sorted(set(mn)|set(fn)); 
    def re(W,n): o=np.zeros((len(W),len(nn))); o[:,[nn.index(x) for x in n]]=W; return o
    mW=np.concatenate([re(mW,mn),re(fW,fn)[foot]]); fW=re(fW,fn); mn=fn=nn; mP=np.concatenate([mP,q])
    keep=mG!=1; T1=np.array([[ids[v] for v in t] for t in fT[fG==1]]); mT=np.concatenate([mT[keep],T1]); mG=np.concatenate([mG[keep],np.ones(len(T1),int)])
def finish(P,T,W,G,B,n):
    Q,g=quads(P,T,G); u=np.unique(Q); to=-np.ones(len(P),int); to[u]=np.arange(len(u)); return P[u],to[Q],W[u],g,B,n
fem,masc=finish(fP,fT,fW,fG,fB,fn),finish(mP,mT,mW,mG,mB,mn)
import pickle; pickle.dump((fem,masc),open('__S__/cuerpos.pkl','wb'))
for n,(P,Q,W,g,B,_) in (('fem',fem),('masc',masc)): 
    e=Counter(tuple(sorted((q[i],q[(i+1)%4]))) for q in Q for i in range(4) if q[i]!=q[(i+1)%4]); b=[k for k,c in e.items() if c==1 and not(P[k[0]][0]==0 and P[k[1]][0]==0)]
    print(n,'puntos',len(P),'cuadros',(Q[:,2]!=Q[:,3]).sum(),'triangulos',(Q[:,2]==Q[:,3]).sum(),'bordes libres',len(b),'y',sorted({round(P[k[0]][1],2) for k in b})[:12])
