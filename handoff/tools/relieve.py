# relieve.py salida a.vrm b.vrm [y0 y1 xmax]: mapas de profundidad del torso delante y detras, y relieve fino (menos su version suave)
import sys,numpy as np; sys.path.insert(0,'__S__/tools'); from axila import load
from PIL import Image, ImageDraw
def smooth(a,s):
    m=~np.isnan(a); w=np.exp(-.5*(np.arange(-3*s,3*s+1)/s)**2); f=lambda x:np.apply_along_axis(lambda r:np.convolve(r,w,'same'),0,np.apply_along_axis(lambda r:np.convolve(r,w,'same'),1,x))
    return np.where(m,f(np.where(m,a,0))/np.maximum(f(m.astype(float)),1e-9),np.nan)
def maps(f,y0,y1,xm,R=8):
    P,T,W,hb=load(f); lo=P[T.ravel()][:,1].min(); N=hb['neck'][1]-lo; q=(P-[0,lo,hb['hips'][2]])/N*100
    w,h=int(xm*R),int((y1-y0)*R); F=np.full((h,w),-1e9); B=np.full((h,w),1e9)
    # sin brazos: solo triangulos con peso de brazo < .5
    for t in T:
        p=q[t]; x=p[:,0]*R; y=(p[:,1]-y0)*R
        if x.max()<0 or x.min()>w or y.max()<0 or y.min()>h: continue
        a=(x[1]-x[0])*(y[2]-y[0])-(x[2]-x[0])*(y[1]-y[0])
        if abs(a)<1e-9: continue
        X,Y=np.meshgrid(np.arange(max(0,int(x.min())),min(w,int(x.max())+2)),np.arange(max(0,int(y.min())),min(h,int(y.max())+2)))
        if X.size==0: continue
        w0=((x[1]-X)*(y[2]-Y)-(x[2]-X)*(y[1]-Y))/a; w1=((x[2]-X)*(y[0]-Y)-(x[0]-X)*(y[2]-Y))/a; w2=1-w0-w1; k=(w0>=-1e-6)&(w1>=-1e-6)&(w2>=-1e-6)
        z=w0*p[0,2]+w1*p[1,2]+w2*p[2,2]; np.maximum.at(F,(Y[k],X[k]),z[k]); np.minimum.at(B,(Y[k],X[k]),z[k])
    F[F<-1e8]=np.nan; B[B>1e8]=np.nan; return F,-B
if __name__=='__main__':
    out,*fs=sys.argv[1:]; y0,y1,xm=60,100,13; ims=[]
    for f in fs:
        for M in maps(f,y0,y1,xm):
            D=(lambda W:W-smooth(W,20))(np.concatenate([M[:,::-1],M],1))[:,M.shape[1]:]; v=np.clip(D/0.5,-1,1); v=np.nan_to_num(v)
            im=np.stack([.5+.5*v,.5+0*v,.5-.5*v],-1); im[np.isnan(M)]=1; ims.append(np.flipud(np.concatenate([im[:,::-1],im],1)))
            print(f.split('/')[-1],'profundidad por x (0..12) y altura'); 
            for y in range(98,60,-2): print(y,' '.join('%5.1f'%M[int((y-y0)*8),int(x*8)] for x in (0,1,2,3,4,5,6,7,8,9,10,11,12)))
    g=Image.fromarray((np.concatenate(ims,1)*255).astype('uint8')); g=g.resize((g.width*2,g.height*2)); d=ImageDraw.Draw(g)
    for y in range(y0,y1,5): d.text((2,(y1-y)*16-6),str(y),fill=(0,0,0))
    g.save(out)
