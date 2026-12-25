# Tipos de cuerpo de MakeHuman mezclados como lo hace el programa (musculo 0..1, peso 0..1) contra los nuestros: razon de cada zona al cuerpo normal del mismo modelo. Solo adultos, solo numeros.
import sys, os, numpy as np, subprocess; sys.path.insert(0,os.path.dirname(__file__)); import mh
S='__S__'
RACES=('caucasian','asian','african')
J={}
g='';vi=0;use={}
for l in open(mh.R+'3dobjs/base.obj'):
    p=l.split()
    if not p: continue
    if p[0]=='g': g=p[1]
    elif p[0]=='f' and (g.startswith('joint-l-') or g=='joint-neck'): use.setdefault(g[8:] if g.startswith('joint-l-') else 'neck',set()).update(int(x.split('/')[0])-1 for x in p[1:])
def three(x): lo=max(0,1-2*x); hi=max(0,2*x-1); return dict(min=lo,average=1-lo-hi,max=hi)
def mix(g,m,w,extra=()):
    V=mh.V0.copy()
    for r in RACES: mh.tg(V,f'macrodetails/{r}-{g}-young',1/3)
    for a,p in three(m).items():
        for b,q in three(w).items():
            if p*q>0: mh.tg(V,f'macrodetails/universal-{g}-young-{a}muscle-{b}weight',p*q)
    for n,k in extra: mh.tg(V,n,k)
    T=V[mh.F0]; lo=T[:,:,1].min(); H=T[:,:,1].max()-lo; f=lambda A:(A-np.array([0,lo,0]))/H
    jo={k:f(V[sorted(i)]).mean(0) for k,i in use.items()}; return f(T),jo
def cut(T,n,c):
    s=T@n-c; res=[]
    for a,b in ((0,1),(1,2),(2,0)):
        k=(s[:,a]*s[:,b]<0); t=s[k,a]/(s[k,a]-s[k,b]); res.append(T[k,a]+(T[k,b]-T[k,a])*t[:,None])
    return np.concatenate(res)
def limb(T,a,b,t,r=.09):
    c=a+(b-a)*t; n=(b-a)/np.linalg.norm(b-a); p=cut(T,n,c@n); p=p[np.linalg.norm(p-c,axis=1)<r]
    u=np.array([0,0,1.])-n*n[2]; u/=np.linalg.norm(u); v=np.cross(n,u); return 0.5*np.ptp(p@v),0.5*np.ptp(p@u)
def meas(T,jo):
    r={}; Y=np.array([0,1.,0]); sh,el,wr=jo['shoulder'],jo['elbow'],jo['hand']; hip,kn,an=jo['upper-leg'],jo['knee'],jo['ankle']
    arm=lambda p: (p[:,0]>sh[0]-0.004)&(p[:,1]<sh[1]+0.03)
    neck=jo['neck'][1]
    def tor(y,lim):
        p=cut(T,Y,y); p=p[abs(p[:,0])<lim]; return p[:,0].max(),0.5*(np.percentile(p[:,2],99.5)-np.percentile(p[:,2],.5))
    a=neck-hip[1]
    for n,t,lim in (('cuello',1.03,.06),('axila',.70,sh[0]+.004),('bajo pecho',.50,.11),('cintura',.31,.12),('barriga',.14,.14),('cadera',-.06,.15)): r[n]=tor(hip[1]+t*a,lim)
    for n,t in (('hombro',.10),('brazo',.45),('codo',1.0)): r[n]=limb(T,sh,el,min(t,.97))
    for n,t in (('antebrazo',.30),('muneca',.95)): r[n]=limb(T,el,wr,t)
    for n,t in (('muslo alto',.28),('muslo medio',.55),('rodilla',.98)): r[n]=limb(T,hip,kn,t,.12)
    for n,t in (('pantorrilla',.30),('tobillo',.93)): r[n]=limb(T,kn,an,t,.10)
    r['ancho hombros']=(sh[0]+r['hombro'][0],0.01); return r
TYPES={'female':{'delgada':(.40,.22),'atletica':(.80,.42),'musculosa':(1.0,.55),'curvas':(.45,.66),'robusta':(.45,.95)},'male':{'delgado':(.35,.22),'atletico':(.80,.45),'musculoso':(1.0,.62),'robusto':(.50,.95)}}
if __name__=='__main__':
    for g in ('female','male'):
        b=meas(*mix(g,.5,.5)); rows={k:meas(*mix(g,*v)) for k,v in TYPES[g].items()}
        print('==',g); print(f"{'zona':14s}{'medio (mil)':>16s}"+''.join(f'{k:>16s}' for k in rows))
        for z in b: print(f"{z:14s}{1000*b[z][0]:8.1f}/{1000*b[z][1]:6.1f} "+''.join(f"   x{rows[k][z][0]/b[z][0]:4.2f} z{rows[k][z][1]/b[z][1]:4.2f} " for k in rows))
