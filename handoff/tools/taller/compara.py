# compara.py a.vrm b.vrm : IGUALES si las imágenes son idénticas y ningún número cambia más de una milmillonésima
import sys, json, struct
def read(p):
    d=open(p,'rb').read(); n=struct.unpack('<I',d[12:16])[0]; j=json.loads(d[20:20+n]); o=20+n; m=struct.unpack('<I',d[o:o+4])[0]; return j,d[o+8:o+8+m]
(a,A),(b,B)=read(sys.argv[1]),read(sys.argv[2]); most=0.0; bad=[]
view=lambda j,buf,i:(lambda v:buf[v.get('byteOffset',0):v.get('byteOffset',0)+v['byteLength']])(j['bufferViews'][i])
def walk(x,y,at=''):
    global most
    if isinstance(x,dict) and isinstance(y,dict):
        for k in set(x)|set(y): walk(x.get(k),y.get(k),f'{at}/{k}')
    elif isinstance(x,list) and isinstance(y,list) and len(x)==len(y):
        for i,(s,t) in enumerate(zip(x,y)): walk(s,t,f'{at}/{i}')
    elif isinstance(x,float) and isinstance(y,(int,float)) or isinstance(y,float) and isinstance(x,int): most=max(most,abs(x-y))
    elif x!=y: bad.append(at)
# Un archivo con un número escrito más largo mueve los bytes que van detrás: eso no cuenta.
same=lambda j:{k:([{q:w for q,w in v.items() if q!='byteOffset'} for v in x] if k=='bufferViews' else x) for k,x in j.items() if k!='buffers'}
walk(same(a),same(b)); number={c['bufferView'] for c in a['accessors'] if 'bufferView' in c and c['componentType']==5126}
for i in range(min(len(a['bufferViews']),len(b['bufferViews']))):
    x,y=view(a,A,i),view(b,B,i)
    if x==y: continue
    if i in number and len(x)==len(y):
        n=len(x)//4; most=max(most,max(abs(s-t) for s,t in zip(struct.unpack(f'<{n}f',x[:4*n]),struct.unpack(f'<{n}f',y[:4*n]))))
    else: bad.append(f'vista {i}')
print('IGUALES' if not bad and most<1e-9 else 'DISTINTOS', f'mayor diferencia {most:.1e}', ' '.join(bad[:8]))
