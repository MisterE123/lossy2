"""The licence texts of all libraries that are built into the program, in one file.  python tools/licences.py OUT.txt"""
import json,subprocess,sys,os,re
host=re.search(r'host: (\S+)',subprocess.run(['rustc','-vV'],capture_output=True,text=True).stdout)[1]
m=json.loads(subprocess.run(['cargo','metadata','--format-version','1','--locked','--filter-platform',host],capture_output=True,check=True).stdout); own=set(m['workspace_members']); out=[]; none=[]
# only what is linked: no test or build helpers
nodes={n['id']:n for n in m['resolve']['nodes']}; seen=set(); todo=[m['resolve']['root']]
while todo:
    i=todo.pop()
    if i in seen: continue
    seen.add(i); todo+=[d['pkg'] for d in nodes[i]['deps'] if any(k['kind'] is None for k in d['dep_kinds'])]
for p in sorted(m['packages'],key=lambda p:p['name']):
    if p['id'] not in seen or not p['source']: continue
    d=os.path.dirname(p['manifest_path']); f=sorted(x for x in os.listdir(d) if re.match(r'(licen[cs]e|copying|notice|unlicense)',x,re.I) and os.path.isfile(os.path.join(d,x)))
    out.append('='*80+f"\n{p['name']} {p['version']}   {p['license'] or ''}\n{p['repository'] or ''}\n"); 
    if not f: none.append(p['name'])
    for x in f: out.append(open(os.path.join(d,x),encoding='utf-8',errors='replace').read().strip()+'\n')
open(sys.argv[1],'w',encoding='utf-8').write('This program is built with these free libraries. Thank you.\n\n'+'\n'.join(out)); print(len(out),'pieces,',len(none),'libraries without a text of their own:',' '.join(none))
