# Como estan hechos los controles de cara de MakeHuman: cuanto mueven, donde, y hasta donde llega la caida (en alturas de cabeza)
import gzip, numpy as np, glob, os, sys
sys.path.insert(0,os.path.dirname(__file__)); import mh
R=mh.R+'targets/'
def disp(name):
    I=[];D=[]
    for l in gzip.open(R+name+'.target.gz','rt'):
        p=l.split()
        if len(p)==4 and p[0].isdigit(): I.append(int(p[0])); D.append([float(x) for x in p[1:]])
    return np.array(I),np.array(D)
V=mh.V0.copy(); mh.tg(V,'macrodetails/caucasian-female-young'); mh.tg(V,'macrodetails/universal-female-young-averagemuscle-averageweight')
used=np.unique(mh.F0); top=V[used][:,1].max(); 
# barbilla: punto mas bajo del perfil delantero de la cabeza
front=V[used]; head=front[front[:,1]>top-2.6]; mid=head[abs(head[:,0])<0.05]; zf=mid[:,2].max(); chin=mid[(mid[:,2]>zf-0.45)][:,1].min(); H=top-chin
print('cabeza',H,'barbilla y',chin)
isbody=np.zeros(len(V),bool); isbody[used]=True
names=sys.argv[1:] or ['head/head-scale-horiz-incr','head/head-scale-depth-incr','head/head-scale-vert-incr','head/head-fat-incr','head/head-round','chin/chin-height-incr','chin/chin-width-incr','chin/chin-width-decr','chin/chin-bones-incr','chin/chin-triangle','chin/chin-jaw-drop-incr','cheek/l-cheek-volume-incr','cheek/l-cheek-bones-incr','nose/nose-volume-incr','nose/nose-scale-horiz-incr','nose/nose-scale-depth-incr','nose/nose-scale-vert-incr','nose/nose-trans-up','nose/nose-point-up','mouth/mouth-trans-up','mouth/mouth-scale-horiz-incr','ears/l-ear-scale-incr','eyes/l-eye-trans-up','eyes/l-eye-scale-incr']
print(f"{'control':34s} {'max':>6s} {'%cabeza':>8s} {'r50':>6s} {'r10':>6s}  centro(x,y,z)/H")
hv=isbody&(V[:,1]>chin-0.25*H)
for n in names:
    if not os.path.exists(R+n+'.target.gz'): print('no hay',n); continue
    I,D=disp(n); k=isbody[I]; I,D=I[k],D[k]; m=np.linalg.norm(D,axis=1)/H
    if not len(m): continue
    P=(V[I]-np.array([0,chin,0]))/H; w=m**2; c=P[np.argmax(m)]; 
    if n.split('/')[1][:2]!='l-' : P2=P.copy(); P2[:,0]=abs(P2[:,0]); c=c.copy(); c[0]=abs(c[0])
    else: P2=P
    cc=(P2*w[:,None]).sum(0)/w.sum(); d=np.linalg.norm(P2-cc,axis=1); b=np.linspace(0,0.8,33); prof=[m[(d>=b[i])&(d<b[i+1])].max() if ((d>=b[i])&(d<b[i+1])).any() else 0 for i in range(32)]
    pk=max(prof); r50=max([b[i+1] for i in range(32) if prof[i]>0.5*pk],default=0); r10=max([b[i+1] for i in range(32) if prof[i]>0.1*pk],default=0)
    print(f"{n:34s} {m.max():6.3f} {100*len(I)/hv.sum():7.0f}% {r50:6.2f} {r10:6.2f}  {cc.round(2)}")
