# dedospie.py  Dedos del pie en la malla: a que altura del pie se separan y centro de cada uno. Solo numeros.
import numpy as np, sys; sys.path.insert(0,'__S__/tools'); from leecuerpos import cuerpos
def comps(ids,Q):
    par={i:i for i in ids}
    def f(a):
        while par[a]!=a: par[a]=par[par[a]]; a=par[a]
        return a
    for q in Q:
        k=[i for i in q if i in par]
        for a in k[1:]: par[f(a)]=f(k[0])
    g={}
    for i in ids: g.setdefault(f(i),[]).append(i)
    return sorted(g.values(),key=len,reverse=True)
for who,c in zip('MH',cuerpos()):
    P=c['P']; skin=[q for q,p in zip(c['Q'],c['piece']) if p==1]; S=set(i for q in skin for i in q)
    nails=comps(set(i for q,p in zip(c['Q'],c['piece']) if p==3 for i in q),[q for q,p in zip(c['Q'],c['piece']) if p==3]); print(who,'unas',[(P[n].mean(0).round(4).tolist(),len(n)) for n in nails])
    zs=P[sorted(S)][:,2]; print(' z',zs.min().round(4),zs.max().round(4))
    for z in np.linspace(zs.max()-.045,zs.max()-.004,22):
        g=comps({i for i in S if P[i][2]>z},skin); print(f'  z>{z:.4f}',len(g),[(len(k),round(P[k][:,0].mean(),3)) for k in g[:7]])
print('---- union entre dedos vecinos (z y altura donde se juntan) y camino mas corto por la piel')
import heapq
for who,c in zip('MH',cuerpos()):
    P=c['P']; nb={}
    for q,p in zip(c['Q'],c['piece']):
        if p!=1: continue
        for a,b in zip(q,q[1:]+q[:1]):
            if a!=b: nb.setdefault(a,set()).add(b); nb.setdefault(b,set()).add(a)
    ns=sorted((P[n].mean(0) for n in comps(set(i for q,p in zip(c['Q'],c['piece']) if p==3 for i in q),[q for q,p in zip(c['Q'],c['piece']) if p==3])),key=lambda v:v[0])
    keys=list(nb); seed=[min(keys,key=lambda i:np.linalg.norm(P[i]-n)) for n in ns]
    for top in (True,False):
        for a,b in zip(seed,seed[1:]):
            best={a:P[a][2]}; h=[(-P[a][2],a)]; prev={}
            while h:
                z,i=heapq.heappop(h)
                if i==b: break
                for j in nb[i]:
                    if top and P[j][1]<.0075: continue   # solo por arriba, no por la planta
                    k=min(-z,P[j][2])
                    if k>best.get(j,-9): best[j]=k; prev[j]=i; heapq.heappush(h,(-k,j))
            way=[b]
            while way[-1]!=a and way[-1] in prev: way.append(prev[way[-1]])
            low=min(way,key=lambda i:P[i][2]); print(who,'arriba' if top else 'todo','dedos',seed.index(a),seed.index(b),'se unen en',P[low].round(4),'camino',len(way))
