# pila2.py N ORDEN… : corre la orden y mira N veces en qué función está cada hilo; suma por cuadro de la pila (inclusivo)
import subprocess,sys,re,collections,time
n=int(sys.argv[1]); p=subprocess.Popen(sys.argv[2:],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL); inc=collections.Counter(); top=collections.Counter(); k=0; line=[]
t0=time.time()
while p.poll() is None and k<n:
    o=subprocess.run(['gdb','-p',str(p.pid),'-batch','-ex','thread apply all bt 60'],capture_output=True,text=True).stdout
    k+=1; act=0
    for th in re.split(r'\nThread ',o)[1:]:
        fs=[re.sub(r'<|>','',m.group(1)) for m in re.finditer(r'(sculta_[a-z]+::[A-Za-z_:<>]+)',th)]
        if re.search(r'#0 .*(futex|syscall|wait)',th): continue
        act+=1
        for f in set(fs): inc[f]+=1
        if fs: top[fs[0]]+=1
    time.sleep(0.02)
p.wait()
print(k,'muestras')
for f,c in inc.most_common(45): print(c,f[:150])
print('--- arriba'); 
for f,c in top.most_common(16): print(c,f[:150])
