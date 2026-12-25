# leecuerpos.py   lee data/bodies.bin: cuerpos() -> [dict(arm,P,BUST,on,W(nombre->peso),T,Q,piece)] mujer y hombre
import struct,numpy as np
def cuerpos(f='__REPO__/crates/sculta-anime/data/bodies.bin'):
    b=open(f,'rb').read(); o=[0]
    def B(): o[0]+=1; return b[o[0]-1]
    def H(): o[0]+=2; return struct.unpack_from('<H',b,o[0]-2)[0]
    def N(): o[0]+=2; return struct.unpack_from('<h',b,o[0]-2)[0]/25000
    names=[]
    for _ in range(B()): n=B(); names.append(b[o[0]:o[0]+n].decode()); o[0]+=n
    out=[]
    for _ in range(2):
        arm=[[N(),N(),N()] for _ in range(3)]; n,q=H(),H(); rim=[H() for _ in range(B())]; P=[];U=[];on=[];W=[];T=[]
        for _ in range(n):
            P.append([N(),N(),N()]); U.append([N(),N(),N()]); on.append(N()); w={}
            for _ in range(4):
                k,x=B(),B(); 
                if x: w[names[k]]=w.get(names[k],0)+x/255
            W.append(w); T.append([B()/200 for _ in range(3)])
        Q=[];pc=[]
        for _ in range(q): Q.append([H() for _ in range(4)]); pc.append(B())
        out.append(dict(arm=np.array(arm),P=np.array(P),bust=np.array(U),on=np.array(on),W=W,T=np.array(T),Q=Q,piece=pc))
    return out
