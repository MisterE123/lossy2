# are the forms of the rule file in the list, and are the rare ones rare on the map? python tools/speleo_check.py [output of the test what_grows]
import re,sys,collections
L={}; g=''
for l in open('refs/speleothems/0_LIST.md',encoding='utf8'):
    if l.startswith('## '): g=re.sub(r' \(\d+\)$','',l[3:].strip())
    elif l.startswith('| ') and not l.startswith('| form'):
        c=[x.strip() for x in l.strip().strip('|').split('|')]; r=c[3].lower(); L[re.sub(r' \([^()]*\)$','',c[0]) if c[0] not in L else c[0]]=(g,next((i for i,k in enumerate(('very rare','rare','uncommon','common')) if r.startswith(k)),2))
W=[l.split(' | ')[0] for l in open('src/scenes/caverns_forms.txt',encoding='utf8') if ' | ' in l and l[0] not in '#/']
print(len(W),'forms have rules,',len(L),'are in the list; not in the list:',[w for w in W if w not in L]); print('twice:',[w for w,n in collections.Counter(W).items() if n>1])
no=[k for k in L if k not in W]; print(len(no),'without rules:',', '.join(no))
if len(sys.argv)>1:
    F={}
    for l in open(sys.argv[1],encoding='utf8'):
        if l.startswith('form '): n,gr,f,k=l[5:].strip().split('|'); F[n]=(float(f),int(k))
    for r,name in ((3,'common'),(2,'uncommon'),(1,'rare'),(0,'very rare')):
        v=sorted((F[n][0],F[n][1],n) for n in F if n in L and L[n][1]==r); m=v[len(v)//2]; print(f'{name}: {len(v)}, middle {m[0]:.3f} % of the points, {sum(x[0]==0 for x in v)} never;  most: '+', '.join(f'{n} {f:.2f}' for f,_,n in v[::-1][:9])+';  least: '+', '.join(f'{n} {f:.3f}' for f,_,n in v[:14]))
