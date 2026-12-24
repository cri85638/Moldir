# bodiesbin.py salida.bin   Escribe data/bodies.bin (ver src/bodies.rs). Antes: horneacuerpo.py y tonos.py
import pickle,numpy as np,struct,sys
from collections import defaultdict,Counter,deque
S='__S__/'
SHIFT=(-.0140,-.0235); CUT=(1.005,1.010)
THUMB={'ThumbProximal':'ThumbMetacarpal','ThumbIntermediate':'ThumbProximal'}
NAMES=['hips','spine','chest','upperChest','neck','head']+[s+b for s in('left','right') for b in ['Shoulder','UpperArm','LowerArm','Hand','UpperLeg','LowerLeg','Foot','Toes']+[f+j for f in('Index','Middle','Ring','Little') for j in('Proximal','Intermediate','Distal')]+['ThumbMetacarpal','ThumbProximal','ThumbDistal']]
def ours(n):
    for a,b in THUMB.items():
        if n.endswith(a): return n.replace(a,b)
    return n
TONE=np.load(S+'tonos.npz')  # tonos.py: color de cada punto frente al tono pedido
out=struct.pack('<B',len(NAMES)); 
for n in NAMES: out+=struct.pack('<B',len(n))+n.encode()
for sex,(P,Q,W,g,B,names) in enumerate(pickle.load(open(S+'cuerpos.pkl','rb'))):
    P=P+[0,0,SHIFT[sex]]; k=P[Q][:,:,1].max(1)<CUT[sex]; Q,g=Q[k],g[k]
    u=np.unique(Q); to=-np.ones(len(P),int); to[u]=np.arange(len(u)); tone=TONE[('fem','masc')[sex]][u]; P,W,Q=P[u],W[u],to[Q]
    e=Counter(tuple(sorted((a[i],a[(i+1)%4]))) for a in Q for i in range(4) if a[i]!=a[(i+1)%4]); adj=defaultdict(list)
    for (i,j),c in e.items():
        if c==1 and not(P[i][0]==0 and P[j][0]==0): adj[i].append(j); adj[j].append(i)
    ends=[v for v in adj if len(adj[v])==1]; assert len(ends)==2; rim=[max(ends,key=lambda v:P[v][2])]; 
    while rim[-1]!=min(ends,key=lambda v:P[v][2]): rim.append([v for v in adj[rim[-1]] if len(rim)<2 or v!=rim[-2]][0])
    nb=defaultdict(set)
    for a in Q:
        for i in range(4):
            if a[i]!=a[(i+1)%4]: nb[a[i]].add(a[(i+1)%4]); nb[a[(i+1)%4]].add(a[i])
    seen=set(); parts=[]
    for v0 in range(len(P)):
        if v0 in seen: continue
        c=[v0]; seen.add(v0)
        for v in c:
            for w in nb[v]:
                if w not in seen: seen.add(w); c.append(w)
        parts.append(c)
    print('piezas',[(len(c),(P[c].min(0)*100).round(1).tolist(),(P[c].max(0)*100).round(1).tolist()) for c in parts])
    flat=np.zeros_like(P); mask=np.zeros(len(P))
    if sex==0:
        c=[v for v in range(len(P)) if .02<P[v][0]<.075 and .85<P[v][1]<.93 and P[v][2]>.05]; pole=max(c,key=lambda v:len(nb[v])); R={pole:0}; q=deque([pole])
        while q:
            v=q.popleft()
            for w in nb[v]:
                if w not in R: R[w]=R[v]+1; q.append(w)
        print('polo',(P[pole]*100).round(1),'radios',len(nb[pole]))
        for r in range(0,16): v=[w for w in R if R[w]==r]; X=P[v]*100; print(r,len(v),'x %.1f..%.1f y %.1f..%.1f z %.1f..%.1f'%(X[:,0].min(),X[:,0].max(),X[:,1].min(),X[:,1].max(),X[:,2].min(),X[:,2].max()))
        K=int(sys.argv[2]) if len(sys.argv)>2 else 10
        inn=[v for v in R if R[v]<=K and P[v][0]>0]; X=P.copy()
        for _ in range(3000):
            for v in inn: X[v]=X[list(nb[v])].mean(0)
            if _>400: break
        flat=P-X; mask=np.array([min(1,max(0,(K+1-R.get(v,99))/2.5)) for v in range(len(P))])
        mask=np.where(P[:,0]>0,mask*mask*(3-2*mask),0); flat[mask==0]=0
        print('sale',(np.linalg.norm(flat,axis=1).max()*100).round(2),'puntos',len(inn))
    J=[B[k]+[0,0,SHIFT[sex]] for k in('leftUpperArm','leftLowerArm','leftHand')]; out+=struct.pack('<9h',*np.round(np.concatenate(J)*25000).astype(int))
    out+=struct.pack('<HHB',len(P),len(Q),len(rim))+b''.join(struct.pack('<H',v) for v in rim)
    col=[NAMES.index(ours(n)) if ours(n) in NAMES else 5 for n in names]
    for v in range(len(P)):
        w=np.zeros(len(NAMES)); np.add.at(w,col,W[v]); 
        if P[v][0]==0:  # en el centro, los dos lados por igual
            for i,n in enumerate(NAMES):
                if n.startswith('left'): j=NAMES.index('right'+n[4:]); m=(w[i]+w[j])/2; w[i]=w[j]=m
        t=np.argsort(-w)[:4]; q=w[t]/w[t].sum(); b=np.floor(q*255+.5).astype(int); b[0]+=255-b.sum()
        out+=struct.pack('<7h',*np.round(np.r_[P[v],flat[v],mask[v]]*25000).astype(int))+bytes(x for a,c in zip(t,b) for x in(int(a),int(c)))+bytes(np.clip(np.round(tone[v]*200),0,255).astype(int).tolist())
    small=np.zeros(len(P),bool)  # unas: piezas sueltas de pocos puntos
    for c in parts:
        if len(c)<40: small[c]=True
    print('caras de unas',sum(small[q[0]] for q in Q),'piezas de cara',sorted(set(map(int,g))))
    for a,h in zip(Q,g): out+=struct.pack('<4HB',*a,{1:3,2:4}.get(int(h),h) if small[a[0]] else h)
    print('cuerpo',sex,'puntos',len(P),'cuadros',len(Q),'aro',len(rim),(P[rim]*100).round(1).tolist()[::3])
open(sys.argv[1],'wb').write(out); print(len(out),'bytes')
