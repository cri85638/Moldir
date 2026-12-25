import sys, numpy as np
sys.path.insert(0,'__S__/tools')
from head_measure import *
def zmap(f):
    d,F,B,mid,chin,crown,hb=head(f); H=crown-chin
    T=(F-np.array([0,chin,hb[2]]))/H
    xs=[0,.03,.06,.09,.12,.15,.18,.21,.24,.27,.30,.33,.36]; ys=[-.02,.0,.02,.05,.08,.12,.16,.2,.25,.3,.35,.42,.5,.6,.7,.8,.9]
    out=np.full((len(ys),len(xs)),np.nan)
    a,b,c=T[:,0,:2],T[:,1,:2],T[:,2,:2]
    den=(b[:,1]-c[:,1])*(a[:,0]-c[:,0])+(c[:,0]-b[:,0])*(a[:,1]-c[:,1]); den[den==0]=1e-12
    for j,y in enumerate(ys):
        for i,x in enumerate(xs):
            x0=x+1e-4
            u=((b[:,1]-c[:,1])*(x0-c[:,0])+(c[:,0]-b[:,0])*(y-c[:,1]))/den; v=((c[:,1]-a[:,1])*(x0-c[:,0])+(a[:,0]-c[:,0])*(y-c[:,1]))/den
            m=(u>=0)&(v>=0)&(u+v<=1)
            if m.any(): out[j,i]=(u[m]*T[m,0,2]+v[m]*T[m,1,2]+(1-u[m]-v[m])*T[m,2,2]).max()
    return xs,ys,out
if __name__=='__main__':
    for f in sys.argv[1:]:
        xs,ys,o=zmap(f); print('==',f); print('  y\\x  '+' '.join('%5.2f'%x for x in xs))
        for y,r in zip(ys,o): print(' %5.2f  '%y+' '.join('  .  ' if np.isnan(v) else '%5.3f'%v for v in r))
