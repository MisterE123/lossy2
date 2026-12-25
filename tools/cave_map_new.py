# map and measures of the trial cave map: python tools/cave_map_new.py <folder> 7 18 3   (n7.txt ... from `lossy2 chart --new 1`)
import sys,math,collections,statistics as st
from PIL import Image,ImageDraw,ImageFont
S=sys.argv[1]; col=[(70,150,255),(255,170,60),(120,220,120),(230,110,170)]; f=ImageFont.truetype('arial.ttf',26)
def ang(a,b): return abs((a-b+math.pi)%(2*math.pi)-math.pi)
for s in sys.argv[2:]:
    R=[];H=[]
    for l in open(f'{S}/n{s}.txt'):
        q=l.split()
        if q[0]=='C': C=tuple(map(float,q[1:4]))
        elif q[0]=='R': R.append(dict(s=int(q[2]),pv=q[3],a=q[4],b=q[5],p=[tuple(map(float,x.split(','))) for x in q[6:]]))
        elif q[0]=='H': H.append(dict(w=q[1],s=int(q[2]),pv=q[3],p=tuple(map(float,q[4:7])),r=float(q[7]),h=float(q[8])))
    # places where only two runs meet (borders of regions) are no junctions
    at=collections.defaultdict(list); [at[k].append(e) for e in R for k in (e['a'],e['b'])]
    for k,v in list(at.items()):
        if len(v)!=2 or v[0] is v[1]: continue
        x,y=v; px=x['p'] if x['b']==k else x['p'][::-1]; py=y['p'] if y['a']==k else y['p'][::-1]; n=dict(s=x['s'],pv=x['pv'],a=x['a'] if x['b']==k else x['b'],b=y['b'] if y['a']==k else y['a'],p=px+py[1:])
        for m in (x,y): R=[e for e in R if e is not m]
        R.append(n)
        for m in (n['a'],n['b']): at[m]=[n if (e is x or e is y) else e for e in at[m]]
        at[k]=[]
    T=[sum(math.dist(a[:3],b[:3]) for a,b in zip(e['p'],e['p'][1:])) for e in R]; L=[math.dist(e['p'][0][::2][:2],e['p'][-1][::2][:2]) for e in R]
    q=sorted(T); print(f'seed {s}: {len(R)} runs, {sum(T)/1000:.1f} km; length median {st.median(T):.0f} m, spread {st.pstdev(T)/st.mean(T):.2f}, 10-90 % {q[len(q)//10]:.0f}-{q[len(q)*9//10]:.0f}, longest {q[-1]:.0f}; along/straight {st.median([t/l for t,l in zip(T,L) if l>5]):.2f}')
    deg=collections.defaultdict(list)
    for e in R:
        for k,p in ((e['a'],e['p']),(e['b'],e['p'][::-1])):
            z=p[min(3,len(p)-1)]; deg[k].append(math.atan2(z[2]-p[0][2],z[0]-p[0][0]))
    ks=[len(v) for v in deg.values()]; to=[t/l for t,l in zip(T,L) if l>1]; print(f'  AGAINST 31 REAL CAVES (middle half): mean length {st.mean(T):.0f} (31-71); spread of length {st.pstdev(T)/st.mean(T):.2f} (1.10-1.60); winding {st.mean(to):.2f} (1.21-1.38); ways per place {st.mean(ks):.2f} (2.02-2.26); its spread {st.pstdev(ks)/st.mean(ks):.2f} (0.47-0.55)')
    print('  ways per place',dict(sorted(collections.Counter(len(v) for v in deg.values()).items()))); a=[math.degrees(min(ang(x,y) for i,x in enumerate(v) for y in v[:i])) for v in deg.values() if len(v)==3]; print(f'  smallest angle where three meet: median {st.median(a):.0f}')
    for n in range(4):
        P=[h['p'] for h in H if h['s']==n]
        if len(P)>5: nn=[min(math.dist(a[::2],b[::2]) for b in P if b is not a) for a in P]; print(f'  stage {n}: {len(P)} rooms, nearest {st.mean(nn):.0f} m, spread {st.pstdev(nn)/st.mean(nn):.2f}; Clark-Evans {st.mean(nn)*2*math.sqrt(len(P)/(2*C[2])**2):.2f}')
    print('  rooms',collections.Counter(h['w'] for h in H).most_common(),'radius',[round(x,1) for x in st.quantiles([h['r'] for h in H],n=10)][::4]); w=[p[3] for e in R for p in e['p']]; h=[p[4] for e in R for p in e['p']]; print('  half width',[round(x,2) for x in st.quantiles(w,n=20)][::3],'height',[round(x,2) for x in st.quantiles(h,n=20)][::3])
    wh=[2*a/b for a,b in zip(w,h)]; print(f'  width/height: median {st.median(wh):.2f} (real: over 1.6, vadose caves 0.6)')
    # can one get everywhere? two ways join where their hollows overlap
    B=collections.defaultdict(list); par={}
    def root(x):
        while par[x]!=x: par[x]=par[par[x]]; x=par[x]
        return x
    for i,e in enumerate(R):
        par[i]=i
        for p in e['p']: B[(int(p[0]//8),int(p[2]//8))].append((i,p))
    for (x,z),v in B.items():
        near=[q for a in (-1,0,1) for b in (-1,0,1) for q in B.get((x+a,z+b),())]
        for i,p in v:
            for j,q in near:
                if i<j and root(i)!=root(j) and p[1]<q[1]+q[4] and q[1]<p[1]+p[4] and math.dist((p[0],p[2]),(q[0],q[2]))<p[3]+q[3]: par[root(i)]=root(j)
    tot=collections.Counter()
    for i,e in enumerate(R): tot[root(i)]+=sum(math.dist(a[:3],b[:3]) for a,b in zip(e['p'],e['p'][1:]))
    v=[x for _,x in tot.most_common(4)]; print(f'  joined inside this window: {v[0]/sum(tot.values()):.0%} in one piece, next pieces {[round(x) for x in v[1:]]} m')
    g=[abs(b[1]-a[1])/max(.1,math.dist(a[::2][:2],b[::2][:2])) for e in R for a,b in zip(e['p'],e['p'][1:])]; g.sort(); print(f'  slope: 99 % under {g[int(len(g)*.99)]:.2f}, steepest {g[-1]:.1f}; low (under 0.9 m high) {sum(x<.9 for x in h)/len(h):.0%}, stoop (under 1.6) {sum(x<1.6 for x in h)/len(h):.0%}')
    Z=1700;k=Z/2/C[2]; im=Image.new('RGB',(Z,Z),(18,18,20)); d=ImageDraw.Draw(im); X=lambda p:((p[0]-C[0]+C[2])*k,(p[2]-C[1]+C[2])*k)
    for n in range(4):
        for h in H:
            if h['s']==n: x,y=X(h['p']); r=h['r']*k; d.ellipse([x-r,y-r,x+r,y+r],fill=tuple(v*3//4 for v in col[n]))
        for e in R:
            if e['s']==n:
                for a,b in zip(e['p'],e['p'][1:]):
                    r=max(1,(a[3]+b[3])*k/2); u,v=X(a),X(b); d.line([u,v],fill=col[n],width=int(max(2,2*r))); r>2 and d.ellipse([v[0]-r,v[1]-r,v[0]+r,v[1]+r],fill=col[n])
    d.rectangle([0,0,800,44],fill=(0,0,0)); d.text((10,8),f'Trial map, seed {s}, {2*C[2]:.0f} m across. Blue youngest, green oldest',font=f,fill=(255,255,255)); d.line([(Z-50*k-20,Z-24),(Z-20,Z-24)],fill=(255,255,255),width=5); d.text((Z-50*k-20,Z-60),'50 m',font=f,fill=(255,255,255)); im.save(f'{S}/trial{s}.png')
