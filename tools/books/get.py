import subprocess,os
ids={}
for l in open('/home/builder/books-raw/idx/gitberg/gitenberg/data/GITenberg_repo_list.tsv'):
    a=l.rstrip('\n').split('\t')
    if a[0].isdigit(): ids.setdefault(int(a[0]),a[1])
bad=[]
for l in open('works.txt'):
    n=int(l.split('|')[0]); out=f'../txt/{n}.txt'
    if os.path.exists(out): continue
    ok=False
    for s in ('-0','-8',''):
        u=f'https://raw.githubusercontent.com/GITenberg/{ids[n]}/master/{n}{s}.txt'
        r=subprocess.run(['curl','-sL','--max-time','60','-w','%{http_code}','-o',out+'.part',u],capture_output=True,text=True)
        if r.stdout=='200' and os.path.getsize(out+'.part')>5000: os.rename(out+'.part',out); print(n,s,os.path.getsize(out)); ok=True; break
    if not ok: bad.append((n,ids[n],r.stdout)); print('BAD',n,ids[n],r.stdout)
print(len(bad))
