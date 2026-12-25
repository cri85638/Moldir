# medidas de las cabezas VRoid en alturas de cabeza: media, desviacion, minimo y maximo
import sys, os, numpy as np; sys.path.insert(0,os.path.dirname(__file__)); import head_measure as hm, glob
names=[os.path.basename(f)[:-5] for f in sorted(glob.glob(hm.D+'*.json'))]
rows={}
for n in names:
    try:
        d,F,B,mid,chin,crown,hb=hm.head(n); H=crown-chin; nz=lambda p:(p-np.array([0,chin,hb[2]]))/H; m={}
        for y in (.03,.06,.10,.15,.20,.27,.35,.45,.55,.70,.85):
            p=nz(hm.cut(B,np.array([0,1.,0]),chin+y*H)); p=p[p[:,2]>-0.75]; m[f'w{int(y*100):02d}']=p[:,0].max()
        q=nz(mid); q=q[q[:,2]>-0.1]
        def zf(y): k=abs(q[:,1]-y)<0.012; return q[k][:,2].max() if k.any() else np.nan
        prof=[(y,zf(y)) for y in np.arange(0.0,0.62,0.01)]; nose=[(y,z) for y,z in prof if 0.18<y<0.33]; yt,zt=max(nose,key=lambda t:t[1]); m['nariz_y']=yt; m['nariz_z']=zt-np.interp(yt,[0.17,0.40],[zf(0.17),zf(0.40)]); m['frente_z']=zf(0.55); m['barb_z']=zf(0.04); m['labio_z']=zf(0.15)
        m['fondo']=nz(B.reshape(-1,3))[:,2].min()
        def box(rx):
            T=hm.tri(d,rx).reshape(-1,3); T=nz(T); T=T[T[:,0]>0]; return T
        E=box('^eye_white$|EyeWhite'); I=box('^iris$|EyeIris'); M=box('^mouth$|FaceMouth'); W=box('^brow$|FaceBrow'); L=box('^lash$|FaceEyeline')
        m['iris_x']=0.5*(I[:,0].min()+I[:,0].max()); m['iris_y']=0.5*(I[:,1].min()+I[:,1].max()); m['iris_w']=np.ptp(I[:,0]); m['iris_h']=np.ptp(I[:,1])
        m['ojo_dentro']=L[:,0].min(); m['ojo_fuera']=L[:,0].max(); m['ojo_bajo']=L[:,1].min(); m['ojo_alto']=L[:,1].max(); m['ceja_y']=np.median(W[:,1]) if len(W) else np.nan
        fr=M[M[:,2]>np.percentile(M[:,2],70)] if len(M) else M; m['boca_w']=M[:,0].max() if len(M) else np.nan; m['boca_y']=np.median(fr[:,1]) if len(M) else np.nan
        m['m_cabeza']=H; rows[n]=m
    except Exception as e: print('fallo',n,repr(e)[:120])
K=list(next(iter(rows.values()))); F=[n for n in rows if n not in('Sakurada_Fumiriya','HairSample_Male','masc_vroid','AvatarSample_C')]; G=[n for n in rows if n not in F]
print('MUJERES',F); print('HOMBRES',G)
for k in K:
    a=np.array([rows[n][k] for n in F]); b=np.array([rows[n][k] for n in G]); print(f"{k:11s} M {np.nanmean(a):7.3f} ±{np.nanstd(a):.3f} [{np.nanmin(a):.3f}..{np.nanmax(a):.3f}]   H {np.nanmean(b):7.3f} ±{np.nanstd(b):.3f} [{np.nanmin(b):.3f}..{np.nanmax(b):.3f}]")
