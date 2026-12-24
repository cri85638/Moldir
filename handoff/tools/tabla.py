# tabla.py modelo.vrm...  profundidad delante (d) y detras (t) de la pelvis en % suelo-cuello, rejilla x por altura, y surco central
import sys,numpy as np; sys.path.insert(0,'__S__/tools'); from relieve import maps
for f in sys.argv[1:]:
    F,B=maps(f,54,80,13); print('==',f.split('/')[-1]); X=(0,.3,.6,1,1.5,2,3,4,5,6,7,8,9,10,11)
    for n,M in(('delante',F),('detras',B)):
        print(n,'      '+' '.join('%5s'%x for x in X))
        for y in np.arange(78,54.5,-1.5 if n=='delante' else -1): print('%5.1f'%y,'  ',' '.join('%5.1f'%M[int((y-54)*8),int(x*8)] for x in X))
