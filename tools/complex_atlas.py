from PIL import Image, ImageDraw, ImageFont
from pathlib import Path
import random
import subprocess
import sys
seed=int(sys.argv[1]) if len(sys.argv)>1 else 376991
exe=Path('target/release/lossy2'+('.exe' if sys.platform=='win32' else ''))
# Only the CPU survey command runs here.
survey=subprocess.check_output([exe,'complexmap','--seed',str(seed),'--charters'],text=True)
root=Path('pics')
pale='#f4f1e7'; ink='#192f37';grey='#acc0b6'
colors=['#936955','#b37335','#9b4138','#347381','#785485','#6a8950','#575e64','#3f596f']
def font(s):return ImageFont.truetype('assets/DejaVuSerifCondensed.ttf',s)
data={};heights=[]
root.mkdir(exist_ok=True)
for line in survey.splitlines():
 t=line.split()
 if t[0]=='C':
  pos=tuple(map(int,t[1:3])); group=data[pos]=[t[3],[],[],[]]
 elif t[0]=='G':heights.append(tuple(map(float,t[1:])))
 else:group[' THL'.index(t[0])].append(tuple(map(float,t[1:])))
from functools import lru_cache
@lru_cache(None)
def features(k):
 name,T,H,L=data[k];x,z=k
 occupied={(int(a/640-x*5),int(b/640-z*5)) for a,b,*_ in H}
 return [float((a,b) in occupied) for a in range(5) for b in range(5)]+[sum(h[2]==d for h in H)*0.3 for d in range(8)]+[sum(l[4]==y for l in L)*0.013 for y in range(-304,-80,20)]+[len(T)*0.13]
def compare(a,b):return sum((x-y)**2 for x,y in zip(features(a),features(b)))
draw=random.Random(335912).sample(list(data),40)
order=[]
while draw:
 d,a,b=min((compare(a,b),a,b)for a in draw for b in draw if a<b)
 order.extend([a,b]);draw.remove(a);draw.remove(b)
def page(w,h):
 global im,D
 im=Image.new('RGB',(w,h),pale);D=ImageDraw.Draw(im)
def txt(x,y,t,n=22,c=ink):D.text((x,y),t,fill=c,font=font(n))
def region(k,x,y,w):
 name,T,H,L=data[k]
 def xy(a,b):return x+(a/3200-k[0])*w,y+(b/3200-k[1])*w
 for a,b,c,d,h,r,v,t,_ in L:
  D.line([xy(a,b),xy(c,d)],'#b7bbb0',max(1,round(r*w/3200)))
 for a,b,c,d,t in T:
  if abs(c/3200-k[0]-.5)>.5 or abs(d/3200-k[1]-.5)>.5:continue
  D.line([xy(a,b),xy(c,d)],ink,2 if t>3 else 1)
 for a,b,c,d,h,r,v,t,_ in L:
  if h in [-164,-204,-224] or r>=13:D.line([xy(a,b),xy(c,d)],colors[int(t)],max(1,round(r*w/3200)))
 for a,b,t,l,e,g,_ in H:
  u,v=xy(a,b);D.ellipse((u-4,v-4,u+4,v+4),colors[int(t)],ink)
  if e:D.ellipse((u-2,v-2,u+2,v+2),pale)
 y+=w+6
 D.line((x,y+47,x+w,y+47),ink,2)
 for a,b,c,d,h,r,v,t,_ in L:
  u=xy(a,b)[0];p=xy(c,d)[0];q=y+47-(h+184)*.32
  D.line((u,q,p,q),colors[int(t)],max(1,round(v*.32)))
 for a,b,t,l,e,g,_ in H:
  u=xy(a,b)[0];levels=[47-(i-6)*6.4 for i in range(11) if int(l)&1<<i];D.line((u,y+(0 if e else min(levels)),u,y+max(levels)),ink)
