# Como crece el busto en MakeHuman (mujer adulta, CC0): altura del punto mas saliente, cuanto sale de las costillas, base y pliegue. Solo numeros, en mm para 1,66 m.
import sys, os, numpy as np; sys.path.insert(0,os.path.dirname(__file__)); import mh
def three(x): lo=max(0,1-2*x); hi=max(0,2*x-1); return dict(min=lo,average=1-lo-hi,max=hi)
def body(cup,firm):
    V=mh.V0.copy()
    for r in ('caucasian','asian','african'): mh.tg(V,f'macrodetails/{r}-female-young',1/3)
    mh.tg(V,'macrodetails/universal-female-young-averagemuscle-averageweight')
    for c,p in three(cup).items():
        for f,q in three(firm).items():
            if p*q>0 and not (c=='average' and f=='average'): mh.tg(V,f'breast/female-young-averagemuscle-averageweight-{c}cup-{f}firmness',p*q)
    T=V[mh.F0]; lo=T[:,:,1].min(); H=T[:,:,1].max()-lo; T=(T-np.array([0,lo,0]))*1660/H; return T
def prof(T,x,ys):  # z delantera en el plano x, por altura
    s=T[:,:,0]-x; P=[]
    for a,b in ((0,1),(1,2),(2,0)):
        m=(s[:,a]*s[:,b]<0); t=s[m,a]/(s[m,a]-s[m,b]); P.append(T[m,a]+(T[m,b]-T[m,a])*t[:,None])
    P=np.concatenate(P); return np.array([P[(abs(P[:,1]-y)<6)][:,2].max() if (abs(P[:,1]-y)<6).any() else np.nan for y in ys])
flat=body(0.0,0.5); neck=1660*.845
ys=np.arange(1080,1400,10.0)
print('talla firmeza | apice x,y  saliente | pliegue y  | alto sobre/bajo el apice | reparto arriba:abajo')
for cup in (.5,.65,.8,1.0):
    for firm in (.5,.75,1.0):
        T=body(cup,firm); v=T.reshape(-1,3); k=v[(v[:,0]>30)&(v[:,0]<170)&(v[:,1]>1130)&(v[:,1]<1330)]; a=k[np.argmax(k[:,2])]
        w=prof(flat,a[0],ys); p=prof(T,a[0],ys); d=p-w; on=np.where(d>0.12*np.nanmax(d))[0]; lo,hi=ys[on[0]],ys[on[-1]]
        print(f"{cup:4.2f} {firm:4.2f} | {a[0]:5.0f} {a[1]:6.0f} {np.nanmax(d):6.0f} | {lo:6.0f}..{hi:5.0f} | {hi-a[1]:4.0f}/{a[1]-lo:4.0f} | {100*(hi-a[1])/(hi-lo):3.0f}:{100*(a[1]-lo)/(hi-lo):3.0f}")
