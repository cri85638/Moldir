# tonobin.py  Lee bodies.bin y dice cuanto se aparta el tono del plano por zona (mujer, hombre). Solo numeros.
import struct,sys,numpy as np
b=open('__REPO__/crates/sculta-anime/data/bodies.bin','rb').read(); o=0
def B():
    global o; o+=1; return b[o-1]
def H():
    global o; o+=2; return struct.unpack_from('<H',b,o-2)[0]
def N():
    global o; o+=2; return struct.unpack_from('<h',b,o-2)[0]/25000
names=[]
for _ in range(B()): n=B(); names.append(b[o:o+n].decode()); o+=n
for who in 'MH':
    arm=[[N(),N(),N()] for _ in range(3)]; np_,nq=H(),H(); r=[H() for _ in range(B())]
    P=[];T=[];BU=[]
    for _ in range(np_):
        P.append([N(),N(),N()]); BU.append([N(),N(),N(),N()]); o+=8; T.append([B()/200 for _ in range(3)])
    P,T,BU=map(np.array,(P,T,BU)); Q=[]
    for _ in range(nq): Q.append([H() for _ in range(4)]); B()
    print(who,'arm',np.round(arm,3).tolist(),'n',np_)
    armx=P[:,0]>arm[0][0]+.02; hand=P[:,0]>arm[2][0]
    Z={'brazo alto':armx&(P[:,0]<arm[1][0]),'antebrazo':(P[:,0]>=arm[1][0])&~hand,'mano':hand,'busto':(BU[:,3]>.1),'pecho':~armx&(P[:,1]>.8)&(P[:,1]<.93)&(P[:,2]>0),'espalda':~armx&(P[:,1]>.6)&(P[:,1]<.93)&(P[:,2]<0),'abdomen':~armx&(P[:,1]>.66)&(P[:,1]<.8)&(P[:,2]>0),'cadera':~armx&(P[:,1]>.5)&(P[:,1]<.66),'muslo':(P[:,1]>.35)&(P[:,1]<=.5),'pierna':(P[:,1]>.05)&(P[:,1]<.35)}
    for k,m in Z.items(): t=T[m]; print(f'  {k:10} n{m.sum():5} media {t.mean(0).round(3)} min {t.min(0).round(3)} max {t.max(0).round(3)} sd {t.std(0).round(3)}')
