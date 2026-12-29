"""Run with python tools/wall.py suite FOLDER [lossy2.exe].
Use "ledge FOLDER [lossy2.exe]" in separate folders for the two builds.
Use "section PREFIX [PRIM]" then the wall command at the ledge to sample
the field or one primitive at 2 mm intervals. Read PREFIX.hits as float32
with shape (5,1500,8), from 8.5 m along the rays in section() order.
For an individual patch, prepare rays with PREFIX yaw pitch x y w h step,
run lossy2 wall --scene caves --seed SEED --pos X,Y,Z --out PREFIX,
then run this tool with PREFIX alone to audit. Requires numpy.
The optional --with shader directory on the Rust command (TIMED=1)
compares uninstrumented generation kernels instead of dumping cubes.
Set SHADERS to a directory containing the old cover.wgsl for the baseline.
Use "compare BEFORE AFTER" on two audited prefixes to compare by direction.
Use "centers PREFIX" to prepare the 6 mm slice around pixel (354,610),
then run the wall command at the reported eye and use "read-centers PREFIX".
"""
import sys
from pathlib import Path
from math import sin,cos,tan,radians
import numpy as np

def prepare(a, b, x, y, w, h, step):
    Y,X=np.mgrid[y:y+h:step,x:x+w:step]
    f=np.array([-sin(a)*cos(b),sin(b),-cos(a)*cos(b)])
    r=np.array([cos(a),0,-sin(a)])
    u=np.cross(r,f)
    s=tan(radians(31))/450
    d=f+(X.ravel()[:,None]-799.5)*s*r-(Y.ravel()[:,None]-449.5)*s*u
    d/=np.linalg.norm(d,axis=1)[:,None]
    return np.column_stack((d,X.ravel(),Y.ravel(),np.zeros_like(d))).astype('f')

def smooth(a,b,x):
    t=np.clip((x-a)/(b-a),0,1)
    return t*t*(3-2*t)

def dot(a,b):
    return (a*b).sum(axis=-1)

def centers(out):
    # The same points are evaluated in all eight modes of wallRays.
    mode, y, x = np.mgrid[1:9, 143:158, 157:171]
    points = np.zeros((*mode.shape, 8), dtype='f')
    origin = np.array([63, 6, -93], dtype='f') * np.float32(256*.006)
    cubes = np.stack((x, y, np.full_like(x, 60)), axis=-1).astype('f')
    points[..., :3] = origin + (cubes + .5) * np.float32(.006)
    points[..., 7] = mode
    points.tofile(out+'.rays')

def read_centers(out):
    data = np.fromfile(out+'.hits', 'f').reshape(8, 15, 14, 8)
    print('Centers differing by >1 mm:', np.sum(abs(data[0,:,:,0]-data[1,:,:,0]) > .001), '/ 210')
    print('Cube (166,150,60), distance and lift in mm')
    for i, label in [(0,'full'), (1,'list + care'), (4,'care only'), (5,'list only')]:
        print(label, data[i,7,9,:2]*1000)
    print('cover minimum, cut blend, operation, layer', data[6,7,9,[0,4,5,6]])

def compare(before, after):
    a, b = [np.loadtxt(p+'.csv', delimiter=',') for p in (before, after)]
    np.testing.assert_array_equal(a[:,:3], b[:,:3])
    print('view,hits_before,hits_after,uncovered_before,uncovered_after')
    for view in np.unique(a[:,2]):
        rows = a[:,2] == view
        counts = []
        misses = []
        for data in (a,b):
            hits = rows & (data[:,6] > 0)
            counts.append(hits.sum())
            misses.append((hits & (data[:,20:22] == 0).all(axis=1)).sum())
        print(int(view), *counts, *misses, sep=',')

