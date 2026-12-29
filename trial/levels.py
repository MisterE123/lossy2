"""Do waves of every length go at their right speed when each grid level only has to carry what it can?
1) phase speed of the pressure scheme of shaders/flow.wgsl on one level, against omega^2 = g k tanh(kh)
2) a long wave in deep water runs through a finer patch: (cap) the patch alone with its capped depth, (split) the deep part of the flux and the long part of the push come from the parent level"""
import numpy as np
G=9.81
class Level:
    def __init__(s,n,dx,dt,h,cap,ring=False):
        s.n,s.dx,s.dt,s.ring=n,dx,dt,ring; s.h=np.broadcast_to(np.asarray(h,float),n).copy(); s.H=np.minimum(s.h,cap)
        s.eta=np.zeros(n); s.u=np.zeros(n); s.p=np.zeros((2,n)); s.ph=np.zeros((2,n))
        r=dx/np.maximum(s.H,dx); f=np.stack([1.54*r,4.5*r+0.108]); z=f*f; s.sp=np.minimum(0.35,3/(8+z)); s.spr=s.sp*z; s.da=0.18*np.sqrt(s.spr)
        w=np.maximum(1-0.55*dx/s.H,0); s.w=np.stack([np.minimum(w,0.82),np.maximum(w-0.82,0)])
    def lap(s,p):
        if s.ring: return np.roll(p,1,-1)+np.roll(p,-1,-1)-2*p
        q=np.pad(p,((0,0),(1,1)),'edge'); return q[:,2:]+q[:,:-2]-2*p
    def adv(s,p,o,e,ch): return p+(1-s.da)*(p-o)+s.spr*(e+0.5*ch-p)+s.sp*s.lap(p)+s.da*ch
    def head(s,e): return e+(s.w*(s.p-e)).sum(0)
    def step(s,own=None,push=0.0,flux=0.0,edge=None):
        # own: what of eta this level's own pressure acts on; push: acceleration from the parent; flux: extra flux at faces from the parent
        e=s.eta if own is None else own
        ph=s.adv(s.p,s.ph,e,0.0); hd=s.head(e)
        d=np.roll(hd,-1)-hd
        s.u=s.u-G*s.dt/s.dx*d+s.dt*push
        if not s.ring: s.u[-1]=0
        H=0.5*(s.H+np.roll(s.H,-1)); q=s.u*H+flux
        if edge is not None: q=edge(q)
        dq=q-np.roll(q,1)
        if not s.ring: dq[0]=q[0]
        ch=-s.dt/s.dx*dq; s.eta=s.eta+ch
        s.p,s.ph=s.adv(ph,s.p,e,ch if own is None else own*0+ch),ph
def speed(dx,dt,h,lam,cap=1e9):
    n=int(round(lam/dx)); m=max(1,int(np.ceil(64/n))); n*=m; k=2*np.pi/(n*dx/m); s=Level(n,dx,dt,h,cap,True); x=(np.arange(n)+.5)*dx; w=np.sqrt(G*k*np.tanh(k*h))
    s.eta=0.01*np.cos(k*x); s.u=0.01*G*k*np.tanh(k*h)/(k*h)/w*np.cos(k*(x+dx/2)-w*dt/2)*(h/min(h,cap)); s.p[:]=s.eta/(1+(k*h/np.array([[1.54],[4.5]]))**2); s.ph[:]=s.p
    T=2*np.pi/w; N=int(round(3*T/dt)); ph=[]
    for i in range(N): s.step(); ph.append(np.angle((s.eta*np.exp(-1j*k*x)).sum()))
    ph=np.unwrap(ph); a=N//4; return -np.polyfit(np.arange(a,N)*dt,ph[a:],1)[0]/k, w/k, abs((s.eta*np.exp(-1j*k*x)).mean())*2/0.01
print("1) phase speed, m/s: scheme, exact, amplitude left after 3 periods")
for dx,hz,cap in [(0.08,120,2.5),(0.32,60,10.),(1.28,30,40.)]:
    for h in [cap*0.02,cap*0.2,cap]:
        o=[]
        for lam in [8*dx,16*dx,32*dx,64*dx,128*dx]:
            c,e,a=speed(dx,1/hz,h,lam); o.append(f"{lam:6.2f} m: {c:5.2f} {e:5.2f} {a:4.2f}")
        print(f"  dx {dx} h {h:5.2f} |"," | ".join(o))
def patch(mode,h=10.,lam=28.,fine_from=60.,fine_to=80.):
    r=4; L=200.; dx=.32; dt=1/60; n=int(L/dx); P=Level(n,dx,dt,h,10.); a,b=int(fine_from/dx),int(fine_to/dx); F=Level((b-a)*r,dx/r,dt/2,h,2.5)
    k=2*np.pi/lam; w=np.sqrt(G*k*np.tanh(k*h)); xf=(np.arange(F.n)+.5)*F.dx+a*dx; xp=(np.arange(n)+.5)*dx; xe=(np.arange(F.n)+1)*F.dx+a*dx; xpe=(np.arange(n)+1)*dx
    A=0.5; rec=[]; ref=Level(n,dx,dt,h,10.); reff=[]; t=0
    m=np.minimum(np.arange(F.n),np.arange(F.n)[::-1])*F.dx; rim=np.clip(1-m/1.0,0,1)   # the outer metre is led to the parent
    N=int(14*2*np.pi/w/dt/2)
    for i in range(N):
        def drive(s):
            g=np.exp(-((xp-15)/6)**2); s.eta+=dt*2.5*g*(A*min(1,t/6)*np.cos(k*(xp-15)-w*t)-s.eta); 
        def absorb(s): q=np.clip((xp-150)/40,0,1); s.eta*=1-3*dt*q; s.u*=1-3*dt*q
        for s in (P,ref): drive(s); absorb(s)
        old=P.eta.copy(); uo=P.u.copy(); P.step(); ref.step()
        for j in range(2):
            f=(j+1)/2; ep=np.interp(xf,xp,old+(P.eta-old)*(j/2)); up=np.interp(xe,xpe,uo+(P.u-uo)*f)
            if mode=='split':
                acc=(np.interp(xe,xpe,P.u)-np.interp(xe,xpe,uo))/dt; F.step(own=F.eta-ep,push=acc,flux=up*(h-2.5))
                epn=np.interp(xf,xp,old+(P.eta-old)*f)
            else: F.step(); epn=np.interp(xf,xp,old+(P.eta-old)*f)
            F.eta+=(epn-F.eta)*rim*0.3; F.u+=(up*(1 if mode=='split' else h/2.5)-F.u)*rim*0.3
        if mode!='alone': P.eta[a+4:b-4]=F.eta.reshape(-1,r).mean(1)[4:-4]   # the parent holds the mean of its children
        t+=dt
        if t>N*dt*0.6: rec.append(F.eta.copy()); reff.append(np.interp(xf,xp,ref.eta))
    rec,reff=np.array(rec),np.array(reff); e=np.sqrt(((rec-reff)**2).mean()/(reff**2).mean()); return e, np.abs(rec).max(), np.abs(reff).max()
print("2) a 28 m wave in 10 m of water through a patch of 8 cm cells: error against no patch (rms, share of the wave), crest in the patch, crest without")
for m in ['cap','split']: print("  ",m,["%.3f"%v for v in patch(m)])