page(3200,3350)
txt(50,18,'THE COMPLEX     /     Forty concessions and east–west sections',40)
txt(52,75,f'Seed {seed}     /     3.2 km per square     /     Nearest pairs by shaft positions, use, connectivity and depth     /     First pair at top left',23)
for j,k in enumerate(order):
 x=42+395*(j%8);y=144+(j//8)*634
 D.line((x,y,x+357,y),ink,2)
 txt(x,y+8,f'{j+1:02}    {data[k][0]}     {k[0]:+}  {k[1]:+}',23)
 region(k,x,y+49,350)
 txt(x,y+500,f'{len(data[k][2])} shafts   /   {len(data[k][1])} mains',18)
 if j%2==0:D.line((x,y+545,x+742,y+545),'#b07643',3)
im.save(root/'forty.png');im.thumbnail((1350,1450));im.save(root/'forty-small.png')
page(2530,3340)
txt(60,20,'THE COMPLEX     /     Five kilometres of workings',49)
txt(64,91,f'Seed {seed}    /    X and Z from −900 m to +4100 m    /    Ground, freight datum and two projected sections',27)
for i,label in enumerate(['Street','Factory','Pillars','Heading','Rail circuit','Powerhouse','Culvert','Road']):
 x=68+i*304;D.rectangle((x,159,x+28,177),colors[i]);txt(x+40,149,label,23)
def coord(x):return 65+(x+900)*.48
def at(x,z):return coord(x),coord(z)+153
def visible(x,z):return -890<x<4090 and -890<z<4090
def clip(a,b,c,d):
 u,v=0.,1.
 for p,q in [(a,c-a),(b,d-b)]:
  if abs(q)<0.001:
   if not -900<p<4100:return
   continue
  lo,hi=sorted(((-900-p)/q,(4100-p)/q));u=max(u,lo);v=min(v,hi)
 if u<v:return [at(a+u*(c-a),b+u*(d-b)),at(a+v*(c-a),b+v*(d-b))]
for i in range(11):
 u=65+i*240;D.line((u,218,u,2618),'#d5d4c9');D.line((65,u+153,2465,u+153),'#d5d4c9')
for name,T,H,L in data.values():
 for a,b,c,d,h,r,v,t,yr in L:
  if pts:=clip(a,b,c,d):
   D.line(pts,'#c5c6b9' if r<7 and h!= -164 else colors[int(t)],max(1,round(r*.44)))
for name,T,H,L in data.values():
 for a,b,c,d,l in T:
  if pts:=clip(a,b,c,d):
   D.line(pts,ink,7 if l>3 else 3)
   if l>3:D.line(pts,'#c98748',2)
 for a,b,t,l,e,g,yr in H:
  if visible(a,b):
   u,v=at(a,b);D.ellipse((u-8,v-8,u+8,v+8),ink)
   if e:D.ellipse((u-5,v-5,u+5,v+5),'#fff8c7')
   txt(u+8,v+8,str(int(yr)),17)
D.rectangle((65,218,2465,2618),outline=ink,width=3)
txt(65,2630,'Black shafts    /    Open circles reach the desert    /    Heavy lines carry freight    /    Dates mark the first cut',24)
D.line((2200,2650,2440,2650),ink,5);txt(2105,2630,'500 m',22)
for axis in [0,1]:
 y=2840+axis*316
 txt(65,y-146,['A     West to east','B     North to south'][axis]+'     /     Terrain at centre line, workings projected across the sheet',23)
 sy=lambda h:y-h*.37
 D.line([(coord(row[0]),sy(row[axis+1])) for row in heights],ink,3)
 D.line((65,sy(-184),2465,sy(-184)),'#b07643',3)
 for name,T,H,L in data.values():
  for a,b,c,d,h,r,v,t,_ in L:
   if visible(a,b) and visible(c,d):D.line((coord((a,b)[axis]),sy(h),coord((c,d)[axis]),sy(h)),colors[int(t)],max(1,round(v*.3)))
  for a,b,t,l,e,g,_ in H:
   if visible(a,b):
    u=coord((a,b)[axis]);active=[20*i-304 for i in range(11) if int(l)&1<<i]
    D.line((u,sy(g if e else max(active)),u,sy(min(active))),ink,2)
 txt(5,sy(-184)-13,'−184',19)
im.save(root/'five-km.png');im.thumbnail((860,1090));im.save(root/'five-small.png')