def audit(out):
    rays=np.fromfile(out+'.rays','f').reshape(-1,8)
    h=np.fromfile(out+'.hits','f').reshape(-1,8)
    eye=np.median((h[:,:3]-rays[:,:3]*h[:,3,None])[h[:,3]>0],axis=0)
    print(out, 'eye',eye,'materials',np.unique(h[:,4],return_counts=True),'coats',np.unique(h[:,6],return_counts=True))
    hit=h[:,:3]
    found=np.zeros((len(h),2),bool)
    info=np.zeros((len(h),9))
    for path in sorted(Path(out).parent.glob(Path(out).name+'.*.splats')):
        l,x,y,z=map(int,path.stem.split('.')[-1].split('_'))
        D=np.float32(.012*2**l)
        lo=np.array([x,y,z],dtype='f')*(D*256)
        v=np.floor((hit-lo)/D).astype(int)
        inside=(v.min(1)>=0)&(v.max(1)<256)&(h[:,3]>0)
        why=np.memmap(path.with_suffix('.why'),dtype='I',mode='r')
        q=v[inside]
        m=why[q@[1,256,65536]]
        stage=m&7
        stage=np.where(stage==0,why[256**3+(q//8)@[1,32,1024]],stage)
        info[inside]=np.column_stack((np.tile([l,x,y,z],(len(q),1)),q,stage,m.view('f')))
        a=np.fromfile(path,'f').reshape(-1,8)
        pos=a[:,:3]
        xy=a[:,3].copy().view('i2').reshape(-1,2)/32767.
        nz=1-np.abs(xy).sum(1)
        xy+=np.where(xy<0,1,-1)*np.maximum(-nz,0)[:,None]
        n=np.column_stack((xy,nz))
        n/=np.linalg.norm(n,axis=1)[:,None]
        width=a[:,7].copy().view('f2').reshape(-1,2)[:,1].astype(float)
        bend=((a[:,6].copy().view('I')>>8)&255)/127.5-1
        off=pos-eye
        r=np.linalg.norm(off,axis=1)
        normal=dot(off,n)
        radius=np.maximum(D*width*(1-.5*smooth(.15,.6,bend)*smooth(.015,.03,D)),r*.9*(tan(radians(31))/450))
        # Group nearby rays together. Test the same plane, back shift and disc edge as corner/fs_soft.
        cell=max(.12,6*D)
        cells,rev=np.unique(np.floor((hit-lo)/cell).astype(int),axis=0,return_inverse=True)
        # Sort once along one axis to keep the CPU audit local.
        order=pos[:,0].argsort()
        xs=pos[order,0]
        for i,c in enumerate(cells):
            ids=np.flatnonzero((rev==i)&(h[:,3]>0))
            if not len(ids):continue
            mid=lo+(c+.5)*cell
            if np.any(mid<lo-cell*2) or np.any(mid>lo+256*D+cell*2): continue
            ix=order[xs.searchsorted(mid[0]-cell*1.6):xs.searchsorted(mid[0]+cell*1.6)]
            use=ix[(normal[ix]<.12*r[ix])&(np.abs(pos[ix]-mid).max(1)<cell*1.6)]
            for start in range(0,len(ids),64):
                j=ids[start:start+64]
                d=rays[j,None,:3].astype(float)
                den=dot(d,n[use])
                for col,k,back in [(0,1.75,0),(1,1.2,2.2)]:
                    s=off[use]*(1+back*D/r[use,None])
                    t=dot(s,n[use])/np.where(den==0,1e-9,den)
                    p=d*t[:,:,None]-s
                    found[j,col]|=((dot(p,p)<=(k*radius[use])**2)&(abs(t-h[j,3,None]-back*D)<cell)).any(1)
        print(path.stem,len(pos),'crossings',len(q),'stages',np.bincount(stage.astype(int),minlength=6))
    labels=['brick','pair','distance','gradient','projection','kept']
    valid=h[:,3]>0
    for tag in np.unique(rays[:,5]):
        ok=valid&(rays[:,5]==tag)
        bad=ok&~found[:,0]
        print(int(tag),'tested',ok.sum(),'miss soft',bad.sum(),'solid',(ok&~found[:,1]).sum(),'both',(bad&~found[:,1]).sum(),dict(zip(labels,np.bincount(info[bad,7].astype(int),minlength=6).tolist())))
        if bad.any():
            for j in np.flatnonzero(bad)[::max(1,bad.sum()//5)][:5]:
                print(rays[j,3:5],h[j],info[j])
    np.savetxt(out+'.csv',np.column_stack((rays[:,3:6],h,info,found)),fmt='%.8g',delimiter=',',header='x,y,view,wx,wy,wz,t,mat,prim,coats,residual,level,px,py,pz,cx,cy,cz,stage,d,soft,solid')

def ledge(folder, exe):
    """Repeat the ledge regression with one build in a fresh directory."""
    import subprocess
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    cases = [
        ('ledge', 7, '821.24,1.54,455.72', 1.186, .454),
        ('hall', 7, '330.53,44.12,208.74', 2.79, -.35),
        ('ice', 7, '98.19,10.07,-142.28', 1.4, .13),
        ('gypsum', 3, '-168.0,21.4,313.9', -3.01, 0),
        ('drip', 7, '40.6,42.1,175.6', 2.15, 0),
        ('ice3', 3, '1213.9,18.3,-310.6', -2.01, 0),
    ]
    for name, seed, eye, yaw, pitch in cases:
        out = str(folder / name)
        if name == 'ledge':
            rays = prepare(yaw, pitch, 760, 500, 210, 116, 2)
        elif name == 'ice':
            batch = []
            for i in (9, 10):
                r = prepare(yaw+i*np.pi/6, pitch, 720, 390, 160, 120, 4)
                r[:,5] = i
                batch.append(r)
            rays = np.concatenate(batch)
        else:
            rays = prepare(yaw, pitch, 600, 300, 400, 300, 6)
        rays.tofile(out+'.rays')
        subprocess.run([exe, 'wall', '--scene', 'caves', '--seed', str(seed),
                        '--pos', eye, '--out', out], check=True)
        audit(out)

def section(out, prim=None):
    # Evaluate both sides of each bracket independently of the voxel lists.
    # Mode 9 returns the full distance, winning primitive and its own distance.
    # Mode 10 follows a specified primitive through changes of winner.
    eye = np.array([821.24, 1.54, 455.72], dtype='f')
    t = np.arange(8500, 11500, 2, dtype='f') / 1000
    batch = []
    for x, y in [(862,570), (900,560), (820,590), (862,530), (800,574)]:
        ray = prepare(1.186, .454, x, y, 1, 1, 1)[0,:3]
        samples = np.zeros((len(t), 8), dtype='f')
        samples[:,:3] = eye + ray*t[:,None]
        samples[:,7] = 9 if prim is None else 10
        if prim is not None:
            samples[:,4] = int(prim)
        batch.append(samples)
    np.concatenate(batch).tofile(out+'.rays')

def suite(folder, exe):
    import subprocess
    folder=Path(folder)
    folder.mkdir(parents=True,exist_ok=True)
    cases=[
        ("hole",7,"98.19,10.07,-142.28",.587),
        ("ice7",7,"98.19,10.07,-142.28",1.4),
        ("ice3",3,"1213.9,18.3,-310.6",-2.01),
        ("ice18",18,"1001.1,11.5,-578.6",-1.61),
        ("rock7",7,"9.2,9.3,-2.2",2.73),
        ("rock3",3,"106.8,21.3,4.7",-.67),
    ]
    for name,seed,eye,yaw in cases:
        out=str(folder/name)
        if name=="hole":
            rays=prepare(yaw,.334,10,530,800,200,4)
        else:
            batch=[]
            for i in range(12):
                ray=prepare(yaw+i*np.pi/6,.13,720,390,160,120,4)
                ray[:,5]=i
                batch.append(ray)
            rays=np.concatenate(batch)
        rays.tofile(out+'.rays')
        subprocess.run([exe,"wall","--scene","caves","--seed",str(seed),
                        "--pos",eye,"--out",out],check=True)
        audit(out)

if __name__=='__main__':
    out=sys.argv[1]
    if out=='suite':
        suite(sys.argv[2],sys.argv[3] if len(sys.argv)>3 else 'target/release/lossy2.exe')
    elif out=='ledge':
        ledge(sys.argv[2], sys.argv[3] if len(sys.argv)>3 else 'target/release/lossy2.exe')
    elif out=='section': section(*sys.argv[2:])
    elif out=='centers': centers(sys.argv[2])
    elif out=='read-centers': read_centers(sys.argv[2])
    elif out=='compare': compare(*sys.argv[2:])
    elif len(sys.argv)>2:
        prepare(*map(float,sys.argv[2:4]),*map(int,sys.argv[4:])).tofile(out+'.rays')
    else: audit(out)
