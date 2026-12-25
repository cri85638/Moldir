# Que cambia en cada zona del cuerpo entre tipos: adultos de MakeHuman (CC0), solo numeros. Medio ancho, frente y espalda de cada corte, en milesimas de la estatura, y su razon al cuerpo medio.
import sys, os, numpy as np; sys.path.insert(0,os.path.dirname(__file__)); import mh
RACES=('caucasian','asian','african')
def body(g,muscle,weight,extra=()):
    V=mh.V0.copy()
    for r in RACES: mh.tg(V,f'macrodetails/{r}-{g}-young',1/3)
    mh.tg(V,f'macrodetails/universal-{g}-young-{muscle}-{weight}')
    for n,w in extra: mh.tg(V,n,w)
    T=V[mh.F0]; lo=T[:,:,1].min(); H=T[:,:,1].max()-lo; return (T-np.array([0,lo,0]))/H, V, H, lo
def cut(T,y):
    s=T[:,:,1]-y; res=[]
    for a,b in ((0,1),(1,2),(2,0)):
        m=(s[:,a]*s[:,b]<0); t=s[m,a]/(s[m,a]-s[m,b]); res.append(T[m,a]+(T[m,b]-T[m,a])*t[:,None])
    return np.concatenate(res)
# alturas en razon de estatura para el torso y las piernas (cuerpo medio): se buscan por puntos de anatomia
def torso(T,y,lim):
    p=cut(T,y); p=p[abs(p[:,0])<lim]; return p
def table(g):
    base,_,_,_=body(g,'averagemuscle','averageweight'); out={}
    Z=[('cuello',.845,.07),('trapecio',.825,.09),('pecho',.745,.115),('bajo pecho',.70,.11),('cintura',.63,.12),('barriga',.59,.14),('cadera',.53,.14),('gluteo',.50,.15)]
    L=[('muslo alto',.45),('muslo medio',.38),('rodilla',.285),('pantorrilla',.215),('tobillo',.06)]
    kinds=[('medio','averagemuscle','averageweight'),('delgado','averagemuscle','minweight'),('delgado sin musc','minmuscle','minweight'),('atletico','maxmuscle','averageweight'),('definido','maxmuscle','minweight'),('grande','maxmuscle','maxweight'),('robusto','averagemuscle','maxweight'),('blando','minmuscle','maxweight')]
    def meas(T):
        r={}
        for n,y,lim in Z:
            p=torso(T,y,lim); r[n]=(p[:,0].max(), np.percentile(p[:,2],99.5), -np.percentile(p[:,2],.5))
        for n,y in L:
            p=cut(T,y); p=p[(p[:,0]>0)&(p[:,0]<.17)]; r[n]=(0.5*np.ptp(p[:,0]),0.5*np.ptp(p[:,2]),0)
        # brazo: corte perpendicular al eje, brazos en A
        return r
    M={k:meas(body(g,m,w)[0]) for k,m,w in kinds}
    print('==',g); print(f"{'zona':14s}"+''.join(f'{k:>18s}' for k,_,_ in kinds))
    for n in [z[0] for z in Z]+[l[0] for l in L]:
        b=M['medio'][n]; row=f'{n:14s}'
        for k,_,_ in kinds:
            v=M[k][n]; dep=(v[1]+v[2]); bd=(b[1]+b[2])
            row+=f"{1000*v[0]:6.1f}/{1000*dep:5.1f}      " if k=='medio' else f"  x{v[0]/b[0]:4.2f} z{dep/bd:4.2f}   "
        print(row)
for g in ('female','male'): table(g)
