import sys; sys.path.insert(0,'__S__/tools')
from prof2 import *
names=sys.argv[1:]
Ts={}
for n in names:
    T=get(n); Ts[n]=T-np.array([0,0,ankle(T)])
print('torso, z over the ankle: front(x=0) front(.035) front(.055) | back(x=0) back(.045) | halfwidth(arms off)')
for y in [.46,.48,.50,.52,.54,.56,.58,.60,.62,.64,.66,.68,.70,.72,.74,.76,.78,.80,.82,.835,.85,.865]:
    r=['%.3f'%y]
    for n in names:
        g=segs(Ts[n],np.array([0,1.,0]),y+1e-5)
        def z(x):
            v=[]
            for a,b in g:
                if (a[0]-x)*(b[0]-x)<=0 and a[0]!=b[0]: v.append(a[2]+(b[2]-a[2])*(x-a[0])/(b[0]-a[0]))
            return (max(v),min(v)) if v else (np.nan,np.nan)
        a0,a1,a2=z(.0007),z(.035),z(.055); b=z(.045)
        # halfwidth: walk from the middle outwards until a gap
        xs=np.arange(.002,.16,.002); w=next((x for x in xs if np.isnan(z(x)[0])),.16)
        r.append('%6.3f %6.3f %6.3f |%6.3f %6.3f |%5.3f'%(a0[0],a1[0],a2[0],a0[1],b[1],w))
    print('   '.join(r))
