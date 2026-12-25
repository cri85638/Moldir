# Axila de un VRM en cruz: contorno inferior, seccion del hoyo y pesos del brazo. Unidades: alto del cuerpo.
import sys,json,struct,numpy as np
def load(path):
    b=open(path,'rb').read(); n,=struct.unpack_from('<I',b,12); j=json.loads(b[20:20+n]); B=b[20+n+8:]
    def acc(i):
        a=j['accessors'][i]; v=j['bufferViews'][a['bufferView']]; dt={5126:'<f4',5125:'<u4',5123:'<u2',5121:'u1'}[a['componentType']]; c={'SCALAR':1,'VEC2':2,'VEC3':3,'VEC4':4,'MAT4':16}[a['type']]
        off=v.get('byteOffset',0)+a.get('byteOffset',0); st=v.get('byteStride') or np.dtype(dt).itemsize*c
        return np.stack([np.frombuffer(B,dt,c,off+k*st) for k in range(a['count'])]) if st!=np.dtype(dt).itemsize*c else np.frombuffer(B,dt,a['count']*c,off).reshape(-1,c)
    par={c:i for i,nd in enumerate(j['nodes']) for c in nd.get('children',[])}
    def world(i):
        p=np.zeros(3)
        while i is not None: p=p+np.array(j['nodes'][i].get('translation',[0,0,0])); i=par.get(i)
        return p
    old='VRM' in j['extensions']; flip=np.array([-1,1,-1.]) if old else np.ones(3)
    hb={h['bone']:h['node'] for h in j['extensions']['VRM']['humanoid']['humanBones']} if old else {k:h['node'] for k,h in j['extensions']['VRMC_vrm']['humanoid']['humanBones'].items()}
    P=[];T=[];W=[];o=0
    for nd in j['nodes']:
        if 'mesh' not in nd or 'skin' not in nd: continue
        joints=j['skins'][nd['skin']]['joints']; done={}
        for p in j['meshes'][nd['mesh']]['primitives']:
            m=j['materials'][p['material']]['name']
            if old and 'Body' not in m: continue
            a=p['attributes']; k=a['POSITION']
            if k not in done:
                pos=acc(k).astype(float)*flip; jo=acc(a['JOINTS_0']).astype(int); we=acc(a['WEIGHTS_0']).astype(float); w=np.zeros((len(pos),3))
                for c,names in enumerate([('leftUpperArm',),('leftShoulder',)]):
                    ids=[joints.index(hb[x]) for x in names if x in hb and hb[x] in joints]; w[:,c]=(we*np.isin(jo,ids)).sum(1)
                done[k]=o; P.append(pos); W.append(w); o+=len(pos)
            T.append(acc(p['indices']).reshape(-1,3).astype(int)+done[k])
    return np.concatenate(P),np.concatenate(T),np.concatenate(W),{k:world(i)*flip for k,i in hb.items()}
def cut(P,T,W,ax,at):
    t=P[T]; d=t[:,:,ax]-at; out=[]
    for a,b in((0,1),(1,2),(2,0)):
        k=np.where((d[:,a]>0)!=(d[:,b]>0))[0]; s=(d[k,a]/(d[k,a]-d[k,b]))[:,None]
        out.append(np.hstack([t[k,a]*(1-s)+t[k,b]*s, W[T[k,a]]*(1-s)+W[T[k,b]]*s]))
    return np.concatenate(out)
if __name__=='__main__':
    for f in sys.argv[1:]:
        P,T,W,hb=load(f); H=P[:,1].max()-P[:,1].min()  # cuerpo sin cabeza segun el modelo
        s=hb['leftUpperArm']; L=np.linalg.norm(hb['leftLowerArm']-s); print('==',f.split('/')[-1],'brazo superior',round(L,3),'hombro',s.round(3))
        # todo en largos de brazo superior desde la articulacion
        for dx in np.arange(-.5,.9,.1):
            c=cut(P,T,W,0,s[0]+dx*L); c=c[(c[:,1]>s[1]-1.1*L)]; q=(c[:,:3]-s)/L
            low=[]
            for z in (-.35,-.25,-.15,-.05,.05,.15,.25,.35):  # parte baja del brazo / techo de la axila por profundidad
                k=np.abs(q[:,2]-z)<.05; low.append(f'{q[k,1].min():+.2f}' if k.any() else '  .  ')
            top=q[:,1].argmax(); b=q[:,1].argmin()
            print(f'x{dx:+.1f} alto {q[top,1]:+.2f} fondo',*low,f'z[{q[:,2].min():+.2f},{q[:,2].max():+.2f}] peso arriba {c[top,3]:.2f}+{c[top,4]:.2f} abajo {c[b,3]:.2f}+{c[b,4]:.2f} delante {c[q[:,2].argmax(),3]:.2f} detras {c[q[:,2].argmin(),3]:.2f}')
