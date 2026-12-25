def rd(p): return open(p).read()
_buf={}
def load(p): _buf[p]=rd(p) if p not in _buf else _buf[p]; return _buf[p]
class E:
    """Collects edits and writes them only when all of them fit."""
    def __init__(s): s.f={}
    def get(s,p): s.f.setdefault(p,open(p).read()); return s.f[p]
    def rep(s,p,a,b,n=1):
        t=s.get(p); assert t.count(a)==n,(p,t.count(a),a[:120]); s.f[p]=t.replace(a,b)
    def cut(s,p,a,b,new,back=False):
        t=s.get(p); assert t.count(a)>=1,(p,a[:100]); i=t.index(a); j=t.index(b,i); s.f[p]=t[:i]+new+t[j:]
    def done(s):
        for p,t in s.f.items(): open(p,'w').write(t)
