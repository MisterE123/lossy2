# the countries and layouts of the trial cave map: python tools/cave_kinds.py <chart file> <out folder>   (chart file from `lossy2 chart --new 1 --half 1300`)
# writes kinds_map.png (where which kind lies), kinds_layouts.png (one piece of every layout, all at one scale), kinds_side.png (cuts seen from the side); prints measures by layout and how far one walks to new kinds
import sys,math,heapq,collections,statistics as st
from PIL import Image,ImageDraw,ImageFont
K=[];R=[];H=[]
for l in open(sys.argv[1]):
    q=l.split()
    if q[0]=='C': cx,cz,half=map(float,q[1:4])
    elif q[0]=='K': K.append((float(q[1]),float(q[2]),q[3],' '.join(q[5:])))
    elif q[0]=='R': R.append((int(q[2]),q[3],q[4],q[5],[tuple(map(float,x.split(','))) for x in q[6:]]))
    elif q[0]=='H': H.append((q[1],int(q[2]),float(q[4]),float(q[5]),float(q[6]),float(q[7]),float(q[8])))
F=lambda n: ImageFont.truetype('arial.ttf',n); C=dict(Plateau=(120,200,120),River=(70,150,255),Maze=(255,120,90),Hypogene=(220,130,255),Shafts=(120,220,230),Bedding=(255,200,80),Gypsum=(240,240,150),Marble=(235,235,240),Lava=(200,70,50),Ice=(150,190,255),Sandstone=(215,150,80),Sea=(40,200,190))
S=[(70,150,255),(255,170,60),(120,220,120),(230,110,170)]
near=lambda x,z:min(K,key=lambda k:(k[0]-x)**2+(k[1]-z)**2)
# 1 where which kind lies
Z=1600;k=Z/2/half; im=Image.new('RGB',(Z,Z),(18,18,20)); d=ImageDraw.Draw(im)
for s,pv,a,b,p in R:
    for u,v in zip(p,p[1:]): d.line([((u[0]-cx+half)*k,(u[2]-cz+half)*k),((v[0]-cx+half)*k,(v[2]-cz+half)*k)],fill=C[pv],width=max(1,round((u[3]+v[3])*k)))
for x,z,kd,n in K:
    X,Y=(x-cx+half)*k,(z-cz+half)*k
    if 0<X<Z-60 and 0<Y<Z-30:
        for i,t in enumerate((kd,n)): f=F(24 if i==0 else 14); w=d.textlength(t,font=f); d.rectangle([X-w/2-3,Y-14+i*27,X+w/2+3,Y+12+i*22],fill=(0,0,0)); d.text((X-w/2,Y-14+i*27),t,font=f,fill=C[kd])
im.save(sys.argv[2]+'/kinds_map.png')
# 2 a piece of every layout: 330 m, middle of a country
one={}
for q in sorted(K,key=lambda q:max(abs(q[0]-cx),abs(q[1]-cz))):
    if max(abs(q[0]-cx),abs(q[1]-cz))<half-165: one.setdefault((q[2],q[3]),q)
