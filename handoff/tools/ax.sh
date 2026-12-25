#!/bin/bash
# ax.sh salida reparto.txt vista "angulos" tam   hoja: una columna por figura del reparto (lab/), una fila por angulo. Personajes VESTIDOS
S=__S__; cd $S; mkdir -p ex/$1; SIZE=${5:-400} ./lab/target/release/lab lab/$2 ex/$1 $3:$4 || exit 1
python3 -I - "$1" "$2" "$3" "$4" <<'P'
import sys; from PIL import Image
S='__S__/'; o,c,v,A=sys.argv[1:]; n=[l.split()[0] for l in open(S+'lab/'+c) if l.strip() and l[0]!='#']; A=A.split(','); f=lambda k,a:Image.open(f"{S}ex/{o}/{k}_{v}_{a.split('^')[0]}_{a.split('^')[1] if '^' in a else 0}.png").convert('RGB')
w,h=f(n[0],A[0]).size; g=Image.new('RGB',(len(n)*w,len(A)*h))
for i,k in enumerate(n):
    for j,a in enumerate(A): g.paste(f(k,a),(i*w,j*h))
g.save(S+f'ex/{o}.png'); print(g.size)
P
