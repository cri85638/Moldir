# The two CC0 heads in our head frame: chin y=0, crown y=1, +Z front.
import sys; sys.path.insert(0,'__S__/tools')
import numpy as np, gltf
S='__S__/'
FILES={'K':S+'vrm-samples/vroid/beta/Sakurada_Fumiriya.vrm','W':S+'vrm-samples/vroid/beta/Sendagaya_Shino.vrm'}
def ref(k):
    P,hb,img,j=gltf.load(FILES[k]); skin=[p for p in P if 'SKIN' in p['mat']]
    ear=[p for p in skin if 'Face_00' in p['mat'] and len(np.unique(p['tri']))<250][0]; face=[p for p in skin if 'Face_00' in p['mat'] and len(np.unique(p['tri']))>250][0]
    fv=face['pos'][np.unique(face['tri'])]
    skull=[p for p in skin if 'Body' in p['mat'] and len(np.unique(p['tri']))<200][0]
    crown=skull['pos'][np.unique(skull['tri'])][:,1].max()
    m=fv[abs(fv[:,0])<.004]; front=m[(m[:,2]>m[:,2].max()-.045)]; chin=front[:,1].min()
    x0=(fv[:,0].max()+fv[:,0].min())/2; H=crown-chin
    return P,face,ear,skull,[p for p in skin if 'Body' in p['mat']],np.array([x0,chin,0]),H,hb,img
def tris(p,o,H): return (p['pos'][p['tri']]-o)/H
