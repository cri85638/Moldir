# Adult reference bodies from MakeHuman (CC0), for measuring only.
import gzip, numpy as np
R='/home/user/makehumancommunity/mpfb2/src/mpfb/data/'
def base():
    V=[];F=[];g=''
    for l in open(R+'3dobjs/base.obj'):
        p=l.split()
        if not p: continue
        if p[0]=='v': V.append([float(x) for x in p[1:4]])
        elif p[0]=='g': g=p[1]
        elif p[0]=='f' and g=='body':
            q=[int(x.split('/')[0])-1 for x in p[1:]]; F.append([q[0],q[1],q[2]]); 
            if len(q)==4: F.append([q[0],q[2],q[3]])
    return np.array(V),np.array(F)
V0,F0=base()
def tg(V,name,w=1.0):
    for l in gzip.open(R+'targets/'+name+'.target.gz','rt'):
        p=l.split()
        if len(p)==4 and p[0].isdigit(): V[int(p[0])]+=w*np.array([float(x) for x in p[1:]])
def body(g,muscle='averagemuscle',weight='averageweight',extra=()):
    V=V0.copy(); tg(V,f'macrodetails/caucasian-{g}-young'); tg(V,f'macrodetails/universal-{g}-young-{muscle}-{weight}')
    for n,w in extra: tg(V,n,w)
    T=V[F0]; lo=T[:,:,1].min(); H=T[:,:,1].max()-lo
    T=(T-np.array([0,lo,0]))/H; return T
KINDS={'mhF':('female',),'mhF_big':('female','averagemuscle','averageweight',(('breast/female-young-averagemuscle-averageweight-maxcup-averagefirmness',.8),('buttocks/buttocks-volume-incr',1.0))),
 'mhM':('male',),'mhM_max':('male','maxmuscle','averageweight')}
def get(k): return body(*KINDS[k])
