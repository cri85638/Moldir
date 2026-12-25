# Far contour of the turned face, beyond the chin, in head heights; and how sharply it bends.
import sys; sys.path.insert(0,'__S__/tools')
from head_measure import *
import numpy as np
def far(f,deg):
    d,F,B,mid,chin,crown,hb=head(f); own=f.startswith(('old','new','our','z_')) ; H=crown-chin
    T=tri(d,r'^face$') if own else F
    P=(T.reshape(-1,3)-np.array([0,chin,hb[2]]))/H; T=P.reshape(-1,3,3); a=np.radians(deg)
    u=T[:,:,0]*np.cos(a)-T[:,:,2]*np.sin(a); y=T[:,:,1]; out=[]
    ys=np.arange(.01,.72,.01)
    for Y in ys:
        s=y-Y; best=9
        for i,j in((0,1),(1,2),(2,0)):
            m=s[:,i]*s[:,j]<0; t=s[m,i]/(s[m,i]-s[m,j]); c=u[m,i]+(u[m,j]-u[m,i])*t
            if len(c): best=min(best,c.min())
        out.append(best)
    out=np.array(out); return ys,out[0]-out
if __name__=='__main__':
    for deg in (30,45,60):
        print('turned',deg,'  y:',' '.join('%5.2f'%y for y in (.02,.04,.06,.08,.11,.14,.17,.20,.24,.28,.32,.36,.42,.50,.60)))
        for f in sys.argv[1:]:
            ys,o=far(f,deg); g=lambda y:np.interp(y,ys,o)
            sm=np.convolve(o,np.ones(3)/3,'same'); k=np.abs(np.diff(np.degrees(np.arctan(np.diff(sm)/.01))))[2:-3]
            print('  %-12s    '%f+' '.join('%5.3f'%g(y) for y in (.02,.04,.06,.08,.11,.14,.17,.20,.24,.28,.32,.36,.42,.50,.60)),'| bends deg:',' '.join('%.0f@%.2f'%(k[i],ys[i+3]) for i in np.argsort(-k)[:4]))
