"""Two rooms joined by a flooded passage. The columns know a roof: over it water stands in a narrow slot (Preissmann) that is EPS of the cell wide, so the same step carries free and full water.
Against the pipe law for the same friction: how the levels come together, how much water the slots hold at the most, whether anything is lost. And a pocket of shut-in air (Boyle) that pushes back."""
import numpy as np
G=9.81; N2=0.0016
def run(eps,dx=.32,hz=60,trap=False,secs=240):
    dt=1/hz; n=100; bed=np.zeros(n); roof=np.full(n,1e9); a,b=40,70; roof[a:b]=1.0; ar=np.ones(n)  # rooms 12.8 m and 9.6 m long, passage 9.6 m, 1 m high; all 1 m wide
    v=np.where(np.arange(n)<a,4.0,np.where(np.arange(n)>=b,1.2,1.0)); u=np.zeros(n); V0=v.sum()*dx; rec=[]; slotmax=0
    top=5.0 if trap else None; air0=(top-1.2)*(n-b)*dx if trap else 0
    for i in range(int(secs*hz)):
        room=roof-bed; full=v>room; head=bed+np.where(full,room+(v-room)/eps,v); dep=np.minimum(v,room)
        if trap: air=max((top*(n-b)-v[b:].sum())*dx,1e-3); pa=10.3*(air0/air-1.0); head[b:]+=pa
        hf=np.minimum(np.minimum(dep[:-1],dep[1:]),1e9); d=head[1:]-head[:-1]
        hf=np.maximum(np.minimum(np.maximum(dep[:-1]+bed[:-1],dep[1:]+bed[1:]),np.minimum(roof[:-1],roof[1:]))-np.maximum(bed[:-1],bed[1:]),0)
        # the wave speed that a step can carry is all the push that counts
        w=u[:-1]-G*dt/dx*d; R=np.where((roof[:-1]<1e8)|(roof[1:]<1e8),hf/2,hf); w/=1+dt*G*N2*np.abs(w)/np.maximum(R,.01)**1.333
        # losses at mouths (sudden widening): one velocity head
        for q in (a-1,b-1): w[q]/=1+dt/dx*abs(w[q])*0.75
        u[:-1]=w; q=u[:-1]*hf*dt/dx; v[:-1]-=q; v[1:]+=q
        slotmax=max(slotmax,(np.maximum(v[a:b]-1,0)).sum()*dx)
        if i%hz==0: rec.append((v[:a].mean(),v[b:].mean(),u[(a+b)//2]))
    return np.array(rec),abs(v.sum()*dx-V0)/V0,slotmax
def exact(secs=240,trap=False):
    h1,h2,u,dt=4.0,1.2,0.0,1e-3; L=9.6; o=[]
    for i in range(int(secs/dt)):
        if i%1000==0:o.append((h1,h2,u))
        p=10.3*(3.8/(5.0-h2)-1) if trap else 0
        u+=dt/(L+0.0)*(G*(h1-h2-p)-u*abs(u)*(G*N2*L/.5**1.333+1.5)); h1-=u*dt/12.8; h2+=u*dt/9.6
    return np.array(o)
for trap in (False,True):
    E=exact(trap=trap); print("a pocket of air over the far room" if trap else "open rooms"); print("   s:      ",[5,15,30,60,120]); print("   pipe law:",[f"{E[s,0]:.2f}/{E[s,1]:.2f} {E[s,2]:+.2f}" for s in (5,15,30,60,120)])
    for eps in (1.0,.3,.1):
        try: R,l,m=run(eps,trap=trap); print(f"   slot {eps}:",[f"{R[s,0]:.2f}/{R[s,1]:.2f} {R[s,2]:+.2f}" for s in (5,15,30,60,120)],f"lost {l:.1e}, in the slots at most {m:.2f} m2 of 9.6")
        except FloatingPointError: print("bad")
