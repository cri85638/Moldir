import sys; sys.path.insert(0,'tools'); from cuerpos import load; import numpy as np
from collections import Counter
N=('HairSample_Female','Victoria_Rubin','Sendagaya_Shino','Vita','Vivi','Darkness_Shibu','Sendagaya_Shibu','HairSample_Male','Sakurada_Fumiriya')
D={n:load(f'vrm-samples/vroid/beta/{n}.vrm') for n in N}
for n,d in D.items():
    P=d['pos']; M=P*[-1,1,1]; dist=np.array([np.linalg.norm(P-m,axis=1).min() for m in M])
    e=Counter(tuple(sorted(x)) for t in d['tri'] for x in ((t[0],t[1]),(t[1],t[2]),(t[2],t[0]))); 
    print(n,'verts',len(P),'tris',len(d['tri']),'y',P[:,1].min().round(3),P[:,1].max().round(3),'espejo: max %.4f media %.5f'%(dist.max(),dist.mean()),'bordes',sum(v==1 for v in e.values()),'raros',sum(v>2 for v in e.values()),d['prims'])
for a in N: print(a.ljust(20),''.join('=' if D[a]['tri'].shape==D[b]['tri'].shape and (D[a]['tri']==D[b]['tri']).all() else '.' for b in N))
