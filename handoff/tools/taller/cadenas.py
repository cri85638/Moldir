# cadenas.py archivo.vrm… : cuántos huesos tiene y cuántas cadenas lleva cada prenda que cuelga
import sys,json,struct,re,collections
for f in sys.argv[1:]:
    b=open(f,'rb').read(); n=struct.unpack('<I',b[12:16])[0]; j=json.loads(b[20:20+n]); s=max(len(k['joints']) for k in j['skins'])
    c=collections.defaultdict(lambda:[set(),0])
    for x in j['nodes']:
        m=re.match(r'(skirt|coat_skirt|apron|cape|sleeve\w*?)(\d+)_(\d+)$',x.get('name',''))
        if m: c[m[1]][0].add(m[2]); c[m[1]][1]=max(c[m[1]][1],int(m[3]))
    print(f.split('/')[-1],'huesos',s,{k:(len(v[0]),v[1]) for k,v in c.items()})
