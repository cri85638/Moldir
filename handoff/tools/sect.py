# sect.py DIR name...  Limb sections in four directions from the straight joint line, x1000 of the height.
import sys; sys.argv,names=sys.argv[:2],sys.argv[2:]
exec(open('__S__/tools/anat.py').read().split('for n in sys.argv[2:]')[0])
for n in names:
    T,J=ref(n) if n.startswith('mh') else own(n); print('==',n)
    for lab,a,b in(('shin','ankle','knee'),('thigh','knee','hip')):
        for t in ((0,.05,.1,.2,.3,.4,.5,.6,.7,.8,.9,1) if lab=='shin' else (.1,.2,.3,.4,.5,.6,.7,.8,.9)):
            c=J[a]+(J[b]-J[a])*t; p=cut(T,np.array([0,1.,0]),c[1]); p=p[(p[:,0]>0)&(abs(p[:,0]-c[0])<.11)]
            zb=p[p[:,2].argmin()]; zf=p[p[:,2].argmax()]; xo=p[p[:,0].argmax()]; xi=p[p[:,0].argmin()]
            # corners at 45 degrees too: support distance
            d=(p-c)[:,[0,2]]*1000; q=2**-.5; sup=lambda x,z:(d@np.array([x,z])).max()
            print('  %s %.2f in %5.1f out %5.1f front %5.1f back %5.1f | fi %5.1f fo %5.1f bi %5.1f bo %5.1f'%(lab,t,sup(-1,0),sup(1,0),sup(0,1),sup(0,-1),sup(-q,q),sup(q,q),sup(-q,-q),sup(q,-q)))
    for lab,a,b in(('uparm','shoulder','elbow'),('forearm','elbow','wrist')):
        ax=(J[b]-J[a]); ax/=np.linalg.norm(ax); up=np.array([-ax[1],ax[0],0]); up/=np.linalg.norm(up); fr=np.cross(ax,up); fr*=np.sign(fr[2])
        for t in (.1,.2,.3,.4,.5,.6,.7,.8,.9,1) if lab=='uparm' else (.05,.1,.2,.3,.4,.5,.6,.7,.8,.9,1):
            c=J[a]+(J[b]-J[a])*t; p=cut(T,ax,c@ax); e=p-c; e=e[np.linalg.norm(e,axis=1)<.055]*1000; d=np.stack([e@up,e@fr],1); q=2**-.5; sup=lambda x,z:(d@np.array([x,z])).max()
            print('  %s %.2f up %5.1f down %5.1f front %5.1f back %5.1f | uf %5.1f ub %5.1f df %5.1f db %5.1f'%(lab,t,sup(1,0),sup(-1,0),sup(0,1),sup(0,-1),sup(q,q),sup(q,-q),sup(-q,q),sup(-q,-q)))
