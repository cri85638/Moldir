# muelles de los VRM de referencia: rigidez, freno, gravedad y radio por cadena
import struct, json, glob, os
for f in sorted(glob.glob('__S__/vrm-samples/**/*.vrm',recursive=True)):
    b=open(f,'rb').read()
    if b[:4]!=b'glTF': print(os.path.basename(f),'no es glb (LFS?)'); continue
    n=struct.unpack('<I',b[12:16])[0]; j=json.loads(b[20:20+n]); e=j.get('extensions',{}); print('==',os.path.basename(f), 'VRM' if 'VRM' in e else list(e))
    N=j['nodes']
    if 'VRM' in e:
        for g in e['VRM'].get('secondaryAnimation',{}).get('boneGroups',[]):
            names=[N[i].get('name','?') for i in g['bones']]
            if any('ust' in x for x in names) or 'ust' in g.get('comment','') : print('  BUSTO',g.get('comment'),dict((k,round(g[k],3) if isinstance(g[k],float) else g[k]) for k in ('stiffiness','gravityPower','dragForce','hitRadius')),names[:4])
        bs=[g for g in e['VRM'].get('secondaryAnimation',{}).get('boneGroups',[])]; print('  grupos',len(bs),'rigidez',sorted(set(round(g['stiffiness'],2) for g in bs)),'freno',sorted(set(round(g['dragForce'],2) for g in bs)),'grav',sorted(set(round(g['gravityPower'],2) for g in bs)))
        for i,x in enumerate(N):
            if 'Bust' in x.get('name',''): print('   hueso',x['name'],[round(v,4) for v in x.get('translation',[])])
    elif 'VRMC_springBone' in e:
        for s in e['VRMC_springBone'].get('springs',[]):
            names=[N[q['node']].get('name','?') for q in s['joints']]
            if any('ust' in x for x in names+[s.get('name','')]): print('  BUSTO',s.get('name'),[(q.get('stiffness'),q.get('dragForce'),q.get('gravityPower'),q.get('hitRadius')) for q in s['joints']],names)
