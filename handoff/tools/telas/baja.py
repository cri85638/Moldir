# baja.py nombre…: baja de Poly Haven (CC0) color, normales, alturas y brillo de cada tela a 1K
import json, sys, urllib.request, os, concurrent.futures as cf
UA={'User-Agent':'texture-fetch/1.0'}
def get(u): return urllib.request.urlopen(urllib.request.Request(u,headers=UA),timeout=40).read()
def one(n):
    d=json.loads(get(f'https://api.polyhaven.com/files/{n}')); os.makedirs(f'ph/{n}',exist_ok=True)
    for k,f in (('Diffuse','jpg'),('nor_gl','png'),('Displacement','png'),('Rough','jpg'),('AO','jpg'),('anisotropy_strength','jpg')):
        if k in d:
            r='2k' if k in('nor_gl','Diffuse','Displacement') else '1k'; e=d[k][r].get(f) or d[k][r]['jpg']; p=f'ph/{n}/{k}.'+e['url'].rsplit('.',1)[1]
            if not os.path.exists(p): open(p,'wb').write(get(e['url']))
    return n
with cf.ThreadPoolExecutor(6) as ex:
    for n in ex.map(one,sys.argv[1:]): print(n,flush=True)
