# tonos.py   Tono de la piel de las texturas CC0 en cada punto de cuerpos.pkl -> tonos.npz. Quita calcetines y ropa interior pintados (rellena desde alrededor). Solo numeros.
import sys, pickle, numpy as np; sys.path.insert(0,'__S__/tools'); from cuerpos import load; from pielvroid import tex,sample,V
from collections import defaultdict
S='__S__/'
sets=pickle.load(open(S+'cuerpos.pkl','rb')); out=[]
def near(A,B):  # indice en A del mas cercano a cada punto de B
    r=np.zeros(len(B),int); d=np.zeros(len(B))
    for i in range(0,len(B),200): D=((B[i:i+200,None]-A[None])**2).sum(2); r[i:i+200]=D.argmin(1); d[i:i+200]=np.sqrt(D.min(1))
    return r,d
src=[]
for f in ('HairSample_Female','HairSample_Male'):
    d=load(V+f+'.vrm'); T,_=tex(V+f+'.vrm'); t=list(T.values())[0]; P=d['pos'].copy(); P[:,0]-=(P[:,0].max()+P[:,0].min())/2; lo=P[:,1].min(); N=d['bones']['neck'][1]-lo; P=(P-[0,lo,0])/N
    c=(sample(t,d['uv'],1)[:,:3]+sample(t,d['uv'],3)[:,:3])/2; src.append((P,c))
for k,(P,Q,W,g,B,names) in enumerate(sets):
    A,c=src[k]; i,d=near(A,P); C=c[i].copy(); 
    # los dos lados: media con el espejo
    j,_=near(A,P*[-1,1,1]); C=(C+c[j])/2
    x,y,z=P.T; hand=x>B['leftHand'][0]+.004; arm=x>B['leftUpperArm'][0]+.02
    ref=(~arm)&(y>.955)&(y<.995); base=np.median(C[ref],0)
    hole=(~arm)&(y>.560)&(y<(.735 if k==0 else .775))
    if k==1:
        hole|=(~arm)&(y<.175)
        # pie: el de la mujer, que es el mismo a otro tamano
        Pf,Qf,_,gf,_,_=sets[0]; a=np.unique(Qf[gf==1]); b=np.unique(Q[g==1]); n=lambda X:(X-X.min(0))/np.ptp(X,axis=0); q,e=near(n(Pf[a]),n(P[b])); print('pie: emparejado a',e.max().round(3)); C[b]=out[0][1][a[q]]*base; hole[b]=False
    nb=defaultdict(set)
    for q in Q:
        for m in range(4):
            u,v=q[m],q[(m+1)%4]
            if u!=v: nb[u].add(v); nb[v].add(u)
    # el borde tambien mezcla la prenda: se ensancha dos anillos
    for _ in range(1 if k==0 else 2): hole|=np.array([any(hole[w] for w in nb[v]) for v in range(len(P))])&(~arm)&(~((g_:=np.isin(np.arange(len(P)),np.unique(Q[g==1]))) if k==1 else np.zeros(len(P),bool)))
    H=np.where(hole)[0]; C[H]=np.median(C[~hole],0)
    for _ in range(4000):
        N=np.array([C[list(nb[v])].mean(0) for v in H[:0]]) if 0 else None; break
    idx=[np.array(sorted(nb[v])) for v in H]; pad=max(map(len,idx)); M=np.zeros((len(H),pad),int); w=np.zeros((len(H),pad))
    for a,l in enumerate(idx): M[a,:len(l)]=l; w[a,:len(l)]=1/len(l)
    for _ in range(3000): C[H]=(C[M]*w[:,:,None]).sum(1)
    # referencia: lo claro del pecho alto y la base del cuello, que en el nuestro es el tono pedido
    print('tono de referencia',(255*base).round())
    R=C/base; 
    # una pasada suave, menos en manos y pies, que llevan las unas
    smooth=~hand&~np.isin(np.arange(len(P)),np.unique(Q[g==1])); 
    for _ in range(2): X=R.copy(); 
    for v in np.where(smooth)[0]: X[v]=.5*R[v]+.5*R[list(nb[v])].mean(0)
    R=X; out.append((P,R)); print(['mujer','hombre'][k],'rellenos',len(H),'min',R.min(0).round(2),'mediana',np.median(R,0).round(3),'max',R.max(0).round(2))
np.savez(S+'tonos.npz',fem=out[0][1],masc=out[1][1])
for k,(P,Q,W,g,B,n) in enumerate(sets):
    R=out[k][1]; x,y,z=P.T
    for a in [(0,.03),(.06,.12),(.2,.3),(.34,.4),(.46,.52),(.54,.58),(.6,.64),(.66,.7),(.74,.78),(.82,.86),(.9,.94),(.96,1)]: m=(y>=a[0])&(y<a[1])&(x<.1); print(' ',['M','H'][k],a,R[m].mean(0).round(3),'min',R[m].min(0).round(2))
