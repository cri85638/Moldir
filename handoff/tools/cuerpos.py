# Lee la piel del cuerpo de un VRM 0 de VRoid: posiciones (cara a +Z, izquierda +X), triangulos, uv, pesos por hueso humanoide, huesos.
import json,struct,numpy as np
def load(path):
    b=open(path,'rb').read(); n,=struct.unpack_from('<I',b,12); j=json.loads(b[20:20+n]); B=b[20+n+8:]
    def acc(i):
        a=j['accessors'][i]; v=j['bufferViews'][a['bufferView']]; dt={5126:'<f4',5125:'<u4',5123:'<u2',5121:'u1'}[a['componentType']]; c={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4,'MAT4':16}[a['type']]
        off=v.get('byteOffset',0)+a.get('byteOffset',0); st=v.get('byteStride') or np.dtype(dt).itemsize*c
        if st!=np.dtype(dt).itemsize*c: return np.stack([np.frombuffer(B,dt,c,off+k*st) for k in range(a['count'])])
        return np.frombuffer(B,dt,a['count']*c,off).reshape(-1,c)
    par={c:i for i,nd in enumerate(j['nodes']) for c in nd.get('children',[])}
    def world(i):
        p=np.zeros(3)
        while i is not None: p=p+np.array(j['nodes'][i].get('translation',[0,0,0])); i=par.get(i)
        return p
    flip=np.array([-1,1,-1.]); hb={h['bone']:h['node'] for h in j['extensions']['VRM']['humanoid']['humanBones']}; back={v:k for k,v in hb.items()}
    out=[]
    for nd in j['nodes']:
        if 'mesh' not in nd: continue
        for p in j['meshes'][nd['mesh']]['primitives']:
            m=j['materials'][p['material']]['name']
            if not any(k in m for k in ('Body_00_SKIN',)) : continue
            a=p['attributes']; joints=j['skins'][nd['skin']]['joints']
            def human(q):
                while q not in back:
                    if q not in par: return 'hips'
                    q=par[q]
                return back[q]
            out.append(dict(mat=m,node=nd['name'],pos=acc(a['POSITION']).astype(float)*flip,tri=acc(p['indices']).reshape(-1,3).astype(int),uv=acc(a['TEXCOORD_0']).astype(float),jo=acc(a['JOINTS_0']).astype(int),we=acc(a['WEIGHTS_0']).astype(float),names=[human(q) for q in joints]))
    # todo junto, un vertice por sitio, pesos por nombre de hueso
    names=sorted({x for o in out for x in o['names']}); P=[];T=[];U=[];W=[];G=[];o0=0
    for o in out:
        w=np.zeros((len(o['pos']),len(names))); ix=np.array([names.index(x) for x in o['names']])
        for c in range(4): np.add.at(w,(np.arange(len(w)),ix[o['jo'][:,c]]),o['we'][:,c])
        P.append(o['pos']); U.append(o['uv']); W.append(w); T.append(o['tri']+o0); G.append(np.full(len(o['tri']),len(G))); o0+=len(o['pos'])
    P,U,W,T,G=map(np.concatenate,(P,U,W,T,G)); used=np.unique(T); key={}; to=-np.ones(len(P),int); keep=[]
    for i in used:
        k=tuple((P[i]*2e4).round().astype(int))
        if k not in key: key[k]=len(keep); keep.append(i)
        to[i]=key[k]
    T=to[T]; ok=(T[:,0]!=T[:,1])&(T[:,1]!=T[:,2])&(T[:,0]!=T[:,2]); T=T[ok]; G=G[ok]; keep=np.array(keep)
    return dict(pos=P[keep],tri=T,grp=G,uv=U[keep],w=W[keep]/W[keep].sum(1,keepdims=True),names=names,bones={k:world(i)*flip for k,i in hb.items()},prims=[(o['mat'],len(o['tri'])) for o in out])
