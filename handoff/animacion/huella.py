import json, numpy as np
fps=60; XN=['hips','head','leftHand','rightHand','leftLowerArm','rightLowerArm','leftFoot','rightFoot','chest']
def carga(f):
    d=json.load(open(f)); return d['B'],np.array(d['q']),np.array(d['x']),np.array(d['f'])
def giro(Q):
    a,b=Q[:-1],Q[1:]; b=np.where((a*b).sum(-1,keepdims=True)<0,-b,b); return np.degrees(4*np.arcsin((np.linalg.norm(a-b,axis=-1)/2).clip(0,1)))*fps
sm=lambda x,n=5: np.convolve(x,np.ones(n)/n,'same')
def resumen(nom,f,ini):
    B,Q,X,F=carga(f); s=int(ini*fps); W=giro(Q)[s:]; V=np.linalg.norm(np.diff(X,axis=0),axis=2)[s:]*fps; i=lambda n:B.index(n); x=lambda n:XN.index(n)
    print('==',nom); n=len(V); T=np.arange(n)/fps
    # manos relativas al pecho
    R=X[s:]-X[s:,[8]]; vl=np.linalg.norm(np.diff(R[:,2],axis=0),axis=1)*fps; vr=np.linalg.norm(np.diff(R[:,3],axis=0),axis=1)*fps
    c={l:np.corrcoef(vl[20:n-20],vr[20+l:n-20+l])[0,1] for l in range(-20,21)}; b=max(c,key=c.get); print(' manos: correlacion de velocidad %.2f, retraso %.2f s'%(c[b],b/fps))
    # al levantar el vuelo: desfase entre los picos de cada parte en cada golpe de movimiento
    tot=sm(V[:,[0,1,2,3]].mean(1),7); pk=[k for k in range(6,n-6) if tot[k]==tot[k-6:k+7].max() and tot[k]>0.25]; sp=[]
    for k in pk:
        a,z=max(0,k-24),min(n,k+25); t=[(sm(V[a:z,x(p)]).argmax()+a)/fps for p in ['hips','chest','head','leftHand','rightHand']]; sp.append(np.std(t))
    print(' golpes de movimiento %d, dispersion media de los picos entre cadera, pecho, cabeza y manos: %.3f s'%(len(pk),np.mean(sp)))
    core=[i(q) for q in ['hips','spine','chest','upperChest','neck','head','leftUpperArm','rightUpperArm','leftLowerArm','rightLowerArm']]; act=sm(W[:,core].mean(1),9); print(' giro medio del cuerpo gr/s: %.1f; tiempo casi quieto (<8 gr/s): %.0f%%'%(act.mean(),100*(act<8).mean()))
    for q in ['hips','spine','chest','upperChest','neck','head','leftUpperArm','leftLowerArm','leftHand']: print('  ',q,'medio %.0f  max %.0f'%(W[:,i(q)].mean(),W[:,i(q)].max()),end=';')
    print(); j=[(B[k],round(t/fps,2),int(W[t,k])) for k in range(len(B)) for t in [int(W[:,k].argmax())] if W[t,k]>1500]; print(' saltos de giro (>1500 gr/s):',j)
    m=R[:,3]*[-1,1,1]; e=np.linalg.norm(R[:,2]-m,axis=1); print(' mano izq contra der en espejo: mediana %.3f m; tiempo a menos de 3 cm del espejo %.0f%%'%(np.median(e),100*(e<0.03).mean()))
    el=[np.linalg.norm(R[:,5]*[-1,1,1]-R[:,4],axis=1)]; print(' codos en espejo a menos de 3 cm: %.0f%%'%(100*(el[0]<0.03).mean()))
    return B,Q,X,F,W,V,T,s
a=resumen('Verguenza','huella.json',17); resumen('Baile capturado','huella_b.json',14.4)
B,Q,X,F,W,V,T,s=a; i=lambda n:B.index(n)
print('\norden de arranque (primer paso del 20% de su pico) y pico, por gesto')
for name,a0,b0 in [('susto',1.7,2.6),('agacharse',4.05,5.5),('asomarse',7.6,8.6),('mejillas',8.7,9.9),('levantarse',10.7,12.4),('vuelta',15.0,16.8)]:
    p,z=int(a0*fps),int(b0*fps); r=[]
    for q in ['hips','spine','upperChest','neck','head','leftShoulder','leftUpperArm','leftLowerArm','leftHand','rightUpperArm','rightHand','leftIndexProximal']:
        v=sm(W[p:z,i(q)],3); r.append((q.replace('left','i').replace('right','d'),a0+np.argmax(v>0.2*v.max())/fps,a0+v.argmax()/fps,v.max()))
    print(f'{name:10s}','  '.join('%s %.2f/%.2f(%d)'%x for x in r)); y=X[s+p:s+z,0,1]; print('            cadera baja/sube %.2f m; pico de cadera %.2fs, cabeza %.2fs, mano i %.2fs, mano d %.2fs'%(np.ptp(y),*[a0+V[p:z,XN.index(q)].argmax()/fps for q in ['hips','head','leftHand','rightHand']]))
p,z=int(5.7*60),int(7.5*60); print('\ntapada 5.7-7.5 s: giro medio',{q:round(float(W[p:z,i(q)].mean()),1) for q in ['hips','spine','head','leftUpperArm','leftHand']})
h=X[s+p:s+z]; print(' recorrido mm: cadera',np.ptp(h[:,0],axis=0).round(4)*1000,'cabeza',np.ptp(h[:,1],axis=0).round(4)*1000)
# equilibrio aproximado: centro de tronco y cabeza contra los pies
for t in [0.5,2.2,4.6,5.2,6.5,9.5,11.4,13.5]:
    g=X[s+int(t*60)]; c=0.55*(g[0]+g[8])/2+0.10*g[1]+0.10*(g[2]+g[3])/2+0.25*(g[0]+(g[6]+g[7])/2)/2; f=(g[6]+g[7])/2; print(' t=%.1f masa adelante del tobillo %.0f mm, lado %.0f mm'%(t,1000*(c[2]-f[2]),1000*(c[0]-f[0])),end=' |')
