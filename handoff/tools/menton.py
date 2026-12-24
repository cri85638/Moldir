# menton.py dirA dirB nombres   medio ancho del contorno de la cara (de frente) por altura sobre la barbilla, en milesimas de cabeza: A, B y diferencia
import sys, json, struct, numpy as np
def load(f):
    b=open(f,'rb').read(); n=struct.unpack('<I',b[12:16])[0]; j=json.loads(b[20:20+n]); bin=b[28+n:]
    def acc(i):
        a=j['accessors'][i]; v=j['bufferViews'][a['bufferView']]; o=v.get('byteOffset',0)+a.get('byteOffset',0); t={5126:'<f4',5125:'<u4',5123:'<u2',5121:'u1'}[a['componentType']]; k={'VEC3':3,'VEC2':2,'SCALAR':1,'VEC4':4}[a['type']]
        return np.frombuffer(bin,t,a['count']*k,o).reshape(-1,k)
    for m in j['meshes']:
        if m['name']=='face': p=m['primitives'][0]; return acc(p['attributes']['POSITION']).astype(float), acc(p['indices']).reshape(-1,3)
    raise SystemExit('sin cara '+f)
def outline(f):
    P,T=load(f); top=P[:,1].max(); mid=P[abs(P[:,0])<.002]; zf=mid[:,2].max(); chin=mid[mid[:,2]>zf-0.045][:,1].min(); H=top-chin; Q=(P-[0,chin,0])/H; E=Q[T]; out=[]
    for y in Y:
        s=E[:,:,1]-y; r=[]
        for a,b in ((0,1),(1,2),(2,0)):
            m=(s[:,a]*s[:,b]<0); t=s[m,a]/(s[m,a]-s[m,b]); r.append(E[m,a]+(E[m,b]-E[m,a])*t[:,None])
        r=np.concatenate(r); r=r[r[:,2]>-0.42*0+(Q[:,2].max()-0.50)]; out.append(1000*r[:,0].max())
    return np.array(out)
Y=[.006,.012,.02,.03,.045,.06,.08,.10,.13,.16,.20]
if __name__=='__main__':
    A,B=sys.argv[1:3]; print('altura      '+''.join(f'{1000*y:6.0f}' for y in Y))
    for n in sys.argv[3].split(): a,b=outline(f'{A}/{n}.vrm'),outline(f'{B}/{n}.vrm'); print(f'{n:6s} antes '+''.join(f'{v:6.0f}' for v in a)); print('       ahora '+''.join(f'{v:6.0f}' for v in b)); print('       dif   '+''.join(f'{v:+6.0f}' for v in b-a))
