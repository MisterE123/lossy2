# Letters, titles and pages of the library as numbers for shaders/library.wgsl (between the marks //T and //E).
# Letterforms: rasterised at 12 x 16 from DejaVu Serif (Bitstream Vera licence, free). Titles and passages: public domain, before 1929.
import re
from PIL import Image, ImageDraw, ImageFont
F='/usr/share/fonts/truetype/dejavu/DejaVuSerifCondensed.ttf'; FB='/usr/share/fonts/truetype/dejavu/DejaVuSerifCondensed-Bold.ttf'
CH=" abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.,;'-?!&:\""
CH=CH[:64]; S=8
gl=[];wd=[]
for c in CH:
    f=ImageFont.truetype(FB if c.isupper() else F, 13*S); im=Image.new('L',(14*S,18*S),0); d=ImageDraw.Draw(im); d.text((S*0.5,13*S),c,font=f,fill=255,anchor='ls'); w=max(3,min(12,round(d.textlength(c,font=f)/S+0.4))) if c!=' ' else 4
    adv=d.textlength(c,font=f)/S; k=12.0/max(12.0,adv+0.6)
    if k<1: im=im.resize((int(14*S*k),18*S)); im2=Image.new('L',(14*S,18*S),0); im2.paste(im,(0,0)); im=im2
    im=im.crop((0,0,12*S,16*S)).resize((12,16),Image.BOX); bits=0
    for y in range(16):
        for x in range(12):
            if im.getpixel((x,y))>112: bits|=1<<(y*12+x)
    gl+= [(bits>>(32*i))&0xffffffff for i in range(6)]; wd.append(w)
# the titles on the backs are those of the works in the library, in the same order: src/books.rs relies on it
T=[l.split('|')[1].replace('/','|') for l in open('assets/books/works.txt')]
C5=" ABCDEFGHIJKLMNOPQRSTUVWXYZ.&'-"
ti=[]
for t in T:
    L=t.split('|'); assert len(L)==4,t
    for l in L:
        assert len(l)<=12,l; v=[C5.index(c) for c in l]+[0]*(12-len(l))
        for i in range(2): ti.append(sum(v[i*6+j]<<(5*j) for j in range(6)))
P=["""Call me Ishmael. Some years ago - never mind how long precisely - having little or no money in my purse, and nothing particular to interest me on shore, I thought I would sail about a little and see the watery part of the world. It is a way I have of driving off the spleen, and regulating the circulation.""",
"""It was the best of times, it was the worst of times, it was the age of wisdom, it was the age of foolishness, it was the epoch of belief, it was the epoch of incredulity, it was the season of Light, it was the season of Darkness, it was the spring of hope, it was the winter of despair""",
"""I went to the woods because I wished to live deliberately, to front only the essential facts of life, and see if I could not learn what it had to teach, and not, when I came to die, discover that I had not lived."""]
pg=[];N=36;R=12
for t in P:
    ln=[];c=''
    for w in t.split():
        if len(c)+len(w)+1>N-1: ln.append(c);c=w
        else: c=(c+' '+w).strip()
    ln.append(c); assert len(ln)<=R,len(ln); ln+=['']*(R-len(ln))
    for l in ln:
        v=[CH.index(x) for x in l]; v+=[0]*(40-len(v))
        for i in range(8): pg.append(sum(v[i*5+j]<<(6*j) for j in range(5)))
ww=[sum(wd[i*8+j]<<(4*j) for j in range(8) if i*8+j<len(wd)) for i in range(8)]
A=lambda n,v:f"var<private> {n}: array<u32,{len(v)}> = array<u32,{len(v)}>("+",".join(f"{x}u" for x in v)+");"
out="//T\n"+"\n".join([A('GLY',gl),A('GLW',ww),A('TIT',ti),A('PGT',pg),f"const NT = {len(T)}u;"])+"\n//E"
s=open('shaders/library.wgsl').read() if __import__('os').path.exists('shaders/library.wgsl') else "//T\n//E\n"
s=re.sub(r'//T\n.*?//E',lambda m:out,s,flags=re.S); open('shaders/library.wgsl','w').write(s); print(len(CH),len(T),len(out),wd)
