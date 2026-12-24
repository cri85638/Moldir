# pielvroid.py  Colores de la piel del cuerpo en modelos CC0 de VRoid por zonas: razon con el tono mas comun. SOLO NUMEROS, no guarda ni abre imagenes.
import sys, io, json, struct, numpy as np; sys.path.insert(0,'__S__/tools'); from cuerpos import load; from PIL import Image
V='__S__/vrm-samples/vroid/beta/'
def tex(path):
    b=open(path,'rb').read(); n,=struct.unpack_from('<I',b,12); j=json.loads(b[20:20+n]); B=b[20+n+8:]; out={}
    for m in j['materials']:
        if 'Body_00_SKIN' in m['name']:
            t=m['pbrMetallicRoughness'].get('baseColorTexture'); 
            if t: v=j['bufferViews'][j['images'][j['textures'][t['index']]['source']]['bufferView']]; im=Image.open(io.BytesIO(B[v.get('byteOffset',0):v.get('byteOffset',0)+v['byteLength']])).convert('RGBA'); out[m['name']]=np.asarray(im).astype(float)/255
    ext=[(m['name'],{k:m['textureProperties'].get(k) for k in ('_MainTex','_ShadeTexture')},m['vectorProperties'].get('_Color'),m['vectorProperties'].get('_ShadeColor')) for m in j['extensions']['VRM']['materialProperties'] if 'Body_00_SKIN' in m['name']]
    return out,ext
def sample(T,uv,r=2):
    h,w=T.shape[:2]; x=(uv[:,0]%1*w).astype(int); y=(uv[:,1]%1*h).astype(int); o=0
    for dx in range(-r,r+1):
        for dy in range(-r,r+1): o=o+T[np.clip(y+dy,0,h-1),np.clip(x+dx,0,w-1)]
    return o/(2*r+1)**2
if __name__=='__main__':
    for f in sys.argv[1:] or ['HairSample_Female','HairSample_Male']:
        d=load(V+f+'.vrm'); T,ext=tex(V+f+'.vrm'); print(f,'texturas',{k:v.shape for k,v in T.items()},ext); t=list(T.values())[0]
        c=sample(t,d['uv']); P=d['pos']; lo=P[:,1].min(); N=d['bones']['neck'][1]-lo; Q=(P-[0,lo,0])/N; a=c[:,3]; base=np.median(c[a>.9][:,:3],0); R=c[:,:3]/base; print(' tono base',(255*base).round(),'alfa min',a.min().round(2))
        B={k:(v-[0,lo,0])/N for k,v in d['bones'].items()}; sh,el,wr=[abs(B['left'+k][0]) for k in ('UpperArm','LowerArm','Hand')]; x=np.abs(Q[:,0]); arm=x>sh+.02
        n=np.zeros_like(P); 
        for t3 in d['tri']: k=np.cross(P[t3[1]]-P[t3[0]],P[t3[2]]-P[t3[0]]); n[t3]+=k
        n/=np.linalg.norm(n,axis=1)[:,None]+1e-12
        def show(name,m): 
            if m.sum(): print(f'  {name:26s} n{m.sum():4d} media {R[m].mean(0).round(3)}  min {R[m].min(0).round(2)} max {R[m].max(0).round(2)}')
        for i,(p,q) in enumerate([(0,.03),(.03,.06),(.06,.12),(.12,.2),(.2,.3),(.3,.34),(.34,.40),(.40,.46),(.46,.52),(.52,.58),(.58,.64),(.64,.70),(.70,.76),(.76,.82),(.82,.88),(.88,.94),(.94,1.0)]):
            m=(Q[:,1]>=p)&(Q[:,1]<q)&~arm; show(f'y {p:.2f}-{q:.2f} delante',m&(n[:,2]>.5)); show(f'y {p:.2f}-{q:.2f} detras',m&(n[:,2]<-.5)); show(f'y {p:.2f}-{q:.2f} lado dentro',m&(abs(n[:,2])<=.5)&(n[:,0]*Q[:,0]<0)); show(f'y {p:.2f}-{q:.2f} lado fuera',m&(abs(n[:,2])<=.5)&(n[:,0]*Q[:,0]>0))
        s=(x-sh)/(wr-sh); 
        for p,q in [(.05,.2),(.2,.35),(.35,.45),(.45,.55),(.55,.7),(.7,.85),(.85,1),(1,1.1),(1.1,1.2),(1.2,1.3),(1.3,1.4),(1.4,1.6)]:
            m=arm&(s>=p)&(s<q); show(f'brazo {p:.2f}-{q:.2f} arriba',m&(n[:,1]>.5)); show(f'brazo {p:.2f}-{q:.2f} abajo',m&(n[:,1]<-.5)); show(f'brazo {p:.2f}-{q:.2f} atras',m&(n[:,2]<-.6))
