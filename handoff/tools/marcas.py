import sys; sys.path.insert(0,'__S__/tools'); from cuerpos import load; import numpy as np
V='__S__/vrm-samples/vroid/beta/'
def sec(P,T,y):
    t=P[T]; d=t[:,:,1]-y; o=[]
    for a,b in((0,1),(1,2),(2,0)):
        k=(d[:,a]>0)!=(d[:,b]>0); s=(d[k,a]/(d[k,a]-d[k,b]))[:,None]; o.append(t[k,a]*(1-s)+t[k,b]*s)
    return np.concatenate(o)
if __name__=='__main__':
    B=('hips','leftUpperLeg','leftLowerLeg','leftFoot','leftToes','spine','chest','upperChest','neck','head','leftShoulder','leftUpperArm','leftLowerArm','leftHand')
    for n in ('HairSample_Female','Victoria_Rubin','Vita','Vivi','Sendagaya_Shino','HairSample_Male','Sakurada_Fumiriya'):
        d=load(V+n+'.vrm'); P=d['pos']; lo=P[:,1].min(); N=d['bones']['neck'][1]-lo; q=(P-[0,lo,0])/N*100; b={k:(v-[0,lo,0])/N*100 for k,v in d['bones'].items()}
        print(n,'N %.3f'%N,' '.join('%s(%.1f,%.1f,%.1f)'%(k.replace('left',''),*b[k]) for k in B))
        r=[]
        for y in (89.5,88,86,82,79,74,66,62,58):
            c=sec(q,d['tri'],y); c=c[np.abs(c[:,0])<(b['leftUpperArm'][0]*1.05 if y>78 else 30)]; m=np.abs(c[:,0])<.7; m=m if m.any() else np.abs(c[:,0])<2.5
            r.append('%g:%.1f z%.1f..%.1f c%.1f'%(y,np.ptp(c[:,0]),c[:,2].min(),c[:,2].max(),c[m,2].max()))
        print('    ',' | '.join(r))
