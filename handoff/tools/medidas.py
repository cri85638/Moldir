# medidas.py modelo.vrm...  secciones del cuerpo en cruz, en % de la altura suelo-cuello. ancho x fondo
import sys,numpy as np; sys.path.insert(0,'__S__/tools'); from axila import load,cut
R={}
for f in sys.argv[1:]:
    P,T,W,hb=load(f); n=f.split('/')[-1][:5]; lo=P[T.ravel()][:,1].min(); N=hb['neck'][1]-lo; q=(P-[0,lo,0])/N*100; J={k:(v-[0,lo,0])/N*100 for k,v in hb.items()}; d={}
    for k in('leftUpperArm','leftLowerArm','leftHand','leftUpperLeg','leftLowerLeg','leftFoot','head'): d['j_'+k]=tuple(J[k].round(1))
    sh=J['leftUpperArm']
    for y in (90,86,82,78,74,70,66,63,60,57):
        c=cut(q,T,W,1,y); c=c[(np.abs(c[:,0])<sh[0]*1.02)] if y>76 else c
        c=c[np.abs(c[:,0])<22]; z=c[:,2]; m=np.abs(c[:,0])<=max(.6,np.abs(c[:,0]).min()+.4)
        d[f'torso {y}']=(np.ptp(c[:,0]).round(1),np.ptp(z).round(1),'frente',(z.max()-J['hips'][2]).round(1),'atras',(z.min()-J['hips'][2]).round(1),'centro',(z[m].max()-J['hips'][2]).round(1),(z[m].min()-J['hips'][2]).round(1))
    H,K,A=J['leftUpperLeg'],J['leftLowerLeg'],J['leftFoot']
    for t in(.15,.3,.5,.7,.85,1): 
        y=H[1]+(K[1]-H[1])*t; c=cut(q,T,W,1,y); c=c[c[:,0]>0]; c=c[c[:,0]<20]; d[f'muslo {t}']=(np.ptp(c[:,0]).round(1),np.ptp(c[:,2]).round(1),'x',c[:,0].min().round(1),c[:,0].max().round(1),'z',(c[:,2].min()-H[2]).round(1),(c[:,2].max()-H[2]).round(1))
    for t in(.15,.3,.45,.6,.8,.95): 
        y=K[1]+(A[1]-K[1])*t; c=cut(q,T,W,1,y); c=c[(c[:,0]>0)&(c[:,0]<20)]; d[f'pantorrilla {t}']=(np.ptp(c[:,0]).round(1),np.ptp(c[:,2]).round(1),'x',c[:,0].min().round(1),c[:,0].max().round(1),'z',(c[:,2].min()-H[2]).round(1),(c[:,2].max()-H[2]).round(1))
    S,E,W1=J['leftUpperArm'],J['leftLowerArm'],J['leftHand']
    for l,a,b,ts in(('brazo',S,E,(.25,.4,.6,.8,.95)),('antebrazo',E,W1,(.1,.25,.45,.7,.95))):
        for t in ts: x=a[0]+(b[0]-a[0])*t; c=cut(q,T,W,0,x); c=c[c[:,1]>S[1]-10]; d[f'{l} {t}']=(np.ptp(c[:,1]).round(1),np.ptp(c[:,2]).round(1))
    c=q[T.ravel()]; c=c[c[:,0]>0]; d['mano largo']=((c[:,0].max()-W1[0]).round(1),); p=c[(c[:,1]<4)]; d['pie largo, ancho']=(np.ptp(p[:,2]).round(1),np.ptp(p[:,0]).round(1))
    R[n]=d
def s(v): return ' '.join(str(float(x)) if not isinstance(x,str) else x for x in v)
for k in next(iter(R.values())): print(f'{k:18}',' | '.join(f'{n}: {s(d[k])}' for n,d in R.items()))
