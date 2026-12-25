# corte.py a.vrm b.vrm ... : secciones finas del torso en % suelo-cuello, z desde la cadera. Horizontal a cada altura (z delante/detras por x) y vertical por x
import sys,numpy as np; sys.path.insert(0,'__S__/tools'); from axila import load,cut
def get(f):
    P,T,W,hb=load(f); lo=P[T.ravel()][:,1].min(); N=hb['neck'][1]-lo
    keep=W[T,0].max(1)<.35
    return (P-[0,lo,hb['hips'][2]])/N*100,T[keep],W
def prof(q,T,W,ax,at,along,out,vals,sgn,tol=.18):
    c=cut(q,T,W,ax,at); r=[]
    for v in vals:
        k=np.abs(c[:,along]-v)<tol; r.append('%5.1f'%(sgn*(sgn*c[k,out]).max()) if k.any() else '  .  ')
    return ' '.join(r)
if __name__=='__main__':
    M={f.split('/')[-1][:9]:get(f) for f in sys.argv[1:]}
    ys=np.arange(98,83,-1.); xs=np.arange(0,9.5,.5)
    print('BUSTO vertical: z por altura',*['%4.0f '%y for y in ys])
    for x in (0.05,1,2,3,4,5,6,7): 
        for n,(q,T,W) in M.items(): print('x%.0f'%x,n.ljust(10),prof(q,T,W,0,x,1,2,ys,1))
    print('BUSTO horizontal: z por x',*['%4.1f '%x for x in xs])
    for y in (93,92,91,90,89,88,87,86,85):
        for n,(q,T,W) in M.items(): print('y%d'%y,n.ljust(10),prof(q,T,W,1,y,0,2,xs,1))
    print('SILUETA de frente: x maximo por altura',*['%4.0f '%y for y in range(94,82,-1)])
    for n,(q,T,W) in M.items(): print(n.ljust(10),' '.join('%5.1f'%(lambda c:c[(c[:,2]>1)][:,0].max())(cut(q,T,W,1,float(y))) for y in range(94,82,-1)))
    print('GLUTEO: z detras por x',*['%4.1f '%x for x in xs[:20]])
    for y in range(76,55,-1):
        for n,(q,T,W) in M.items(): print('y%d'%y,n.ljust(10),prof(q,T,W,1,y+.01,0,2,xs,-1))
    print('PELVIS: z delante por x',*['%4.1f '%x for x in xs[:20]])
    for y in range(78,55,-1):
        for n,(q,T,W) in M.items(): print('y%d'%y,n.ljust(10),prof(q,T,W,1,y+.01,0,2,xs,1))
