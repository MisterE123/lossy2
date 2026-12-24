# Makes the book faces of the game: Latin only, small capitals and old figures given code points of their own, kerning as a plain table.
import sys
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from fontTools.varLib import instancer
from fontTools import subset
D='/home/builder/books-raw/fonts/'; O=sys.argv[1]+'/'
U=list(range(0x20,0x7f))+list(range(0xa0,0x180))+[0x17f,0x1ce,0x2be,0x2bf,0x300,0x301,0x303,0x304,0x308,0x323]+list(range(0x391,0x3ca))+list(range(0x1e00,0x1f00))+list(range(0x1f00,0x2000))+[0x2010,0x2011,0x2012,0x2013,0x2014,0x2015,0x2018,0x2019,0x201a,0x201c,0x201d,0x201e,0x2020,0x2021,0x2022,0x2026,0x2030,0x2032,0x2033,0x2039,0x203a,0x2044,0x2116,0x211e,0x2153,0x2154,0x215b,0x215c,0x215d,0x215e,0x2212,0x221a,0x221e,0x2260,0x2264,0x2265,0x2609,0x2640,0x2642,0x2766,0x2767,0x2736,0x2042,0x261e]+list(range(0xfb00,0xfb05))+list(range(0x2070,0x208a))
def single(t,tag):
    m={}
    if 'GSUB' not in t: return m
    g=t['GSUB'].table
    for r in g.FeatureList.FeatureRecord:
        if r.FeatureTag!=tag: continue
        for li in r.Feature.LookupListIndex:
            for st in g.LookupList.Lookup[li].SubTable:
                if hasattr(st,'ExtSubTable'): st=st.ExtSubTable
                if hasattr(st,'mapping'): m.update(st.mapping)
    return m
def pairs(t,keep):
    out={}
    if 'GPOS' not in t: return out
    g=t['GPOS'].table; idx=set()
    for r in g.FeatureList.FeatureRecord:
        if r.FeatureTag=='kern': idx|=set(r.Feature.LookupListIndex)
    for li in sorted(idx):
        seen=set()
        for st in g.LookupList.Lookup[li].SubTable:
            if hasattr(st,'ExtSubTable'): st=st.ExtSubTable
            if type(st).__name__!='PairPos': continue
            if st.Format==1:
                for a,ps in zip(st.Coverage.glyphs,st.PairSet):
                    if a not in keep: continue
                    for p in ps.PairValueRecord:
                        if p.SecondGlyph in keep and (a,p.SecondGlyph) not in seen: seen.add((a,p.SecondGlyph)); out[a,p.SecondGlyph]=(p.Value1.XAdvance if p.Value1 and hasattr(p.Value1,'XAdvance') else 0)
            else:
                for a in st.Coverage.glyphs:
                    if a not in keep: continue
                    c1=st.ClassDef1.classDefs.get(a,0)
                    for b in keep:
                        if (a,b) in seen: continue
                        v=st.Class1Record[c1].Class2Record[st.ClassDef2.classDefs.get(b,0)].Value1; seen.add((a,b)); x=getattr(v,'XAdvance',0) if v else 0
                        if x: out[a,b]=x
    return out
def make(src,name,wght=None,sc=None):
    t=TTFont(D+src); 
    if wght: t=instancer.instantiateVariableFont(t,{'wght':wght})
    c=dict(t.getBestCmap()); sm=single(t,'smcp'); on=single(t,'onum'); su=single(t,'sups'); add={}
    for k in list(range(0x61,0x7b))+list(range(0xe0,0x100)):
        if k in c and c[k] in sm: add[0xE000+k]=sm[c[k]]
    for k in range(0x30,0x3a):
        if k in c and c[k] in on: add[0xE000+k]=on[c[k]]
        if k in c and c[k] in su: add[0xE100+k]=su[c[k]]
    # the kerning is read before anything is thrown away
    ks=[k for k in list(range(0x21,0x7f))+list(range(0xc0,0x100))+[0x2018,0x2019,0x201c,0x201d,0x2013,0x2014,0xfb00,0xfb01,0xfb02,0xfb03,0xfb04] if k in c]; keep={c[k] for k in ks}|set(add.values()); kp={k:v for k,v in pairs(t,keep).items() if abs(v)>=t['head'].unitsPerEm*0.008}
    if len(kp)>10000: kp=dict(sorted(kp.items(),key=lambda q:-abs(q[1]))[:10000])
    if 'kern' in t and not kp: kp={k:v for st in t['kern'].kernTables for k,v in st.kernTable.items() if k[0] in keep and k[1] in keep}
    for tb in t['cmap'].tables:
        if tb.isUnicode() and tb.format in (4,12): tb.cmap.update(add)
    o=subset.Options(); o.layout_features=[]; o.name_IDs=[0,1,2,13,14]; o.hinting=False; o.notdef_outline=True; o.glyph_names=False; o.drop_tables+=['GSUB','GPOS','GDEF','DSIG','STAT','MVAR','kern','gasp','meta']
    names={g:i for i,g in enumerate(t.getGlyphOrder())}
    s=subset.Subsetter(o); s.populate(unicodes=[u for u in U if u in c]+list(add)); s.subset(t)
    left=set(t.getGlyphOrder()); kt=KernTable_format_0(); kt.version=0; kt.coverage=1; kt.format=0; kt.apple=False; kt.tupleIndex=None; kt.kernTable={k:v for k,v in kp.items() if k[0] in left and k[1] in left}; k=newTable('kern'); k.version=0; k.kernTables=[kt]
    if kt.kernTable: t['kern']=k
    if sc: pass
    t.save(O+name); import os; print(name,os.path.getsize(O+name),'glyphs',len(left),'pairs',len(kt.kernTable),'sc',sum(1 for k in add if 0xE061<=k<=0xE07A),'old',sum(1 for k in add if 0xE030<=k<=0xE039),'sup',sum(1 for k in add if k>=0xE130), 'lig',[hex(u) for u in range(0xfb00,0xfb05) if u in c], 'fleur',0x2766 in c)
make('EBG.ttf','Garamond.ttf',wght=440); make('EBGi.ttf','Garamond-Italic.ttf',wght=430)
make('OldStandard-Regular.ttf','OldStandard.ttf'); make('OldStandard-Italic.ttf','OldStandard-Italic.ttf')
make('IMFePIrm28P.ttf','Fell.ttf'); make('IMFePIit28P.ttf','Fell-Italic.ttf'); make('IMFePIsc28P.ttf','Fell-Caps.ttf')
