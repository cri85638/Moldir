import json, sys, re, numpy as np
sys.path.insert(0,'__S__/tools')
from head_measure import *
def body(f):
    d,F,B,mid,chin,crown,hb=head(f); own=f.startswith(('old','new','man'))
    T=tri(d, r'^body$' if own else r'Body_00_SKIN')
    low=min(np.array(t['pos'])[:,1].min() for t in d['tris']); H=crown-low
    b=d['info']['bones']; print('==',f,'H %.3f'%H,'chin %.3f'%((chin-low)/H), 'bones y/H:',{k:round((v[1]-low)/H,3) for k,v in b.items() if v}, 'shoulder joint x %.3f arm %.3f'%(b['leftUpperArm'][0]/H, np.linalg.norm(np.array(b['leftHand'])-b['leftUpperArm'])/H))
    for y in [.05,.1,.15,.2,.25,.3,.35,.4,.45,.47,.49,.51,.53,.55,.57,.59,.61,.63,.65,.67,.69,.71,.73,.75,.77,.79,.81,.82,.83,.84,.85]:
        p=cut(T,np.array([0,1.,0]),low+y*H)/H
        if not len(p): continue
        zc=b['hips'][2]/H
        if y<.47:
            q=p[(p[:,0]>0)&(p[:,0]<.12)]; print('  %.2f leg x %.3f..%.3f z %.3f..%.3f'%(y,q[:,0].min(),q[:,0].max(),q[:,2].min()-zc,q[:,2].max()-zc) if len(q) else '')
        else:
            q=p[abs(p[:,0])<.115]; 
            z=lambda x:q[abs(abs(q[:,0])-x)<.004][:,2]
            s=' '.join('%.3f'%(z(x).max()-zc) if len(z(x)) else ' .   ' for x in (0,.02,.035,.05,.065))
            print('  %.2f halfW %.3f  front@x0,.02,.035,.05,.065: %s  back %.3f'%(y,q[:,0].max(),s,q[:,2].min()-zc))
for f in sys.argv[1:]: body(f)
