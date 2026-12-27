import json,struct,sys,hashlib
def rd(f):
    b=open(f,'rb').read(); n=struct.unpack('<I',b[12:16])[0]; j=json.loads(b[20:20+n]); return j,b[28+n:]
(a,A),(b,B)=rd(sys.argv[1]),rd(sys.argv[2])
def view(j,B,i): v=j['bufferViews'][i]; return B[v.get('byteOffset',0):v.get('byteOffset',0)+v['byteLength']]
def acc(j,B,i):
    x=j['accessors'][i]; return view(j,B,x['bufferView']) if 'bufferView' in x else b''
for k in a:
    if k in('accessors','bufferViews','buffers'): continue
    if a[k]!=b[k]:
        if isinstance(a[k],list) and len(a[k])==len(b[k]): print(k,'distintos en',[i for i in range(len(a[k])) if a[k][i]!=b[k][i]][:8])
        else: print(k,'distinto',str(a[k])[:200],'|',str(b[k])[:200])
for i,(x,y) in enumerate(zip(a['meshes'],b['meshes'])):
    for s in x['primitives'][0]['attributes']:
        p,q=acc(a,A,x['primitives'][0]['attributes'][s]),acc(b,B,y['primitives'][0]['attributes'][s])
        if p!=q:
            d=''
            if s in('POSITION','NORMAL','TEXCOORD_0') and len(p)==len(q):
                P=struct.unpack('<%df'%(len(p)//4),p); Q=struct.unpack('<%df'%(len(q)//4),q); m=max(abs(u-v) for u,v in zip(P,Q)); d='hasta %g en %d de %d'%(m,sum(u!=v for u,v in zip(P,Q)),len(P))
            print('malla',i,x['name'],s,len(p),len(q),d)
for i,(x,y) in enumerate(zip(a['images'],b['images'])):
    if view(a,A,x['bufferView'])!=view(b,B,y['bufferView']): print('imagen',i,x['name'])
for i,(x,y) in enumerate(zip(a['materials'],b['materials'])):
    if x!=y: print('material',i,x['name'],[k for k in x['extensions']['VRMC_materials_mtoon'] if x['extensions']['VRMC_materials_mtoon'][k]!=y['extensions']['VRMC_materials_mtoon'].get(k)])
