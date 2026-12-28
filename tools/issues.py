"""Opens an issue for every heading in .github/issues.md that has none of that title yet, open or closed. Run by GitHub (.github/workflows/issues.yml); `python tools/issues.py dry` only reads the list"""
import json,re,subprocess,sys,time
def gh(*a): return subprocess.run(['gh',*a],check=True,capture_output=True,text=True).stdout
L=[]; ADD=[]
for part in re.split(r'^## ',open('.github/issues.md',encoding='utf-8').read(),flags=re.M)[1:]:
    head,_,body=part.partition('\n')
    if re.fullmatch(r'#\d+',head.strip()): ADD.append((head.strip()[1:],body.strip())); continue
    m=re.fullmatch(r'(.*?) \[(.*)\]',head.strip()); assert m,head; L.append((m[1],[x.strip() for x in m[2].split(',')],body.strip()))
assert len({t for t,_,_ in L})==len(L),'two of the same title'
if sys.argv[1:]==['dry']: print(len(L),'issues,',len(ADD),'additions;',sorted({x for _,l,_ in L for x in l})); sys.exit()
have={i['title'] for i in json.loads(gh('issue','list','--state','all','--limit','2000','--json','title'))}
for l in sorted({x for _,l,_ in L for x in l}): gh('label','create',l,'--force')
for t,l,b in reversed(L):
    if t in have: continue
    print(gh('issue','create','--title',t,'--body',b or 'Noted while playing.',*[x for k in l for x in ('--label',k)]).strip(),t); time.sleep(2)
for n,b in ADD:
    if b not in [c['body'].replace('\r','').strip() for c in json.loads(gh('issue','view',n,'--json','comments'))['comments']]: print(gh('issue','comment',n,'--body',b).strip())
