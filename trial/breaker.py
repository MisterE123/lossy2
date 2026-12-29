"""Does the kind of breaker follow from the columns alone? Regular waves run up plane slopes. A crest is let go where its front rises faster than SHED*sqrt(g h);
what flies takes the crest's volume, at the speed of the crest. Told: Iribarren number, how far the lip flies against the wave's height (a spilling lip falls on its own front), share of the wave's energy that goes with it."""
import numpy as np, sys
G=9.81
def run(slope,H=1.2,T=7.0,h0=6.0,dx=0.16,hz=120,shed=0.5,secs=70,film=None):
    dt=1/hz; Lf=45.; L=Lf+h0/slope+ (6/ max(slope,.05)); n=int(L/dx); x=(np.arange(n)+.5)*dx; bed=np.where(x<Lf,-h0,-h0+(x-Lf)*slope); bed=np.minimum(bed,6.0)
    d=np.maximum(-bed,0.); eta=np.maximum(0,bed); dep=d.copy(); u=np.zeros(n)
    Hc=np.maximum(d,1e-3); r=dx/np.maximum(Hc,dx); f=np.stack([1.54*r,4.5*r+.108]); z=f*f; sp=np.minimum(.35,3/(8+z)); spr=sp*z; da=.06*np.sqrt(spr); w=np.maximum(1-.55*dx/Hc,0)*(d>.05); W=np.stack([np.minimum(w,.82),np.maximum(w-.82,0)]); p=np.zeros((2,n)); ph=p.copy()
    lap=lambda p:(lambda q:q[:,2:]+q[:,:-2]-2*p)(np.pad(p,((0,0),(1,1)),'edge')); adv=lambda p,o,e,c:p+(1-da)*(p-o)+spr*(e+.5*c-p)+sp*lap(p)+da*c
    om=2*np.pi/T; k=om/np.sqrt(G*h0)
    for _ in range(50): k=om*om/G/np.tanh(k*h0)
    c0=om/k; ev=[]; busy=np.zeros(n); parcels=[]; steep=np.zeros(n); lost=0
    for i in range(int(secs*hz)):
        t=i*dt; e=np.where(dep>1e-3,bed+dep,np.maximum(bed,0)*0+bed); s=np.where(dep>1e-3,e,0.0)
        lim=.4*np.maximum(d,.0); sig=np.clip(s,-lim,lim)
        ph=adv(p,ph,sig,0.); hd=e+(W*(p-sig)).sum(0)
        up=np.maximum(bed[:-1],bed[1:]); hf=np.maximum(np.maximum(e[:-1],e[1:])-up,0); wet=hf>1e-3
        du=np.zeros(n); um=np.roll(u,1); um[0]=0; q=u.copy(); q[:-1]*=hf; q[-1]=0; qm=.5*(q+np.roll(q,1)); qm[0]=0
        # momentum handed on with the volume
        fl=np.zeros(n); fl[1:]=np.where(qm[1:]>0,qm[1:]*u[:-1],qm[1:]*u[1:]); dv=np.zeros(n); dv[:-1]=(qm[1:]*u[:-1]-fl[1:]+fl[:-1]-qm[:-1]*u[:-1])
        u[:-1]+=np.where(wet,dt/dx*dv[:-1]/np.maximum(hf,.02)-G*dt/dx*np.clip(hd[1:]-hd[:-1],-1.5,1.5),0); u[:-1][~wet]=0; u[:-1]/=1+dt*G*.0004*np.abs(u[:-1])/np.maximum(hf,.02)**1.333; u[-1]=0
        a=np.exp(-((x-12)/6)**2)*min(1,t/8)
        dn=np.where(u>0,dep,np.roll(dep,-1)); dn[:-1]=np.minimum(dn[:-1],np.maximum(hf,0)); q=u*dn; q[-1]=0
        out=np.maximum(q,0)+np.maximum(-np.roll(q,1),0); g=np.minimum(1,dep*dx/np.maximum(out*dt,1e-9)); gi=np.where(q>0,g,np.roll(g,-1)); q=q*gi; qq=np.roll(q,1); qq[0]=0
        new=dep-dt/dx*(q-qq); tgt=H/2*np.cos(k*(x-12)-om*t); new+=dt*3*a*np.where(x<30,d+tgt-new,0); u+=dt*3*a*np.where(x<30,tgt*c0/h0*1.0-u,0)
        sb=np.exp(-((x)/3)**2); new+=dt*3*sb*(d-new); rate=(new-dep)/dt; ch=np.clip(np.where(new>1e-3,bed+new,0),-lim,lim)-sig; dep=new; p,ph=adv(ph,p,sig,ch),ph
        # ---- shedding
        if t>25:
            hh=np.maximum(dep,.02); F=rate/np.sqrt(G*np.maximum(d,.1)); act=(F>shed)&(d>.12)&(x>30)
            if act.any() :
                j=np.where(act)[0]; j=j[np.argmax(F[j])]
                if busy[max(0,j-int(2.5/dx)):j+int(2.5/dx)].max()<=0:
                    a0=j-int(3/dx); s2=bed+dep; cr=a0+np.argmax(s2[a0:j+1]); front=s2[j:min(j+int(4/dx),n)]; tr=max(front.min(),bed[j]); hc=s2[cr]-tr
                    # speed of the front from its own rate of rise and its slope
                    sl=max((s2[j-1]-s2[j+1])/(2*dx),.05); c=min(rate[j]/sl,1.3*np.sqrt(G*max(s2[cr]-bed[j],.1))); uc=u[cr]
                    ev.append((x[j],d[j],hc,c,uc,F[j],sl)); busy[max(0,j-int(6/dx)):]=1.5
        busy-=dt
    xi=slope/np.sqrt(H/(G*T*T/2/np.pi)); return xi,ev,x,bed,dep
if __name__=='__main__':
    print("slope  Iribarren | first breaking of each wave: depth, height of the front, crest speed c, water speed u at the crest, u/c, steepness of the front")
    for sl in (1/60,1/30,1/15,1/8,1/4,1/2):
        xi,ev,*_=run(sl,secs=60 if sl>1/40 else 80); e=np.array(ev)
        if len(e)==0: print(f"{sl:5.3f} {xi:5.2f} no breaking: it surges"); continue
        x0=np.sort(e[:,0]); m=e[e[:,0]<np.percentile(e[:,0],40)+2]; m=np.median(m,0); print(f"{sl:5.3f} {xi:5.2f} | {len(e):3d} events | depth {m[1]:.2f} front {m[2]:.2f} c {m[3]:.2f} u {m[4]:.2f} u/c {m[4]/m[3]:.2f} slope {m[6]:.2f} rate {m[5]:.2f}")
