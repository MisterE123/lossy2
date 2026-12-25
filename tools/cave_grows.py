# what grows in which kind of cave on the trial map, and in air or under water: python tools/cave_grows.py <chart file> ...
import sys,collections
F=[(l.split(' | ')[0],g) for g,l in (lambda L:[(L[1].__setitem__(0,l[2:].split(' :')[0]) or None,None) if l.startswith('# ') else (L[1][0],l) for l in L[0]])(([l for l in open('src/scenes/caverns_forms.txt',encoding='utf-8').read().splitlines() if l.strip() and not l.startswith('//')],['']))if l]
N=collections.defaultdict(collections.Counter); T=collections.Counter(); G=collections.defaultdict(collections.Counter)
for fn in sys.argv[1:]:
    K=[]; name={}; st=('limestone','limestone','sandstone bed','limestone','limestone','limestone','limestone','Gypsum','Marble','Lava','Ice','Sandstone'); pts=None
    for l in open(fn,encoding='utf-8'):
        q=l.split()
        if q[0]=='N': name[int(q[1])]=' '.join(q[2:])
        elif q[0]=='K': K.append((float(q[1]),float(q[2]),q[3],float(q[4])))
        elif q[0]=='R': pts=[tuple(map(float,x.split(','))) for x in q[6:]]; kind=q[3]
        elif q[0]=='G':
            for p,h in zip(pts,q[1:]):
                w='drowned' if p[9]>=p[4]-.05 else 'air'; c=min(K,key=lambda c:(c[0]-p[0])**2+(c[1]-p[2])**2)[3] if T else 0; s8=st[int(p[8])]; k=((s8 if s8!='limestone' else 'dry karst' if c<.3 else 'wet karst' if c>.65 else 'mid karst'),w); T[k]+=1; s=set()
                if h!='0':
                    for x in h.replace('+',' ').replace('-',' ').split(): N[k][int(x)]+=1; s.add(F[int(x)][1])
                for g in s: G[k][g]+=1
gs=list(dict.fromkeys(g for _,g in F)); ks=sorted(T)
print('share of points (%) with a form of each group'); print(' '*34+' '.join(f'{k[0][:5].strip()+("~" if k[1]!="air" else ""):>6}' for k in ks)); print(' '*34+' '.join(f'{T[k]:6}' for k in ks))
for g in gs: print(f'{g[:33]:34}'+' '.join(f'{100*G[k][g]/T[k]:6.1f}' if G[k][g] else '     .' for k in ks))
for k in ks:
    if k[1]!='air' or k[0] in('Ice','Lava','Sandstone','Gypsum'): print('\n'+k[0],k[1],T[k],'points:',', '.join(f'{F[i][0]} {100*n/T[k]:.1f}' for i,n in N[k].most_common(24)))
