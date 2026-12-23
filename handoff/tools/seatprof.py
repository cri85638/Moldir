# Backmost line of the trousers seen from the side, and where it bends: only convex bends show as corners.
import sys; sys.path.insert(0,'__S__/tools')
from head_measure import *
for f in sys.argv[1:]:
    d=load(f); names=sorted({t['name'].split('#')[1].split('|')[0] for t in d['tris']})
    T=tri(d,r'^(bottom|pants|trousers|legs)$')
    if not len(T): print(names); continue
    H=max(np.array(t['pos'])[:,1].max() for t in d['tris'])
    P=T/H; res=[]
    for y in np.arange(.38,.70,.004):
        c=cut(P,np.array([0,1.,0]),y)
        if len(c): res.append((y,c[:,2].min()))
    r=np.array(res); s=np.degrees(np.arctan(np.gradient(r[:,1],r[:,0])))
    print(f,'z ',' '.join('%.3f:%.4f'%tuple(q) for q in r[::4]))
    k=np.diff(s); i=np.argsort(-np.abs(k))[:6]
    print('   bends',' '.join('%+.0f@%.3f'%(k[j],r[j,0]) for j in sorted(i)))
