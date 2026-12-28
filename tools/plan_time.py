# How long the planning of a place takes: the clock and the processor time, ahead of other work on the machine (above normal priority).
# python tools/plan_time.py A.exe,B.exe "x,y,z;x,y,z" [p]    the programs are test builds (cargo test --no-run) made with the same settings; p: also what each kind of work took
import subprocess,sys,os,re,ctypes,time
from ctypes import wintypes
S=os.path.dirname(os.path.abspath(__file__)); k=ctypes.windll.kernel32
def run(x,w,prof):
    e=dict(os.environ,SOFT='1',REACH_='26',WHEN=w); e.pop('PROF',None)
    if prof: e['PROF']='1'
    t=time.time(); p=subprocess.Popen([os.path.join(S,x),'planned','--nocapture'],env=e,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,creationflags=0x8000,text=True,errors='ignore'); o=p.communicate()[0]
    f=[wintypes.FILETIME() for _ in range(4)]; k.GetProcessTimes(int(p._handle),*[ctypes.byref(q) for q in f]); s=lambda q:((q.dwHighDateTime<<32)+q.dwLowDateTime)/1e7
    m=re.search(r'all ([\d.]+m?s)',o); print(f"{x:16} {w[:9]:9} all {m and m[1]:8} cpu {s(f[2])+s(f[3]):6.1f} s",flush=True)
    if prof: print('\n'.join(l[:420] for l in o.splitlines() if 'PROF ahead' in l),flush=True)
prof=len(sys.argv)>3
for w in sys.argv[2].split(';'):
    for x in sys.argv[1].split(','): run(x,w,prof)
