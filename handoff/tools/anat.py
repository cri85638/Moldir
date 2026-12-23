# anat.py DIR name...   Our bare bodies (OBJ=1 lab run) beside adult anatomical ones (MakeHuman, CC0):
# joints, legs, arms and torso as shares of the height. Reference names: mhF mhF_big mhM mhM_max
import sys, numpy as np
sys.path.insert(0,'__S__/tools')
D=sys.argv[1]
def ref(k):
    import mh
    kind=mh.KINDS[k]; V=mh.V0.copy(); g=kind[0]; mus=kind[1] if len(kind)>1 else 'averagemuscle'
    mh.tg(V,f'macrodetails/caucasian-{g}-young'); mh.tg(V,f'macrodetails/universal-{g}-young-{mus}-averageweight')
    for n,w in (kind[3] if len(kind)>3 else ()): mh.tg(V,n,w)
    T=V[mh.F0]; lo=T[:,:,1].min(); H=T[:,:,1].max()-lo
    J={}; name=None; ids={}
    for l in open(mh.R+'3dobjs/base.obj'):
        p=l.split()
        if not p: continue
        if p[0]=='g': name=p[1]
        elif p[0]=='f' and name.startswith('joint-l-') or p[0]=='f' and name in('joint-head','joint-neck','joint-pelvis','joint-spine-1','joint-spine-2','joint-spine-3','joint-spine-4'): ids.setdefault(name,set()).update(int(x.split('/')[0])-1 for x in p[1:])
    for n,i in ids.items(): J[n]=(V[sorted(i)].mean(0)-[0,lo,0])/H
    j=lambda n:J['joint-l-'+n]
    return (T-[0,lo,0])/H, dict(shoulder=j('shoulder'),elbow=j('elbow'),wrist=j('hand'),tip=j('finger-3-4'),hip=j('upper-leg'),knee=j('knee'),ankle=j('ankle'),neck=J.get('joint-neck',J['joint-head']),head=J['joint-head'])
def own(n):
    V=[];F=[];B={};H=1
    for l in open(f'{D}/{n}.obj'):
        p=l.split()
        if p[0]=='#j': B[p[1]]=np.array([float(x) for x in p[2:]])
        elif p[0]=='#height': H=float(p[1])
        elif p[0]=='v': V.append([float(x) for x in p[1:]])
        elif p[0]=='f': F.append([int(x)-1 for x in p[1:]])
    V=np.array(V)/H; b=lambda k:B[k]/H
    return V[np.array(F)], dict(shoulder=b('leftUpperArm'),elbow=b('leftLowerArm'),wrist=b('leftHand'),tip=V[V[:,0].argmax()],hip=b('leftUpperLeg'),knee=b('leftLowerLeg'),ankle=b('leftFoot'),neck=b('neck'),head=b('head'))
def cut(T,n,c):
    s=T@n-c; m=(s.min(1)<0)&(s.max(1)>=0); T=T[m]; s=s[m]; o=[]
    for a,b in((0,1),(1,2),(2,0)):
        q=s[:,a]*s[:,b]<0; k=(s[q,a]/(s[q,a]-s[q,b]))[:,None]; o.append(T[q,a]+(T[q,b]-T[q,a])*k)
    return np.concatenate(o) if o else np.zeros((0,3))
def show(n):
    T,J=ref(n) if n.startswith('mh') else own(n)
    L=lambda a,b:np.linalg.norm(J[a]-J[b])
    print('==',n,'joints y:',{k:round(float(p[1]),3) for k,p in J.items()})
    print('   upper arm %.3f forearm %.3f hand %.3f  thigh %.3f shin %.3f  shoulder x %.3f hip x %.3f  z sh %.3f hip %.3f knee %.3f ankle %.3f'%(L('shoulder','elbow'),L('elbow','wrist'),L('wrist','tip'),L('hip','knee'),L('knee','ankle'),J['shoulder'][0],J['hip'][0],J['shoulder'][2],J['hip'][2],J['knee'][2],J['ankle'][2]))
    z0=J['hip'][2]; r=[]
    for lab,a,b,ts in(('shin','ankle','knee',(0,.1,.2,.35,.5,.6,.7,.8,.9,1)),('thigh','knee','hip',(.08,.2,.35,.5,.65,.8))):
        print('  '+lab,' t: x in..out  z back..front (joint-centred x; z from hip)')
        for t in ts:
            c=J[a]+(J[b]-J[a])*t; p=cut(T,np.array([0,1.,0]),c[1]); p=p[(p[:,0]>0)&(abs(p[:,0]-c[0])<.11)]
            print('   %.2f  y%.3f  x %.3f..%.3f (w %.3f)  z %.3f..%.3f (d %.3f)'%(t,c[1],p[:,0].min(),p[:,0].max(),np.ptp(p[:,0]),p[:,2].min()-z0,p[:,2].max()-z0,np.ptp(p[:,2])))
    for lab,a,b,ts in(('upper arm','shoulder','elbow',(.0,.2,.35,.5,.65,.8,.92)),('forearm','elbow','wrist',(0,.1,.2,.35,.5,.7,.85,1))):
        ax=(J[b]-J[a]); ax/=np.linalg.norm(ax); up=np.array([-ax[1],ax[0],0]); up/=np.linalg.norm(up)
        fr=np.cross(ax,up); fr*=np.sign(fr[2]); s=''
        for t in ts:
            c=J[a]+(J[b]-J[a])*t; p=cut(T,ax,c@ax); d=p-c; q=d[np.linalg.norm(d,axis=1)<.055]
            if not len(q): continue
            s+=' %.2f:%.3fx%.3f(up%+.3f fr%+.3f)'%(t,np.ptp(q@up),np.ptp(q@fr),((q@up).max()+(q@up).min())/2,((q@fr).max()+(q@fr).min())/2)
        print('  '+lab+s)
    print('  torso  y: halfw front..back | front z at x=.02 .035 .05')
    for y in np.arange(.44,.86,.02):
        p=cut(T,np.array([0,1.,0]),y); lim=.115 if y<.8 else .14; q=p[abs(p[:,0])<lim]
        if len(q)==0: continue
        f=lambda x:(lambda s:'%.3f'%(s.max()-z0) if len(s) else ' -  ')(q[abs(abs(q[:,0])-x)<.005][:,2])
        print('   %.2f  %.3f  %.3f..%.3f | %s %s %s'%(y,q[:,0].max(),q[:,2].max()-z0,q[:,2].min()-z0,f(.02),f(.035),f(.05)))
for n in sys.argv[2:]: show(n)
