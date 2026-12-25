import json, sys, re, numpy as np
D='__S__/dump/'
np.set_printoptions(precision=3, suppress=True, linewidth=200)
def load(f):
    d=json.load(open(D+f+'.json')); return d
def tri(d, rx):
    out=[]
    for t in d['tris']:
        n=t['name'].split('#')[1].split('|')[0]
        if re.search(rx,n):
            p=np.array(t['pos']); i=np.array(t['idx']).reshape(-1,3); out.append(p[i])
    return np.concatenate(out) if out else np.zeros((0,3,3))
def cut(T, n, c):
    s=T@n-c; res=[]
    for a,b in ((0,1),(1,2),(2,0)):
        m=(s[:,a]*s[:,b]<0); t=s[m,a]/(s[m,a]-s[m,b]); res.append(T[m,a]+(T[m,b]-T[m,a])*t[:,None])
    return np.concatenate(res)
def head(f):
    d=load(f); own=f.startswith(('old','new','our','z_'))
    F=tri(d, r'^face$' if own else r'Face_00_SKIN|robo_face|body_bake')
    B=tri(d, r'^face$' if own else r'Face_00_SKIN|HairBack|Body_00_SKIN|body_bake')
    hb=d['info']['bones']['head']; 
    B=B[(B[:,:,1].min(1)>hb[1]-0.05)&(abs(B[:,:,0]).max(1)<0.2)]
    crown=B[:,:,1].max()
    mid=cut(F,np.array([1.,0,0]),0.0005)
    # chin: lowest place of the front profile, ahead of the head bone
    front=mid[(mid[:,2]>hb[2]+0.03)&(mid[:,1]<hb[1]+0.06)]
    zf=front[:,2].max()
    chin=front[front[:,2]>zf-0.045][:,1].min()
    return d,F,B,mid,chin,crown,hb
if __name__=='__main__':
    for f in sys.argv[1:]:
        d,F,B,mid,chin,crown,hb=head(f); H=crown-chin; tall=d['info']['box']['hi'][1]-d['info']['box']['lo'][1]
        body_low=min(np.array(t['pos'])[:,1].min() for t in d['tris'])
        nz=lambda p:(p-np.array([0,chin,hb[2]]))/H
        print(f'== {f}: head {H:.3f} m, heads {(crown-body_low)/H:.2f}')
        print('   y      halfW  z@W    front  back')
        for y in [0.02,0.05,0.08,0.12,0.16,0.2,0.25,0.3,0.35,0.4,0.45,0.5,0.6,0.7,0.8,0.9]:
            p=nz(cut(B,np.array([0,1.,0]),chin+y*H)); q=nz(cut(F,np.array([0,1.,0]),chin+y*H))
            q=q if len(q) else p
            fr=p[abs(p[:,0])<0.02]; i=np.argmax(p[:,0]); jf=np.argmax(np.where(q[:,2]>-0.6,q[:,0],0))
            print('  %.2f   %.3f %.3f   %.3f  %.3f | face w %.3f at z %.3f'%(y,p[i,0],p[i,2],fr[:,2].max() if len(fr) else np.nan,p[:,2].min(), q[jf,0], q[jf,2]))
        for name,rx in (('white','^eye_white$|EyeWhite'),('iris','^iris$|EyeIris'),('lash','^lash$|FaceEyeline'),('mouth','^mouth$|FaceMouth'),('brow','^brow$|FaceBrow')):
            T=tri(d,rx).reshape(-1,3); 
            if not len(T): continue
            T=nz(T); T=T[T[:,0]>0.0]; print('  ',name,'x %.3f..%.3f y %.3f..%.3f z %.3f..%.3f'%(T[:,0].min(),T[:,0].max(),T[:,1].min(),T[:,1].max(),T[:,2].min(),T[:,2].max()))
