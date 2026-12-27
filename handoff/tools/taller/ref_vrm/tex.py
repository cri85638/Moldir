import sys,json,struct,io; from PIL import Image
for f in sys.argv[1:]:
    b=open(f,'rb').read(); n,=struct.unpack_from('<I',b,12); j=json.loads(b[20:20+n]); o=28+n; nm=f.split('/')[-1][:-4]
    for i,m in enumerate(j['materials']):
        t=m.get('pbrMetallicRoughness',{}).get('baseColorTexture'); 
        if not t: continue
        s=j['textures'][t['index']]['source']; im=j['images'][s]; v=j['bufferViews'][im['bufferView']]; q=v.get('byteOffset',0); I=Image.open(io.BytesIO(b[o+q:o+q+v['byteLength']])); 
        print(nm,i,m['name'],I.size,I.mode,'img',s); I.convert('RGBA').save(f't_{nm}_{s}.png')
    for me in j['meshes']:
        for p in me['primitives']: print('   ',me.get('name'),j['materials'][p['material']]['name'],'tris',j['accessors'][p['indices']]['count']//3)
