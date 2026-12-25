import sys,math,collections,statistics as st
from PIL import Image,ImageDraw,ImageFont
S=sys.argv[1]
def load(s):
    N={};E=[];C=None
    for l in open(f'{S}/c{s}.txt'):
        q=l.split()
        if q[0]=='C': C=(float(q[1]),float(q[2]),float(q[3]))
        elif q[0]=='N': N[q[1]]=dict(k=q[2],net=int(q[3]),pv=q[4],p=tuple(map(float,q[5:8])),r=float(q[8]),h=float(q[9]),d=int(q[10]))
        else: E.append(dict(w=q[2],net=int(q[3]),pv=q[4],a=q[5],b=q[6],s=[tuple(map(float,x.split(','))) for x in q[7:]]))
    return C,N,E
def ang(a,b): return abs((a-b+math.pi)%(2*math.pi)-math.pi)
out=[]
for s in (7,18,3):
    C,N,E=load(s); main=[e for e in E if e['a'] in N and e['b'] in N and e['net']>=0 and e['w']!='Slot' or (e['a'] in N and e['b'] in N and e['net']>=0)]
    L=[math.dist(e['s'][0][::2],e['s'][-1][::2]) for e in main]; T=[sum(math.dist(a[:3],b[:3]) for a,b in zip(e['s'],e['s'][1:])) for e in main]
    deg=collections.Counter(); dirs=collections.defaultdict(list)
    for e in main:
        for k,(p,q) in ((e['a'],(e['s'][0],e['s'][4])),(e['b'],(e['s'][-1],e['s'][-5]))): deg[k]+=1; dirs[k].append(math.atan2(q[2]-p[2],q[0]-p[0]))
    big=[n for n in N.values() if n['k']!='Pocket']; print(f'seed {s}: {len(big)} rooms, {len(main)} ways between rooms, {len(E)} ways in all')
    for net in range(3):
        P=[n['p'] for n in big if n['net']==net and n['k'] not in('Balcony',) and max(abs(n['p'][0]-C[0]),abs(n['p'][2]-C[1]))<290]
        if len(P)<8: continue
        nn=[min(math.dist(a[::2],b[::2]) for b in P if b is not a) for a in P]; print(f'  storey {net}: nearest room {st.mean(nn):.1f} m, spread {st.pstdev(nn)/st.mean(nn):.2f}; Clark-Evans {st.mean(nn)*2*math.sqrt(len(P)/580**2):.2f} (1 chance, 2.15 honeycomb)')
    q=sorted(L); print(f'  straight length: median {st.median(L):.0f} m, spread {st.pstdev(L)/st.mean(L):.2f}, 10-90 % {q[len(q)//10]:.0f}-{q[len(q)*9//10]:.0f} m; along/straight {st.mean(t/l for t,l in zip(T,L) if l>1):.2f}')
    dd=[v for v in deg.values()]; j=collections.Counter(dd); print('  ways per room:',dict(sorted(j.items())),f'mean {st.mean(dd):.2f}')
    small=[min(ang(a,b) for i,a in enumerate(v) for b in v[:i]) for v in dirs.values() if len(v)>=3]; print(f'  smallest angle at a junction: median {math.degrees(st.median(small)):.0f} deg')
    print('  rooms:',collections.Counter(n['k'] for n in big).most_common(9)); print('  ways:',collections.Counter(e['w'] for e in main).most_common())
col=[(70,150,255),(255,170,60),(120,220,120)]
C,N,E=load(7); Z=1700; k=Z/660; im=Image.new('RGB',(Z,Z),(18,18,20)); d=ImageDraw.Draw(im); X=lambda p:((p[0]-C[0]+330)*k,(p[2]-C[1]+330)*k)
for net in (0,1,2,-1):
    c=(200,80,200) if net<0 else col[net]
    for e in E:
        if e['net']==net:
            for a,b in zip(e['s'],e['s'][1:]): d.line([X(a),X(b)],fill=c,width=max(2,int((a[3]+b[3])*k)))
    for n in N.values():
        if n['net']==net: x,y=X(n['p']); r=n['r']*k; d.ellipse([x-r,y-r,x+r,y+r],fill=tuple(v*3//4 for v in c))
f=ImageFont.truetype('arial.ttf',26); d.rectangle([0,0,760,44],fill=(0,0,0)); d.text((10,8),'Cave map now, seed 7, 660 m across. Blue low, orange middle, green top',font=f,fill=(255,255,255)); d.line([(Z-50*k-20,Z-24),(Z-20,Z-24)],fill=(255,255,255),width=5); d.text((Z-50*k-20,Z-60),'50 m',font=f,fill=(255,255,255)); im.save(S+'/map_now.png')
