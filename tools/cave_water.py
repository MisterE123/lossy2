# water and ways of the trial cave map: python tools/cave_water.py <chart file> ...   (chart file from `lossy2 chart --scene caverns --seed 7 --half 660 --new 1`)
# how much stands under water, how deep, whether the surface is level, how much is left to a walker who cannot swim, and how dense the ways lie
import sys,math,collections,statistics as st
for fn in sys.argv[1:]:
    R=[]
    for l in open(fn):
        q=l.split()
        if q[0]=='C': cx,cz,half=map(float,q[1:4])
        elif q[0]=='R': R.append((int(q[2]),q[3],q[4],q[5],[tuple(map(float,x.split(','))) for x in q[6:]]))
    seg=lambda p: sum(math.dist(a[:3],b[:3]) for a,b in zip(p,p[1:])); km=sum(seg(r[4]) for r in R)/1000
    print(f'{fn}: {km:.0f} km, {km/(2*half/1000)**2:.0f} km per square km; by age '+' '.join(f'{sum(seg(r[4]) for r in R if r[0]==s)/1000:.0f}' for s in range(4)))
    for s in range(4):
        P=[p for r in R if r[0]==s and r[1]!='Sea' for p in r[4]]; W=[p for p in P if p[6]>0]; D=sorted(p[9] for p in P if p[9]>.35); full=sum(p[9]>=p[4]-.05 for p in P)
        d=lambda f: D[int(len(D)*f)] if D else 0
        print(f'  age {s}: water at {len(W)/len(P):.0%} of points, deeper than 0.35 m at {len(D)/len(P):.0%} (middle {d(.5):.1f}, one in ten over {d(.9):.1f}, deepest {d(.999):.1f} m), over the head (1.5 m) {sum(x>1.5 for x in D)/len(P):.1%}, to the roof {full/len(P):.1%}')
    # how one gets on, and where each kind of place lies
    GO=['walk','stoop','crawl','sideways','scramble','too narrow']; every=[p for r in R if r[1]!='Sea' for p in r[4]]; sh=lambda P: ', '.join(f'{g} {sum(p[13]==k for p in P)/max(1,len(P)):.0%}' for k,g in enumerate(GO)); print('  how one goes: '+sh(every)); by=collections.defaultdict(list)
    for r in R: by[r[1]]+=r[4]
    for k,v in sorted(by.items()): print(f'    {k}: {sh(v)}; jagged (over 0.5) {sum(p[12]>.5 for p in v)/len(v):.0%}; fallen rock middle {st.median([p[11] for p in v if p[11]>.45] or [0]):.1f} m')
    L=((-1,.03,'bare'),(.03,.15,'sparse'),(.15,.4,'some'),(.4,.75,'main feature'),(.75,2,'taken over')); st8=['limestone']*7+['gypsum','marble','lava','ice','sandstone']; print('  how much of walls and roof is grown over:'); gr=collections.defaultdict(list)
    for p in every: gr[st8[int(p[8])]].append(p[14])
    for k,v in gr.items(): print(f'    {k}: '+', '.join(f'{n} {sum(a<=x<b for x in v)/len(v):.0%}' for a,b,n in L))
    run=[]; 
    for r in R:
        n=0
        for p in r[4]+[(0,)*15]:
            if p[14]>.75 and r[1] not in('Lava','Ice'): n+=2
            elif n: run.append(n); n=0
    if run: run.sort(); print(f'    taken over (no lava, no ice): {len(run)} stretches, middle {run[len(run)//2]} m, one in ten over {run[int(len(run)*.9)]} m, longest {run[-1]} m')
    x=[2*p[3]/p[4] for p in every]; print(f'  width/height: middle {st.median(x):.2f}, quarters {st.quantiles(x,n=4)[0]:.2f} to {st.quantiles(x,n=4)[2]:.2f}')
    # steps in the surface between neighbours where both stand in deep water
    J=[abs((a[1]+a[9])-(b[1]+b[9])) for r in R if r[1]!='Sea' for a,b in zip(r[4],r[4][1:]) if a[9]>.45 and b[9]>.45]
    if J: J.sort(); print(f'  surface between neighbours in pools: middle step {J[len(J)//2]*100:.1f} cm, 99 % under {J[int(len(J)*.99)]*100:.1f} cm')
    # one piece, for a body that can wade 1.3 m, and gets through 0.35 m of height
    for name,ok in(('all',lambda p:True),('no swimming',lambda p:p[9]<1.3 and p[4]-p[9]>.35),('for a body: no swimming, nothing too narrow',lambda p:p[13]!=5 and p[9]-p[11]<1.3 and p[4]-max(p[9],p[11])>.25)):
        par={}
        def root(x):
            while par.setdefault(x,x)!=x: par[x]=par[par[x]]; x=par[x]
            return x
        B=collections.defaultdict(list); T=collections.Counter(); L=[]; last=None
        for n,r in enumerate(R):
            last=None
            for k,p in enumerate(r[4]):
                i=(n,k)
                if not ok(p): last=None; continue
                if last: par[root(i)]=root(last[0]); L.append((i,math.dist(p[:3],last[1][:3])))
                last=(i,p); B[(p[0]//7,p[2]//7)].append((i,p))
                if k==0: par[root(i)]=root(r[2])
                if k==len(r[4])-1: par[root(i)]=root(r[3])
        for (x,z),v in B.items():
            o=[q for a in(0,1) for b in(-1,0,1) if a or b>=0 for q in B.get((x+a,z+b),())]
            for i,p in v:
                for j,q in o:
                    if p[1]<q[1]+q[4] and q[1]<p[1]+p[4] and (p[0]-q[0])**2+(p[2]-q[2])**2<(p[3]+q[3])**2: par[root(i)]=root(j)
        for i,l in L: T[root(i)]+=l
        v=T.most_common(4); print(f'  {name}: {sum(T.values())/1000:.0f} km, greatest piece {v[0][1]/sum(T.values()):.0%}, next {[round(x[1]) for x in v[1:]]} m')
