import sys; sys.path.insert(0,'__S__/tools')
from refhead import *
from PIL import Image, ImageDraw
g=np.load(S+'fit.npy')+np.loadtxt(S+'grid0.txt')[:,2:].reshape(39,23,3) if sys.argv[1]=='fit' else np.loadtxt(S+sys.argv[1])[:,2:].reshape(39,23,3)
def segs(T,n,c):
    s=T@n-c; o=[]
    for t,q in zip(T,s):
        p=[t[a]+(t[b]-t[a])*(q[a]/(q[a]-q[b])) for a,b in((0,1),(1,2),(2,0)) if q[a]*q[b]<0]
        if len(p)==2: o.append(p)
    return o
def quads(g):
    T=[]
    for j in range(38):
        for i in range(22):
            a,b,c,d=g[j,i],g[j,i+1],g[j+1,i+1],g[j+1,i]; T+= [[a,b,c],[a,c,d]]
    T=np.array(T); M=T*[-1,1,1]; return np.concatenate([T,M])
W=520; im=Image.new('RGB',(W*5,W*2),'white'); dr=ImageDraw.Draw(im); q=2**-.5
for r,k in enumerate('KW'):
    P,face,ear,skull,body,o,H,hb,img=ref(k); R=np.concatenate([tris(face,o,H)]+[tris(b,o,H) for b in body]); R=R[R[:,:,1].min(1)>-.35]
    E=tris(ear,o,H)
    zs=float(sys.argv[2+r]) if len(sys.argv)>2 else -.33-R[(R[:,:,1]>.5).all(1)][:,:,2].mean()
    R=R+[0,0,zs]; E=E+[0,0,zs]; print(k,'H %.4f'%H,'zshift %.3f'%zs,'chin x0',o)
    for T,col in((R,(40,80,220)),(E,(40,170,90)),(quads(g if g.ndim==3 else g[r]),(220,40,40))):
        for c,(n,v,u) in enumerate([((1,0,0),1e-4,2),((1,0,0),.12,2),((1,0,0),.2,2)]):
            for a,b in segs(T,np.array(n,float),v): dr.line([(c*W+W*.75+a[u]*W*.7,r*W+W*.78-a[1]*W*.66),(c*W+W*.75+b[u]*W*.7,r*W+W*.78-b[1]*W*.66)],fill=col)
        for c,y in enumerate([.14,.42]):
            for a,b in segs(T,np.array([0,1.,0]),y): dr.line([((3+c)*W+W/2+a[0]*W,r*W+W*.3-a[2]*W),((3+c)*W+W/2+b[0]*W,r*W+W*.3-b[2]*W)],fill=col)
im.save(S+'ovh.png')
