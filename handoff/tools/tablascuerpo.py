# tablascuerpo.py: tablas TORSO, LEG, ARM y huesos para body.rs medidas en los cuerpos CC0, y data/bodies.bin
import pickle,numpy as np,struct,sys
S='__S__/'
MARKS=[[0,0],[.055,.0655],[.367,.3250],[.575,.5140],[.755,.6680],[.917,.8030],[.967,.8340],[1,.8550]]
def bend(k,x):
    n=len(k); i=next((i for i in range(n-1) if x<=k[i+1][0]),n-2); sl=lambda i:(k[i+1][1]-k[i][1])/(k[i+1][0]-k[i][0])
    at=lambda i: sl(0) if i==0 else sl(n-2) if i==n-1 else 2/(1/sl(i-1)+1/sl(i))
    h=k[i+1][0]-k[i][0]; t=(x-k[i][0])/h; a,b=at(i)*h,at(i+1)*h; y0,y1=k[i][1],k[i+1][1]
    return y0+t*(a+t*(3*(y1-y0)-2*a-b+t*(2*(y0-y1)+a+b)))
class Fig:
    def __init__(s,H,heads,male): s.H=H; s.chin=H-H/heads; s.g=.862*H*(6.9/heads)**.45; s.k=[[p,h/.855*s.chin] for p,h in MARKS]; s.sole=.0085*s.g; s.N=s.y(.960)-s.sole
    def y(s,p): return s.chin+(p-1)*s.chin if p>1 else bend(s.k,p)
    def pct(s,p): return (s.y(p)-s.sole)/s.N
    def share(s,q):
        y=q*s.N+s.sole
        if y>s.chin: return y/s.chin
        lo,hi=0.,1.
        for _ in range(50):
            m=.5*(lo+hi); lo,hi=(m,hi) if bend(s.k,m)<y else (lo,m)
        return .5*(lo+hi)
FIG=(Fig(1.66,7.1,0),Fig(1.80,7.3,1)); SHIFT=(-.0140,-.0235)
def cut(P,Q,ax,at):
    T=np.concatenate([Q[:,:3],Q[Q[:,2]!=Q[:,3]][:,[0,2,3]]]); t=P[T]; d=t[:,:,ax]-at; o=[]
    for a,b in((0,1),(1,2),(2,0)):
        k=(d[:,a]>0)!=(d[:,b]>0); s=(d[k,a]/(d[k,a]-d[k,b]))[:,None]; o.append(t[k,a]*(1-s)+t[k,b]*s)
    return np.concatenate(o)
bodies=pickle.load(open(S+'cuerpos.pkl','rb'))
def swell(k,x,y,g,H,f,size,span,firm):  # como Swell::at en unidades de g
    out,cx,cy,w,up,dn=k; bell=lambda d:np.exp(-abs(d)**firm); s=(abs(x)-cx)/w; a=(bell(s)*(1-span)+span) if s<0 else bell(s); yy=(y-f.y(cy))/f.g
    return out*size*a*bell(yy/(up if yy>0 else dn))
SEAT=[.0125,.0450,.5830,.0430,.0600,.0540]
out=[]; pr=lambda *a:(print(*a),out.append(' '.join(map(str,a))))
for sex,(f,dz,(P0,Q,W,G,B,names)) in enumerate(zip(FIG,SHIFT,bodies)):
    c=f.N/f.g; P=(P0+[0,0,dz]); J={k:v+[0,0,dz] for k,v in B.items()}; name=('mujer','hombre')[sex]
    pr('//',name,'c %.5f'%c,'huesos x/g share z/g:',{k:(round(v[0]*c,4),round(f.share(v[1]),4),round(v[2]*c,4)) for k,v in J.items() if k in('hips','spine','chest','upperChest','neck','leftShoulder','leftUpperArm','leftUpperLeg','leftLowerLeg','leftFoot','leftToes')})
    sx=J['leftUpperArm'][0]
    pr('TORSO')
    for s in (.575,.600,.630,.660,.695,.730,.758,.790,.830,.865,.895,.925,.950,.966):
        y=f.pct(s); q=cut(P,Q,1,y); q=q[q[:,0]<=sx*1.02] if s>.80 else q; w=q[:,0].max(); m=q[:,0]<.012; mz=q[m] if m.any() else q[q[:,0]<.03]
        fr=mz[:,2].max() if .74<s else q[q[:,0]<.05][:,2].max(); bk=q[:,2].min(); xb=q[q[:,2].argmin(),0]
        if s<.74: fr=q[:,2].max()
        size=(1.0,.55)[sex]; bk+=swell(SEAT,max(xb,.045/c)*c,f.y(s),f.g,0,f,size,.35,2.1)/c*(1 if s<.72 else .0)
        # cuadratura: la que mejor pasa por el costado
        mid=.5*(fr+bk); best=(9,2.2)
        side=q[(q[:,2]<mid)] if s>.76 else q
        for n in np.arange(1.9,3.01,.05):
            ex=np.abs(side[:,0]/w)**n+np.abs((side[:,2]-mid)/np.where(side[:,2]>mid,fr-mid,mid-bk))**n; best=min(best,(np.median(np.abs(ex**(1/n)-1)),n))
        pr('        [%.3f, %.4f, %.4f, %.4f, %.2f],'%(s,w*c,fr*c,bk*c,best[1]))
    pr('LEG')
    hip,kn,an=J['leftUpperLeg'],J['leftLowerLeg'],J['leftFoot']
    def axis(y): 
        a,b=(kn,hip) if y>kn[1] else (an,kn); t=(y-a[1])/(b[1]-a[1]); return a+(b-a)*t
    for s in (.030,.055,.086,.117,.149,.180,.211,.242,.273,.305,.336,.367,.392,.416,.441,.465,.490,.514,.539,.565):
        y=f.pct(s); q=cut(P,Q,1,y); q=q[q[:,0]<.2]; a=axis(max(y,an[1]*.55))
        if s<.05: q=q[(q[:,2]<an[2]+.030)]
        pr('    [%.3f, %.4f, %.4f, %.4f, %.4f, %.4f, %.4f],'%(s,(a[0]-max(q[:,0].min(),0))*c,(q[:,0].max()-a[0])*c,(q[:,2].max()-a[2])*c,(a[2]-q[:,2].min())*c,a[2]*c,a[0]*c))
    pr('ARM'); sh,el,wr=J['leftUpperArm'],J['leftLowerArm'],J['leftHand']; L=wr[0]-sh[0]
    pr('// brazo %.4f codo %.4f'%(L*c,(el[0]-sh[0])/L))
    for t in (.0,.08,.16,.216,.27,.324,.378,.432,.486,.54,.586,.632,.678,.724,.77,.816,.862,.908,.954,1.):
        x=sh[0]+L*max(t,.17); a,b=(sh,el) if x<el[0] else (el,wr); ax=a+(b-a)*((x-a[0])/(b[0]-a[0])); q=cut(P,Q,0,x); q=q[q[:,1]>.88]
        pr('    [%.3f, %.4f, %.4f, %.4f, %.4f],'%(t,(q[:,1].max()-ax[1])*c,(ax[1]-q[:,1].min())*c,(q[:,2].max()-ax[2])*c,(ax[2]-q[:,2].min())*c))
    pr('// mano (x,y,z)/g desde la muneca:',{k:tuple(((v-wr)*c).round(4)) for k,v in J.items() if 'left' in k and any(d in k for d in('Thumb','Index','Middle','Ring','Little'))}); pr('// punta',round((P[:,0].max()-wr[0])*c,4))
open(S+'cuerpo_tablas.txt','w').write('\n'.join(out))
