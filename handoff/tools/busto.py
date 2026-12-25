# busto.py a.vrm b.vrm  salida: cortes del pecho superpuestos (sagital por el centro y horizontales), en % suelo-cuello
import sys,numpy as np; sys.path.insert(0,'__S__/tools'); from axila import load
from PIL import Image, ImageDraw
def segs(q,T,ax,at):
    t=q[T]; d=t[:,:,ax]-at; o=[]
    k=(d.min(1)<0)&(d.max(1)>=0)
    for tri,dd in zip(t[k],d[k]):
        p=[tri[a]+(tri[b]-tri[a])*(dd[a]/(dd[a]-dd[b])) for a,b in((0,1),(1,2),(2,0)) if (dd[a]>0)!=(dd[b]>0)]
        if len(p)==2:o.append(p)
    return o
S=60; W=Image.new('RGB',(3*13*S,2*13*S//1),'white'); D=ImageDraw.Draw(W); cols=[(30,90,170),(200,40,40)]
cuts=[('x',4.7,0,0),('x',2.5,1,0),('x',0.05,2,0),('y',92.0,0,1),('y',89.5,1,1),('y',87.5,2,1)]
for f,c in zip(sys.argv[1:3],cols):
    P,T,Wt,hb=load(f); lo=P[T.ravel()][:,1].min(); N=hb['neck'][1]-lo; q=(P-[0,lo,hb['hips'][2]])/N*100
    for ax,at,i,j in cuts:
        ox,oy=i*13*S,j*13*S
        for a,b in segs(q,T,'xyz'.index(ax),at):
            if ax=='x': g=lambda p:(ox+(p[2]+1)*S, oy+(97-p[1])*S); ok=min(a[1],b[1])>84.2 and max(a[1],b[1])<97 and a[2]>-1
            else: g=lambda p:(ox+(p[0]+.5)*S, oy+(11-p[2])*S); ok=a[0]>-.5 and a[0]<12 and a[2]>-1.9
            if ok: D.line([g(a),g(b)],fill=c,width=3)
        D.text((ox+8,oy+8),f'{ax}={at}',fill=(0,0,0))
W.resize((W.width//2,W.height//2),Image.LANCZOS).save(sys.argv[3])
