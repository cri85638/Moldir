# polo.py  El punto mas saliente del busto en bodies.bin y cuanto sale a cada distancia y direccion. Solo numeros.
import re,io,contextlib,numpy as np
s=open('__S__/tools/tonobin.py').read(); s=s[:s.index("    P,T,BU=map")]+"    P,BU=map(np.array,(P,BU)); break\n"
exec(s)
B=BU[:,:3]; L=np.linalg.norm(B,axis=1); k=L.argsort()[::-1][:4]
print('polo',P[k].round(4).tolist(),B[k].round(4).tolist(),L[k].round(4)); R=P-B; c=R[k[0]]
d=R-c; m=L>1e-5
for name,sel in (('arriba',(d[:,1]>0)&(abs(d[:,0])<.35*d[:,1])),('fuera',(d[:,0]>0)&(abs(d[:,1])<.4*d[:,0])),('dentro',(d[:,0]<0)&(abs(d[:,1])<.4*-d[:,0])),('abajo',(d[:,1]<0)&(abs(d[:,0])<.35*-d[:,1])),('esquina',(d[:,0]>0)&(d[:,1]>0)&(abs(d[:,0]-d[:,1])<.4*d[:,1]))):
    i=np.where(sel&m)[0]; i=i[np.argsort(np.hypot(d[i,0],d[i,1]))]; print(name,[(round(float(np.hypot(d[j,0],d[j,1])),3),round(float(L[j]/L[k[0]]),2)) for j in i][::max(1,len(i)//14)])
