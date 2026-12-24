import sys,json,struct,glob
for f in sorted(glob.glob('vrm-samples/**/*.vrm',recursive=True)):
    b=open(f,'rb').read(); n,=struct.unpack_from('<I',b,12); j=json.loads(b[20:20+n]); e=j['extensions']
    m=(e.get('VRM') or e.get('VRMC_vrm'))['meta']
    acc=j['accessors']; body=0; bt=0
    for me in j['meshes']:
        for p in me['primitives']:
            if 'Body' in j['materials'][p['material']]['name']: bt+=acc[p['indices']]['count']//3
    print(f[12:].ljust(62), 'lic:',m.get('licenseName') or m.get('licenseUrl'),'| autor:',m.get('author') or m.get('authors'),'| otros:',(m.get('otherLicenseUrl') or m.get('otherPermissionUrl') or '')[:60],'| redistrib/mod:',m.get('allowRedistribution'),m.get('modification'),'| tris piel cuerpo',bt)