T=330;W=9;hh=-(-len(one)//W); im=Image.new('RGB',(W*(T+8),hh*(T+44)),(0,0,0)); d=ImageDraw.Draw(im)
for i,(kd,n) in enumerate(sorted(one)):
    x,z,_,_=one[(kd,n)]; t=Image.new('RGB',(T,T),(24,24,27)); e=ImageDraw.Draw(t); P=lambda p:(p[0]-x+T/2,p[2]-z+T/2)
    for g in range(4):
        for h in H:
            if h[1]==g and abs(h[2]-x)<T/2+15 and abs(h[4]-z)<T/2+15: a,b=P(h[2:5]); e.ellipse([a-h[5],b-h[5],a+h[5],b+h[5]],fill=tuple(c*3//4 for c in S[g]))
        for s,pv,_,_,p in R:
            if s==g and any(abs(q[0]-x)<T/2+20 and abs(q[2]-z)<T/2+20 for q in p[::4]+p[-1:]):
                for u,v in zip(p,p[1:]): e.line([P(u),P(v)],fill=S[g],width=max(1,round(u[3]+v[3])))
    X,Y=(i%W)*(T+8),(i//W)*(T+44); im.paste(t,(X,Y+40)); d.text((X+4,Y+1),kd,font=F(19),fill=C[kd]); d.text((X+4,Y+21),n,font=F(14),fill=(225,225,225))
im.save(sys.argv[2]+'/kinds_layouts.png')
# 3 from the side: the ways of a band 40 m deep, floor and roof
rows=[c for c in one if c[1] in('branches of a buried river','shafts and their drains','rooms run together, dying arms','gorge on one great crack','braid on one bed')][:5]
im=Image.new('RGB',(1600,330*len(rows)),(24,24,27)); d=ImageDraw.Draw(im); q4=1600/300
for i,c in enumerate(rows):
    x,z,_,_=one[c]; ys=[p[1] for r in R for p in r[4] if abs(p[0]-x)<150 and abs(p[2]-z)<20]; lo=min(ys or [0])-4; Y=lambda y:(i+1)*330-16-(y-lo)*q4
    for s,pv,_,_,p in R:
        for u,v in zip(p,p[1:]):
            if abs(u[0]-x)<150 and abs(u[2]-z)<20 and abs(u[0]-v[0])<9: a,b=(u[0]-x+150)*q4,(v[0]-x+150)*q4; d.polygon([(a,Y(u[1])),(b,Y(v[1])),(b,Y(v[1]+v[4])),(a,Y(u[1]+u[4]))],fill=S[s]); d.line([(a,Y(u[1])),(b,Y(v[1]))],fill=(255,255,255),width=2)
    d.rectangle([0,i*330,1600,i*330+30],fill=(0,0,0)); d.text((8,i*330+4),f'{c[0]}: {c[1]} (300 m long, 40 m deep band, true heights; white = floor)',font=F(19),fill=(255,255,255))
im.save(sys.argv[2]+'/kinds_side.png')
# measures by layout
def lab(p): q=p[len(p)//2]; n=near(q[0],q[2]); return n[2],n[3]
B=collections.defaultdict(list); [B[lab(r[4])].append(r) for r in R]
print(f'{len(B)} layouts seen, {len({b[0] for b in B})} kinds; km per hectare | mean length | winding | ends share | rings per 100 junctions | one-direction (0 none, 1 all) | width | height')
for c in sorted(B):
    v=B[c]; L=[sum(math.dist(a[:3],b[:3]) for a,b in zip(r[4],r[4][1:])) for r in v]; D=[max(1,math.dist(r[4][0][:3],r[4][-1][:3])) for r in v]; g=collections.Counter(e for r in v for e in r[2:4]); n3=sum(x>2 for x in g.values()) or 1
    cc=ss=0
    for r in v:
        for a,b in zip(r[4],r[4][1:]): t=math.atan2(b[2]-a[2],b[0]-a[0]); m=math.hypot(b[2]-a[2],b[0]-a[0]); cc+=m*math.cos(2*t); ss+=m*math.sin(2*t)
    P=[p for r in v for p in r[4]]; n=sum(1 for q in K if q[2:]==c and max(abs(q[0]-cx),abs(q[1]-cz))<half) or 1
    print(f'{c[0]:9}{c[1]:42}{sum(L)/1000/n/18.5:5.2f} {st.mean(L):5.0f} {st.mean(a/b for a,b in zip(L,D)):6.2f} {sum(x==1 for x in g.values())/len(g):5.0%} {100*(len(v)-len(g)+len(g)*.03)/n3:6.0f} {math.hypot(cc,ss)/sum(L):6.2f} {2*st.mean(p[3] for p in P):6.1f} {st.mean(p[4] for p in P):5.1f}')
# walking: ways join at shared ends, or where their hollows overlap
N=[];A=collections.defaultdict(list);ends=collections.defaultdict(list);cell=collections.defaultdict(list)
for r in R:
    b=len(N); N+=r[4]
    for i in range(len(r[4])-1): w=math.dist(r[4][i][:3],r[4][i+1][:3]); A[b+i].append((b+i+1,w)); A[b+i+1].append((b+i,w))
    ends[r[2]].append(b); ends[r[3]].append(len(N)-1)
for v in ends.values():
    for x in v[1:]: A[v[0]].append((x,0.)); A[x].append((v[0],0.))
for i,p in enumerate(N): cell[(p[0]//7,p[2]//7)].append(i)
for (x,z),v in cell.items():
    o=[q for a in(0,1) for b in(-1,0,1) if (a,b)>=(0,0) or a for q in cell.get((x+a,z+b),())]
    for i in v:
        p=N[i]
        for j in o:
            q=N[j]
            if abs(i-j)>6 and p[1]<q[1]+q[4] and q[1]<p[1]+p[4] and (p[0]-q[0])**2+(p[2]-q[2])**2<(p[3]+q[3])**2: w=math.dist(p[:3],q[:3]); A[i].append((j,w)); A[j].append((i,w))
kind=[None]*len(N)
def kd(i):
    if kind[i] is None: kind[i]=near(N[i][0],N[i][2])[2:]
    return kind[i]
inn=[i for i in range(0,len(N),max(1,len(N)//4000)) if max(abs(N[i][0]-cx),abs(N[i][2]-cz))<half*.35]; F2=[];F4=[];stuck=0;step=[]
for a in inn[::max(1,len(inn)//24)][:24]:
    dist={a:0.};h=[(0.,a)];seen={}
    while h:
        w,i=heapq.heappop(h)
        if w>dist[i]: continue
        seen.setdefault(kd(i)[0],w)
        if len(seen)==5: break
        for j,l in A[i]:
            if w+l<dist.get(j,1e9): dist[j]=w+l; heapq.heappush(h,(w+l,j))
    v=sorted(seen.values()); 
    if len(v)<5: stuck+=1
    else: F2.append(v[1]);F4.append(v[4])
print(f'walking from {len(F2)+stuck} places in the middle: {stuck} cannot get to five kinds inside the map; to the second kind {st.median(F2):.0f} m (longest {max(F2):.0f}), to the fifth {st.median(F4):.0f} m (longest {max(F4):.0f})')
