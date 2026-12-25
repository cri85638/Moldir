# De la captura cruda a baile.json: metros, ejes del modelo VRM (X a la izquierda del personaje, Y arriba, Z hacia delante), 30 por segundo, suelo en 0.
import json, numpy as np
R=json.load(open('crudo.json')); n=len(R)
J=dict(nariz=0,oreja_i=7,oreja_d=8,hombro_i=11,hombro_d=12,codo_i=13,codo_d=14,muneca_i=15,muneca_d=16,indice_i=19,indice_d=20,menique_i=17,menique_d=18,cadera_i=23,cadera_d=24,rodilla_i=25,rodilla_d=26,tobillo_i=27,tobillo_d=28,talon_i=29,talon_d=30,punta_i=31,punta_d=32)
ids=list(J.values()); P=np.full((n,len(ids),3),np.nan); V=np.zeros((n,len(ids))); S=np.full((n,33,2),np.nan)
for i,f in enumerate(R):
    if f: w=np.array(f[0]); P[i]=w[ids,:3]*[1,-1,-1]; V[i]=w[ids,3]; S[i]=np.array(f[1])
hueco=[i for i in range(n) if R[i] is None]; print('huecos',hueco)
t=np.arange(n)
def fill(a):
    ok=~np.isnan(a); return np.interp(t,t[ok],a[ok])
for j in range(P.shape[1]):
    for c in range(3): P[:,j,c]=fill(P[:,j,c])
for j in range(33):
    for c in range(2): S[:,j,c]=fill(S[:,j,c])
# metros por unidad de imagen: tronco y piernas vistos contra medidos
names=list(J); k=lambda a:names.index(a)
def seg(a,b): return np.linalg.norm(P[:,k(a),:2]-P[:,k(b),:2],axis=1),np.linalg.norm(S[:,J[a]]-S[:,J[b]],axis=1)
r=np.concatenate([ (lambda w,s:w/np.maximum(s,1e-4))(*seg(a,b)) for a,b in (('hombro_i','cadera_i'),('hombro_d','cadera_d'),('cadera_i','tobillo_i'),('cadera_d','tobillo_d'))]); m=np.median(r); print('m por unidad',round(m,3))
root=np.stack([(S[:,23]+S[:,24])[:,0]/2*m,-(S[:,23]+S[:,24])[:,1]/2*m,np.zeros(n)],1); root[:,0]-=root[0,0]
G=P+root[:,None]
def smooth(a,s):
    r=int(3*s)+1; g=np.exp(-.5*(np.arange(-r,r+1)/s)**2); g/=g.sum(); b=np.pad(a,((r,r),(0,0),(0,0)),'edge'); return np.stack([[np.convolve(b[:,j,c],g,'valid') for c in range(3)] for j in range(a.shape[1])]).transpose(2,0,1)
# quita saltos sueltos (mediana de 5) y suaviza poco
M=np.pad(G,((2,2),(0,0),(0,0)),'edge'); G=np.median(np.stack([M[i:i+n] for i in range(5)]),0); G=smooth(G,1.1)
feet=[k(x) for x in('talon_i','talon_d','punta_i','punta_d')]; low=G[:,feet,1].min(1); base=np.array([np.percentile(low[max(0,i-20):i+21],15) for i in range(n)]); base=smooth(base[:,None,None].repeat(3,2),8)[:,0,0]; G[:,:,1]-=base[:,None]
face=np.cross(G[:,k('hombro_i')]-G[:,k('hombro_d')],[0,1,0]); giro=np.degrees(np.unwrap(np.arctan2(face[:,0],face[:,2])))
print('giro cada 15',[int(x) for x in giro[::15]]); print('cadera x',[round(x,2) for x in ((G[:,k('cadera_i'),0]+G[:,k('cadera_d'),0])/2)[::30]]); print('altura del pie mas bajo',[round(x,2) for x in G[:,feet,1].min(1)[::30]])
json.dump(dict(cuadros_por_segundo=30,ejes='X izquierda del personaje, Y arriba, Z hacia delante; metros; suelo en 0',articulaciones=names,sin_ver=hueco,milimetros=[[int(round(v*1000)) for v in f.ravel()] for f in G]),open('baile.json','w'),separators=(',',':'))
np.save('G.npy',G)
from PIL import Image, ImageDraw
import subprocess
sel=list(range(4,n,15)); W=200; g=Image.new('RGB',(W*16,2*2*230),'white'); d=ImageDraw.Draw(g)
subprocess.run(['ffmpeg','-v','error','-y','-i','baile.mp4','-vf',"select='not(mod(n-4\\,15))*gte(n\\,4)',scale=-2:230,crop=200:230",'-vsync','0','f_%03d.png'])
B=[('hombro_i','hombro_d'),('hombro_i','codo_i'),('codo_i','muneca_i'),('muneca_i','indice_i'),('hombro_d','codo_d'),('codo_d','muneca_d'),('muneca_d','indice_d'),('hombro_i','cadera_i'),('hombro_d','cadera_d'),('cadera_i','cadera_d'),('cadera_i','rodilla_i'),('rodilla_i','tobillo_i'),('tobillo_i','punta_i'),('cadera_d','rodilla_d'),('rodilla_d','tobillo_d'),('tobillo_d','punta_d'),('oreja_i','oreja_d'),('oreja_i','nariz'),('oreja_d','nariz')]
for q,i in enumerate(sel[:32]):
    x,y=(q%16)*W,(q//16)*460
    try: g.paste(Image.open(f'f_{q+1:03d}.png'),(x,y))
    except Exception as e: pass
    c=(G[i,k('cadera_i'),0]+G[i,k('cadera_d'),0])/2
    pt=lambda a:(x+100+(G[i,k(a),0]-c)*115,y+450-G[i,k(a),1]*115)
    for a,b in B: d.line([pt(a),pt(b)],fill=(200,40,40) if '_i' in a+b and '_d' not in a+b else (40,70,190) if '_d' in a+b and '_i' not in a+b else (60,60,60),width=4)
    d.text((x+4,y+232),f'{i/30:.1f}s',fill=(0,0,0))
g.save('mono.png')
