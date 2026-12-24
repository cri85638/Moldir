# dedos.py  Que zonas de mano y pie distinguen las texturas CC0: unas, yemas, nudillos. Solo numeros.
import sys, numpy as np; sys.path.insert(0,'__S__/tools'); from cuerpos import load; from pielvroid import tex,sample,V
for f in ['HairSample_Female','HairSample_Male']:
    d=load(V+f+'.vrm'); T,_=tex(V+f+'.vrm'); t=list(T.values())[0]; c=sample(t,d['uv'],1); base=np.median(c[:,:3],0); R=c[:,:3]/base; P=d['pos']; nm=d['names']; w=d['w']; n=np.zeros_like(P)
    for a in d['tri']: k=np.cross(P[a[1]]-P[a[0]],P[a[2]]-P[a[0]]); n[a]+=k
    n/=np.linalg.norm(n,axis=1)[:,None]+1e-12
    for bone in ['leftMiddleDistal','leftIndexDistal','leftThumbDistal','leftThumbIntermediate']:
        if bone not in nm: continue
        m=w[:,nm.index(bone)]>.6
        if not m.sum(): continue
        B=d['bones'][bone]; Q=1000*(P[m]-B); o=np.argsort(Q[:,0]); print(f,bone,m.sum())
        for i in o[::max(1,len(o)//26)]: print('   x %5.1f y %5.1f z %5.1f n %s  R %s'%(*Q[i],n[m][i].round(1),R[m][i].round(2)))
