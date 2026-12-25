from refhead import *
from PIL import Image, ImageDraw
from collections import Counter
SHIFT={'K':-.400,'W':-.330}
def raster(P,img,o,H,mats,box,px):
    # front view of textured pieces: alpha and colour, left eye side
    x0,x1,y0,y1=box; w=round((x1-x0)*px); h=round((y1-y0)*px); A=np.zeros((h,w)); C=np.zeros((h,w,3)); Z=np.full((h,w),-9.)
    for p in P:
        if not any(m in p['mat'] for m in mats): continue
        t=np.asarray(img(p['img']).convert('RGBA')).astype(float)/255; th,tw=t.shape[:2]
        V=(p['pos']-o)/H
        for tri in p['tri']:
            q=V[tri]; uv=p['uv'][tri]; X=(q[:,0]-x0)*px; Y=(y1-q[:,1])*px
            a=max(int(X.min()),0),min(int(X.max())+2,w); b=max(int(Y.min()),0),min(int(Y.max())+2,h)
            if a[0]>=a[1] or b[0]>=b[1]: continue
            gx,gy=np.meshgrid(np.arange(*a)+.5,np.arange(*b)+.5); d=(X[1]-X[0])*(Y[2]-Y[0])-(X[2]-X[0])*(Y[1]-Y[0])
            if abs(d)<1e-9: continue
            l1=((gx-X[0])*(Y[2]-Y[0])-(X[2]-X[0])*(gy-Y[0]))/d; l2=((X[1]-X[0])*(gy-Y[0])-(gx-X[0])*(Y[1]-Y[0]))/d; l0=1-l1-l2; m=(l0>=0)&(l1>=0)&(l2>=0)
            if not m.any(): continue
            u=(l0*uv[0,0]+l1*uv[1,0]+l2*uv[2,0])%1; v=(l0*uv[0,1]+l1*uv[1,1]+l2*uv[2,1])%1; z=l0*q[0,2]+l1*q[1,2]+l2*q[2,2]
            s=t[(v*th).astype(int).clip(0,th-1),(u*tw).astype(int).clip(0,tw-1)]
            sub=(slice(*b),slice(*a)); m&=(s[:,:,3]>.02)
            A[sub]=np.where(m,np.maximum(A[sub],s[:,:,3]),A[sub]); C[sub]=np.where((m&(z>=Z[sub]))[:,:,None],s[:,:,:3],C[sub]); Z[sub]=np.where(m,np.maximum(Z[sub],z),Z[sub])
    return A,C,Z
if __name__=='__main__':
    for k in 'KW':
        P,face,ear,skull,body,o,H,hb,img=ref(k); V=(face['pos']-o)/H
        key={}; id=[key.setdefault(tuple(np.round(v,5)),len(key)) for v in V]; E=Counter(); 
        for t in face['tri']:
            for a,b in((0,1),(1,2),(2,0)): E[(id[t[a]],id[t[b]])]+=1
        pts={i:v for i,v in zip(id,V)}; nx={a:b for a,b in E if (b,a) not in E}
        seen=set()
        for s in list(nx):
            if s in seen: continue
            L=[s]; seen.add(s)
            while nx.get(L[-1]) not in(None,s) and nx[L[-1]] not in seen: L.append(nx[L[-1]]); seen.add(L[-1])
            q=np.array([pts[i] for i in L])
            if len(L)>8 and q[:,0].min()>.03: print(k,'eye rim',len(L),'x %.3f..%.3f y %.3f..%.3f'%(q[:,0].min(),q[:,0].max(),q[:,1].min(),q[:,1].max())); print(np.array2string(q.round(3),max_line_width=200,threshold=200).replace('\n',''))
            elif len(L)>8: print(k,'loop',len(L),q.min(0).round(3),q.max(0).round(3))
        for nme,mats in(('iris',['EyeIris']),('high',['EyeHighlight']),('line',['Eyeline']),('lash',['Eyelash']),('brow',['Brow']),('mouth',['Mouth'])):
            A,C,Z=raster(P,img,o,H,mats,(-.02,.42,.05,.65),1500); ys,xs=np.where(A>.5)
            if len(xs): print(k,nme,'x %.3f..%.3f y %.3f..%.3f'%(xs.min()/1500-.02,xs.max()/1500-.02,.65-ys.max()/1500,.65-ys.min()/1500))
        A,C,Z=raster(P,img,o,H,['Eyeline','Eyelash','Brow'],(.02,.42,.22,.62),2000)
        B,D,_=raster(P,img,o,H,['EyeIris'],(.02,.42,.22,.62),2000); Hh,G,_=raster(P,img,o,H,['EyeHighlight'],(.02,.42,.22,.62),2000)
        im=np.ones((800,800,3)); im=im*(1-B[:,:,None])+D*B[:,:,None]; im=im*(1-Hh[:,:,None])+G*Hh[:,:,None]; im=im*(1-A[:,:,None])+0.15*A[:,:,None]
        Image.fromarray((im*255).astype('uint8')).save(S+f'eye_{k}.png'); np.save(S+f'lashmask_{k}.npy',A)
    a=[Image.open(S+f'eye_{k}.png') for k in 'KW']; g=Image.new('RGB',(1600,800)); g.paste(a[0],(0,0)); g.paste(a[1],(800,0)); g.save(S+'eyes_ref.png')
