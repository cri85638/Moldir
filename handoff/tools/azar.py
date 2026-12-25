# azar.py semilla   un personaje adulto al azar por cada tipo de cuerpo: lab/azar.txt y azar/*.sculta
import random, sys, colorsys, os
S='__S__'; R=random.Random(int(sys.argv[1])); os.makedirs(S+'/azar',exist_ok=True)
hx=lambda h,s,v:'#%02x%02x%02x'%tuple(round(255*c) for c in colorsys.hsv_to_rgb(h%1,s,v))
W=dict(eyes='round almond doe bright gentle droopy sleepy hooded cat upturned fox sharp elegant smiling siren vixen languid regal doll fluffy idol lady glam diva magical sly smoky'.split(),
 brows='natural soft straight arched high round thin gentle wistful tapered ribbon leaf bow long'.split(),
 hair='bob long hime wavy messy twin_tails low_twin ponytail buns braid twin_braids half_up wolf curly crown_braid maiden temple_braids long_braids coazzone valkyrie shieldmaiden braided_bun loop_braids princess florentine'.split(),
 nombres='Hana Luna Emi Nadia Carmen Greta Iris Vera Noa'.split())
M=dict(eyes='almond hooded sharp stern hero narrow flat sleepy fox blade serpent sly simple upturned'.split(),
 brows='natural straight flat angled thick bushy sharp fierce stern slash slit corner'.split(),
 hair='short spiky messy wolf curly undercut slick page norman viking suebian squire'.split(), nombres='Leo Hugo Dante Bruno Oto Nico Iker Ren'.split())
iris='sky sapphire navy ice aqua teal mint emerald jade lime olive gold amber honey hazel brown coffee ruby crimson coral rose violet amethyst lavender silver sunset ocean aurora galaxy flame forest copper wine magenta'.split()
tipos=[('woman',b) for b in ('','slim','athletic','muscular','curvy','stout','petite')]+[('man',b) for b in ('','slim','athletic','muscular','stout','petite')]
bolsa={}
def uno(k,l):                       # sin repetir hasta gastar la lista
    b=bolsa.setdefault(k,[]); 
    if not b: b.extend(l); R.shuffle(b)
    return b.pop()
u=lambda a,b,n=2:round(R.uniform(a,b),n)
lab=[]
for who,b in tipos:
    D=W if who=='woman' else M; n=uno('n'+who,D['nombres']); p=[]
    p.append('body '+(b+' ' if b else '')+'skin='+uno('s',['#fdeadb','#f8ddc6','#fbe3d2','#e8bd98','#d9a57c','#b87d56','#8d5a3c','#fdeadb','#f0cdb0']))
    p.append(f'head width={u(.96,1.04)} chin={u(.93,1.08)} cheeks={u(.95,1.05)} jaw={u(.95,1.07)} point={u(.2,.5)}'); p.append(f'nose size={u(.8,1.2)}'); p.append(f'mouth width={u(.85,1.25)}')
    p.append('eyes '+uno('e'+who,D['eyes'])); p.append('iris '+uno('i',iris))
    h=R.random(); natural=R.random()<.5; h=R.choice((.03,.06,.08,.10)) if natural else h; s,v=(u(.35,.7),u(.18,.85)) if natural else (u(.25,.6),u(.35,.92))
    p.append(f"hair {uno('h'+who,D['hair'])} color={hx(h,s,v)} tips={hx(h+R.uniform(-.09,.09),s*.8,min(1,v+.18))} seed={R.randint(1,99)}")
    p.append(f"brows {uno('b'+who,D['brows'])} tilt={u(-4,4,1)}")
    a=uno('c',[i/13 for i in range(13)]); main=hx(a,u(.12,.6),u(.35,.95)); second=hx(a+R.choice((.08,.5,.58)),u(.2,.5),u(.2,.45)); acc=hx(a+R.choice((.08,.45,.55)),u(.4,.65),u(.6,.9))
    top=uno('t','shirt tshirt sweater hoodie blazer'.split()); bot=uno('p'+who,['pants','shorts','skirt'] if who=='woman' else ['pants','pants','shorts'])
    p.append(f'wear {top} color={main} trim={acc}'); p.append(f'wear {bot} color={second}'+(f" pattern={R.choice(['plain','plaid','stripes','hem'])}" if bot=='skirt' else ''))
    if top in('shirt','sweater','blazer'): k=R.choice(['bow','tie','no_neckwear'] if who=='woman' else ['tie','no_neckwear']); p.append('wear '+k+('' if k=='no_neckwear' else f' color={acc}'))
    if top in('tshirt','hoodie') and R.random()<.3: p.append(f'wear scarf color={acc}')
    if bot!='pants': p.append(f"wear socks height={R.choice(['ankle','knee','tights'] if who=='woman' else ['ankle','knee'])} color={R.choice(['#f6f6f6','#26262e',second])}")
    p.append(f"wear {uno('z','loafers sneakers boots'.split())} color={hx(R.choice((.05,.07,a)),u(.2,.7),u(.18,.8))}")
    if R.random()<.3: p.append('wear glasses')
    pose=uno('o'+who,('relaxed stand casual wave hips peace walk' if who=='woman' else 'relaxed stand casual strong wave walk').split()); face=R.choice(['calm','calm','relaxed','surprised','angry','sad','happy'])
    if b=='stout' and pose=='hips': pose='casual'   # las manos entran en la ropa ancha
    lab.append(f"{n.lower()} {who} pose={pose} face={face} | "+' | '.join(p)); 
    def call(c):
        w=c.split(); a=[f'"{x}"' if '=' not in x else (lambda k,v:f'{k}="{v}"' if not v.replace('.','').replace('-','').isdigit() else x)(*x.split('=')) for x in w[1:]]; return f"{w[0]}({', '.join(a)})"
    open(f'{S}/azar/{n.lower()}.sculta','w').write(f'{n.lower()} = character("{who}", [\n'+''.join(f'  {call(c)},\n' for c in p)+f'], pose="{pose}", face="{face}")\n')
open(S+'/lab/azar.txt','w').write('\n'.join(lab)+'\n'); print('\n'.join(lab))
