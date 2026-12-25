# a map in space to turn with the mouse, one page, needs nothing else: python tools/cave_3d.py <game program> <seed> <out.html> [kind ...]
# asks the game's own trial generator for blocks of 400 m and puts them into the page
import sys,os,re,subprocess,json,concurrent.futures as cf
exe,seed,out=os.path.abspath(sys.argv[1]),*sys.argv[2:4]; want=sys.argv[4:]
def chart(half,at=None): return subprocess.run([exe,'chart','--scene','caverns','--seed',seed,'--half',str(half),'--new','1'],capture_output=True,text=True,env={**os.environ,**({'LOSSY_AT':'%d,%d'%at} if at else {'LOSSY_LANDS':'1'})}).stdout.splitlines()
src=open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','src','scenes','caverns_make.rs'),encoding='utf8').read(); src=src[src.index('pub enum Prov {')+15:]; KIND=re.findall(r'\b([A-Z][a-z]+)\b(?=\s*[,}])',re.sub(r'///[^\n]*','',src[:src.index('}')+1]))
# caves that are one kind by birth but another to look at
OWN={'braid drowned by the risen sea':'Flooded coast','spring cave, mostly under water':'Flooded spring','cold trap: old halls filled with ice':'Ice in limestone','melt river under a glacier':'Glacier','crevasses':'Glacier','net on the crest of a fold, long ways behind':'Maze like Hamilton'}
L={}
for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','refs','speleothems','0_LIST.md'),encoding='utf8'):
    if l.startswith('## '): g=re.sub(r' \(\d+\)$','',l[3:].strip())
    elif l.startswith('| ') and not l.startswith('| form'):
        c=[x.strip() for x in l.strip().strip('|').split('|')]; r=c[3].lower(); v=[g,c[1],c[2],next((i for i,k in enumerate(('very rare','rare','uncommon','common')) if r.startswith(k)),2)]; L[c[0]]=v; L.setdefault(re.sub(r' \([^()]*\)$','',c[0]),v)
N={}
K=[l.split() for l in chart(4000) if l[:2]=='K ']; seen={}; NAME=lambda q:OWN.get(' '.join(q[5:]),q[3])
for q in sorted(K,key=lambda q:float(q[1])**2+float(q[2])**2): seen.setdefault(NAME(q),q)
def block(q):
    x,z=float(q[1]),float(q[2]); mine=q[3]; o=dict(name=NAME(q),lay=' '.join(q[5:]),wet=float(q[4]),R=[],H=[],F=[],T=[],B=[],S=[])
    for l in chart(200,(x,z)):
        q=l.split(); i=lambda v,k=10:round(float(v)*k)
        if q[0]=='C': cx,cz=float(q[1]),float(q[2])
        elif q[0]=='R':
            v=[]; keep=[]; was=(int(q[2]),v,[max(abs(float(t.split(',')[0])-cx),abs(float(t.split(',')[2])-cz))<200 for t in q[6:]])
            for p in (list(map(float,t.split(','))) for t in q[6:]):
                if max(abs(p[0]-cx),abs(p[2]-cz))<200: keep.append([round((p[0]-cx)*10),round(p[1]*10),round((p[2]-cz)*10),round(p[3]*20),round(p[4]*10),round(p[6]*10),round(p[7]*10),int(p[8]),round(p[9]*10),int(p[10]==KIND.index(mine)),round(p[11]*10),round(p[12]*10),int(p[13]),round(p[14]*100)])
                elif keep: v.append(keep); keep=[]
            if keep: v.append(keep)
        elif q[0]=='G': # the same pieces as the way before
            gs=[]; keep=[]
            for t,inn in zip(q[1:],was[2]):
                if inn: keep.append([] if t=='0' else [int(a)*2+(b=='+') for a,b in re.findall(r'(\d+)([+-])',t)])
                elif keep: gs.append(keep); keep=[]
            if keep: gs.append(keep)
            o['R']+=[[was[0],k,h] for k,h in zip(was[1],gs) if len(k)>1]
        elif q[0]=='N': N[int(q[1])]=l.split(' ',2)[2]
        elif q[0]=='H': o['H'].append([q[1],int(q[2]),i(float(q[4])-cx),i(q[5]),i(float(q[6])-cz),i(q[7]),i(q[8]),i(q[9]),i(q[10],100),i(q[11],100),int(q[3]==mine)])
        elif q[0]=='B': o['B'].append([i(float(q[1])-cx),i(float(q[2])-cz),i(q[3])]+[i(t) for t in q[4:]])
        elif q[0]=='S': o['S'].append([i(float(q[1])-cx),i(float(q[2])-cz),i(q[3]),i(q[4]),i(q[5])])
        elif q[0]=='F': o['F'].append([int(q[1]),i(float(q[3])-cx),i(float(q[4])-cz),i(q[5]),i(q[6]),[int(t) for t in q[7:]]])
        elif q[0]=='T': o['T'].append([i(t) for t in q[1:]])
    return o
pick=[seen[k] for k in (want or ['Flooded coast','Flooded spring','Sea','River','Shafts','Plateau','Hypogene','Maze','Maze like Hamilton','Bedding','Sandstone','Lava','Glacier','Ice in limestone','Marble','Gypsum']) if k in seen]
with cf.ThreadPoolExecutor(3) as ex: B=list(ex.map(block,pick))
open(out,'w',encoding='utf8').write(open(os.path.join(os.path.dirname(__file__),'cave_3d.html'),encoding='utf8').read().replace('/*DATA*/[]',json.dumps(B,separators=(',',':'))).replace('/*FORMS*/[]',json.dumps([[N[k]]+L[N[k]] for k in sorted(N)],separators=(',',':'),ensure_ascii=False))); print(out,os.path.getsize(out)//1024,'KB',[b['name'] for b in B])
