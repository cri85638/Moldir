# Read a VRM 0.x file: load(path) -> dict of pieces by material (verts, tris, uv in our axes: face to +Z, left +X), bones, images.
import json,struct,numpy as np,io
from PIL import Image
def load(path):
    b=open(path,'rb').read(); n,=struct.unpack_from('<I',b,12); j=json.loads(b[20:20+n]); o=20+n+8; B=b[o:]
    def acc(i):
        a=j['accessors'][i]; v=j['bufferViews'][a['bufferView']]; dt={5126:'<f4',5125:'<u4',5123:'<u2',5121:'u1'}[a['componentType']]; c={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4,'MAT4':16}[a['type']]
        off=v.get('byteOffset',0)+a.get('byteOffset',0); st=v.get('byteStride'); w=np.dtype(dt).itemsize*c
        if st and st!=w: return np.stack([np.frombuffer(B,dt,c,off+k*st) for k in range(a['count'])])
        return np.frombuffer(B,dt,a['count']*c,off).reshape(-1,c)
    par={c:i for i,nd in enumerate(j['nodes']) for c in nd.get('children',[])}
    def world(i):
        p=np.zeros(3)
        while i is not None: p=p+np.array(j['nodes'][i].get('translation',[0,0,0])); i=par.get(i)
        return p
    flip=np.array([-1,1,-1.]); out=[]
    for i,nd in enumerate(j['nodes']):
        if 'mesh' not in nd: continue
        for p in j['meshes'][nd['mesh']]['primitives']:
            at=p['attributes']; pos=acc(at['POSITION']).astype(float)
            if 'skin' not in nd: pos=pos+world(i)
            m=j['materials'][p['material']]; t=m.get('pbrMetallicRoughness',{}).get('baseColorTexture',{}).get('index')
            out.append(dict(mesh=j['meshes'][nd['mesh']].get('name',''),mat=m['name'],pos=pos*flip,nrm=acc(at['NORMAL']).astype(float)*flip,uv=acc(at['TEXCOORD_0']).astype(float) if 'TEXCOORD_0' in at else None,tri=acc(p['indices']).reshape(-1,3).astype(int),img=None if t is None else j['textures'][t]['source'],targets=len(p.get('targets',[]))))
    def image(i):
        v=j['bufferViews'][j['images'][i]['bufferView']]; return Image.open(io.BytesIO(B[v.get('byteOffset',0):v.get('byteOffset',0)+v['byteLength']]))
    hb={h['bone']:world(h['node'])*flip for h in j['extensions']['VRM']['humanoid']['humanBones']}
    return out,hb,image,j
if __name__=='__main__':
    import sys,os
    for f in sys.argv[1:]:
        P,hb,img,j=load(f); print('==',f,{k:hb[k].round(3) for k in('head','neck','leftEye')if k in hb})
        n=os.path.basename(f)[:4]; os.makedirs('tex',exist_ok=True); done=set()
        for p in P:
            u=np.unique(p['tri']); q=p['pos'][u]; print('  ',p['mesh'],'|',p['mat'],len(u),len(p['tri']),q.min(0).round(3),q.max(0).round(3),'img',p['img'],'morph',p['targets'])
            if p['img'] is not None and p['img'] not in done: done.add(p['img']); im=img(p['img']); im.save(f'tex/{n}_{p["img"]}.png'); 
        for m in j['extensions']['VRM']['materialProperties']: 
            if 'Face' in m['name']: print('   MAT',m['name'],m['shader'],{k:np.round(v,3) for k,v in m['vectorProperties'].items() if k in('_Color','_ShadeColor','_RimColor','_OutlineColor')},{k:round(v,3) for k,v in m['floatProperties'].items() if k in('_ShadeShift','_ShadeToony','_OutlineWidth','_RimLightingMix','_RimFresnelPower','_LightColorAttenuation','_IndirectLightIntensity')})
