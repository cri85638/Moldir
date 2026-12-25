import sys,json,struct,numpy as np
b=open(sys.argv[1],'rb').read(); n,=struct.unpack_from('<I',b,12); j=json.loads(b[20:20+n]); B=b[20+n+8:]
def acc(i):
    a=j['accessors'][i]; v=j['bufferViews'][a['bufferView']]; o=v.get('byteOffset',0)+a.get('byteOffset',0); c={'VEC3':3,'SCALAR':1}[a['type']]; dt={5126:'<f4',5125:'<u4',5123:'<u2'}[a['componentType']]; return np.frombuffer(B,dt,a['count']*c,o).reshape(-1,c)
for m in j['meshes']:
    if m['name'] in('body','neck'):
        p=m['primitives'][0]['attributes']; P=acc(p['POSITION']); N=acc(p['NORMAL']); k=(abs(P[:,0])<1e-6)&(P[:,1]>float(sys.argv[2]))
        for back in (0,1):
            q=k&((P[:,2]<-.03)==bool(back)); o=np.argsort(P[q,1]); print(m['name'],'detras' if back else 'delante'); print('\n'.join('%.4f %.4f  n %.2f %.2f'%(a[1],a[2],b[1],b[2]) for a,b in zip(P[q][o],N[q][o])))
