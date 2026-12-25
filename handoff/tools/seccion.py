# seccion.py modelo.vrm x=4.7|y=90 ...  corte del cuerpo en % suelo-cuello: contorno delante o detras ordenado
import sys,numpy as np; sys.path.insert(0,'__S__/tools'); from axila import load,cut
P,T,W,hb=load(sys.argv[1]); lo=P[T.ravel()][:,1].min(); N=hb['neck'][1]-lo; q=(P-[0,lo,hb['hips'][2]])/N*100
for s in sys.argv[2:]:
    k,v=s.split('='); side=1
    if v[-1]=='d': side=-1; v=v[:-1]
    c=cut(q,T,W,'xyz'.index(k),float(v))[:,:3]
    if k=='x': c=c[(c[:,1]>55)&(c[:,1]<100)&(c[:,2]*side>-.5)]; o=c[np.argsort(-c[:,1])]; print(s,'y:z',' '.join('%.1f:%.2f'%(a[1],a[2]) for a in o))
    else: c=c[(c[:,0]>=-.01)&(c[:,0]<14)&(c[:,2]*side>-3)]; o=c[np.argsort(c[:,0])]; print(s,'x:z',' '.join('%.1f:%.2f'%(a[0],a[2]) for a in o))
