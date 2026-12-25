import sys,json; S='__S__/'; sys.path.insert(0,S+'tools')
import numpy as np, refhead
refhead.FILES={k:v.replace(S+'vrm-samples','/home/user/madjin/vrm-samples') for k,v in refhead.FILES.items()}
P,face,ear,skull,body,o,H,hb,img=refhead.ref('W')
out=[]
for p in P:
    if 'HAIR' not in p['mat'].upper(): continue
    ids,inv=np.unique(p['tri'],return_inverse=True); pos=(p['pos'][ids]-o)/H+[0,0,-.330]; uv=p['uv'][ids]
    print(p['mat'],len(ids),len(p['tri']),pos.min(0).round(2),pos.max(0).round(2),'uv',uv.min(0).round(3),uv.max(0).round(3))
    out.append(dict(mat=p['mat'],pos=pos.round(4).tolist(),uv=uv.round(4).tolist(),tri=inv.reshape(-1,3).tolist()))
json.dump(out,open(S+'pelo/shino_raw.json','w'))
