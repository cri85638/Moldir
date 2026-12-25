# Lo mismo que cono.rs en la mujer adulta de MakeHuman (CC0). Solo numeros.
import sys,os; sys.path.insert(0,os.path.dirname(__file__)); import io,contextlib
with contextlib.redirect_stdout(io.StringIO()): import mh_busto as B
import numpy as np
def col(T,x,ys):
    P=B.prof; return P(T,x,ys)
def row(T,y,xs): U=T[:,:,[1,0,2]]; return B.prof(U,y,xs)
flat=B.body(0.,.5)
def full(d,s): d=np.nan_to_num(d); h=d.max(); w=lambda k:(d>k*h).sum()*s; b=w(.08); return h,b,np.maximum(d,0).sum()*s/(h*b),w(.5)/b
for cup in (.5,.65,.8,.9):
  for firm in (.75,1.):
    T=B.body(cup,firm); v=T.reshape(-1,3); k=v[(v[:,0]>30)&(v[:,0]<170)&(v[:,1]>1130)&(v[:,1]<1330)]; a=k[k[:,2].argmax()]
    ys=np.arange(1050,1400,5.); xs=np.arange(2,190,5.)
    V=full(col(T,a[0],ys)-col(flat,a[0],ys),5.); H=full(row(T,a[1],xs)-np.maximum(row(flat,a[1],xs),0),5.)
    print(f'copa {cup} firmeza {firm} apice {a[0]:.0f},{a[1]:.0f} sale {V[0]:.0f} | vertical base {V[1]:.0f} relleno {V[2]:.2f} medio {V[3]:.2f} | horizontal base {H[1]:.0f} relleno {H[2]:.2f} medio {H[3]:.2f}')
