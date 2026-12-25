# one list out of the closing tables of refs/speleothems/1 to 4, by cause, each form once: python tools/speleo_list.py  -> refs/speleothems/0_LIST.md
import glob,re,sys,collections
D='refs/speleothems/'; T={}
for n in '1234':
    best=[];b=[]
    for l in open(glob.glob(D+n+'_*.md')[0],encoding='utf8').read().split('\n')+['']:
        if l.startswith('|'): b.append([c.strip() for c in l.strip().strip('|').split('|')])
        else:
            if len(b)>len(best): best=b
            b=[]
    h=[c.lower() for c in best[0]]; col=lambda *k:next((i for i,c in enumerate(h) if any(x in c for x in k)),None); P,N,R,A,M,K=col('place'),col('needs'),col('rarity'),col('active'),col('mineral'),col('kind of cave')
    T[n]=[dict(f=n,name=re.sub(r'^\d+ ','',r[0]),place=r[P],needs=r[N],rare=r[R],live=r[A],stuff=r[M] if M else '',cave=r[K] if K else '') for r in best[2:]]
total=sum(map(len,T.values()))
# told in two files: the one named here is left out, the other keeps the entry
twice={'1':['War club','Baldacchino canopy','Bell canopy','Microgours','Rimstone dam','Rim'],
'2':['Conulite','Bird bath','Splash cup','Crayback','Stack of plates','Splash popcorn, ring','Giant selenite','Manganese skin','Cryogenic grains'],
'3':['Deflected stalactite','Corrosion patch, residue','Underwater coralloids','Helictite bush','Gypsum sails','Celestine geode','Dogtooth spar','Nailhead spar','Silica mushrooms, balls','Blue copper crusts of lava tubes','Fresh lava-tube salts','Phosphate crusts','Boxwork (not a speleothem)'],
'4':['Hells Bells','Rusticle','Pool finger','U-loop','Webulite','Conulite','Cave birdbath, cave fan and raft splash cup','Calcified rootsicle and rhizomorph','Phreatic overgrowth','Mud stalagmite','Black manganese and brown iron coat on stream rock','Microbial moonmilk','Black silica coralloid','Halite straw, skeleton crust and helictite']}
no={'1':['Moulin (unconfirmed)'],'4':['Calthemite straw','Calthemite stalagmite, coralloid, gours and flow sheets','Shipwreck and iron-work rusticle','Mine acid stalactite and yellow boy']}
G=[('Dripping from the roof','a crack or pores leak water that has taken up lime; in the cave air it gives off CO2 and leaves the lime. Not under a whole sandstone or shale lid, not where it floods','Plateau (at leaks), River (dry storey), Bedding (short), Marble (few, large), Shafts, Hypogene (few, old), Sea (cliffs and inland ways)',[('1','Soda straw','Broken and regrown stalactite')]),
('Under the drip','drop spacing sets the width, lime and time the height, height of the roof the top','as above, on a firm floor out of reach of floods',[('1','Columnar stalagmite','Healed column'),('2','Corrosion cup','Corrosion cup'),('2','Palm-leaf splattermite','Palm-leaf splattermite'),('2','Geyser stalagmite','Geyser stalagmite')]),
('Curtains, shields, flowing sheets','water that runs instead of dripping: along a leaning roof, out of a pressed crack, down a wall or over a floor','River, Shafts (side walls), Marble, Plateau (leaks); shields in Hypogene and Maze (pressed cracks)',[('1','Drapery','False floor'),('1','Black-banded flowstone','Black-banded flowstone')]),
('Dams and pools','a still or slowly running sheet of water; everything made at one water surface lies at exactly one height','River, Bedding (wide, shallow), Hypogene (deep, old); r in Maze and Shafts',[('2','Rimstone dam','Bathtub'),('2','Calcite rafts','Halite folia'),('2','Pool spar','Webulite'),('2','Rusticle','Rusticle')]),
('Cave pearls','a shallow pool kept moving by a drip, so that nothing grows fast to the floor','River, Bedding, Plateau; rare in the others',[('2','Round pearls','Pearls in flowstone')]),
('Grown deep under water','the whole passage stood full for a very long time','Hypogene, old low storeys of Maze and River; Bells only in sea-flooded caves with fresh water on salt',[('2','Hells Bells','Nailhead spar'),('2','Gypsum sails','Celestine geode'),('2','Subaqueous helictites','Microbial curtains')]),
('Marks of the sea','the sea stood in the cave, or stands there now','Sea',[('2','Aragonite tide collar','Sand speleothem'),('3','Sea-cave coralloids','Sea-cave coralloids'),('3','Sea-spray gypsum','Sea-spray gypsum'),('4','Coralline crust','Salt crust and halite needles in sea caves'),('4','Honeycomb weathering and tafoni','Tidal notch'),('4','Columnar basalt wall','Drum floor and cobble beach at the cave end'),('4','Coast-cave cusps and oval chambers','Coast-cave cusps and oval chambers')]),
('Creeping water: helictites','water so slow that it hangs in the pores and never drops; crystals, not weight, choose the way','Hypogene; River, Bedding, Marble in still corners',[('3','Vermiform helictite','Aragonite helictite, spiral')]),
('Drying air: popcorn, aragonite, trays','a thin film dries in a draught. More magnesium: aragonite needles instead of calcite','Maze (breathing wind), Hypogene; narrows and mouths anywhere',[('3','Quill anthodite','Gypsum tray, claw'),('3','Air rim','Air rim'),('3','Common-ion stalactite','Common-ion stalactite')]),
('Moonmilk and other soft things','cold, damp air, magnesium, or microbes','Shafts and Marble (cold, high), Hypogene (magnesium kinds), Lava',[('3','Calcite moonmilk','Cottonballs'),('2','Moonmilk conulite','Moonmilk conulite')]),
('Gypsum','sulphate (from pyrite, old acid or gypsum rock) in dry air, no drip near. Flowers, hair and needles grow at the root','Gypsum, Hypogene, Plateau under a whole sandstone lid; never in damp caves',[('3','Gypsum rim','Gypsum rim'),('3','Gypsum crust','Pool selenite blades'),('3','Blue and black gypsum','Blue and black gypsum')]),
('Salts','each salt melts away above its own dampness, so one draught sorts them: epsomite under about 88 % at 12 C, rock salt under about 75 %','dry corners of Gypsum, Hypogene and Plateau; rock-salt forms only in salt rock, which the game has no country for yet',[('3','Epsomite helictite','Epsomite helictite'),('3','Epsomite cotton, flowers','Salt crust, folia')]),
('Rare minerals and colours','an ore vein, sulphur gas, guano or odd rock close by','Hypogene, Marble, Maze: at a few spots only',[('3','Snow, dust','Snow, dust'),('3','Celestine crust','Opal-calcite coralloids'),('3','Granite opal, pigotite','Granite opal, pigotite'),('3','Chert polygons','Ardealite "potatoes"')]),
('Lava tubes','lava itself, while it ran and cooled; later rain, opal, gypsum, roots','Lava',[('2','Lava-tube rimstone','Lava-tube rimstone'),('4','Shark-tooth lava stalactite','Mineral streaks and rust bands on lava walls')]),
('Ice','frost: drops freeze, damp air leaves feathers, glaciers flow and melt','Ice; upper mouths of Shafts and Lava',[('4','Ice stalactite','Ice-broken and tilted dripstone')]),
('Sandstone and quartzite','silica, clay and iron, moved very slowly, partly by microbes','Sandstone',[('3','Silica coralloids','Sandstone opal, kaolinite'),('4','White silica paste','Iron streak and rust drip on sandstone')]),
('Mouths and daylight','light and plants, with lime water','under tall holes, at slots; Sea cliffs',[('2','Mouth tufa stalactite','Moss tufa apron'),('4','Tufa curtain and light-bent stalagmite','Tufa curtain and light-bent stalagmite'),('4','Green entrance film','Green entrance film')]),
('Living things','microbes, roots, bats','snottites and streamers only with sulphur gas (Hypogene); the others where there is damp, roots or a roost',[('4','Snottite','White sulfur streamers and mats in sulfidic streams'),('4','Biovermiculation: net or labyrinth','Vermiculation: white'),('4','Pool slime and floating film','Cave silver'),('4','Root stalagmite','Amberat')]),
('Mud, clay and sand','what floods left, and what drops and drying made of it','River, Plateau, Bedding, Maze',[('1','Drip pit','Cave fan'),('2','Mud stalagmites','Mud stalagmites'),('4','Hoodoo','Sediment fill, stacked beds and false floor')]),
('Old, broken, eaten','time: ice, earthquakes, bats, damp air, dust. In a cave with an age this is as frequent as the living','dry upper storeys of every country',[('1','Ice-lifted stalagmite','Plain dead dripstone')]),
('Carved, not grown (speleogens)','moving or resting water, acid, damp air and falling rock took stone away','scallops, flutes, potholes, keyholes: River, Shafts, Marble; cupolas, pockets, spongework: Hypogene; net fissures, boxwork: Maze; half-tubes, pendants: Bedding, River',[('4','Scallops','Vadose trench, floor slot and rock terraces')])]
drop={(f,n) for t in (twice,no) for f,v in t.items() for n in v}; names={(f,e['name']) for f in T for e in T[f]}
bad=[d for d in drop if d not in names]; used=set(); out=[]
rank=lambda s:next((i for i,k in enumerate(('very rare','rare','uncommon','common')) if s.lower().startswith(k)),2)
O=[];tally=collections.Counter()
for title,why,where,sel in G:
    rows=[]
    for f,a,b in sel:
        ns=[e['name'] for e in T[f]]
        if a not in ns or b not in ns: bad.append((f,a,b)); continue
        for e in T[f][ns.index(a):ns.index(b)+1]:
            k=(f,e['name'])
            if k in drop or k in used: continue
            used.add(k); rows.append(e)
    tally[title]=len(rows); O+=['',f'## {title} ({len(rows)})',f'- Why: {why}.',f'- Countries: {where}.','','| form | where | needs | how often | living or dead | read more |','|---|---|---|---|---|---|']
    O+=[f"| {e['name']}{' ('+e['stuff']+')' if e['stuff'] and e['stuff'] not in ('calcite',) else ''} | {e['place']} | {e['needs']} | {e['rare']} | {e['live']} | {e['f']} |" for e in sorted(rows,key=lambda e:-rank(e['rare']))]
left=sorted(names-used-drop); print('named but not found:',bad); print('in no group:',left); print(total,'entries,',len(used),'forms,',sum(map(len,twice.values())),'told twice,',sum(map(len,no.values())),'left out')
r=collections.Counter(rank(e['rare']) for f in T for e in T[f] if (f,e['name']) in used); F={n:glob.glob(D+n+'_*.md')[0].replace('\\','/').split('/')[-1] for n in '12345'}
H=f'''# What grows in the caves, where and why: the whole list
Made on 24 Dec 2026 by `python tools/speleo_list.py` from the closing tables of the four research files; change those, or the groups in the script, not this file. {total} entries, {sum(map(len,twice.values()))} of them told in two files and joined, {sum(map(len,no.values()))} left out (one without any source; four that need concrete, mines or ships, for other places of the game): **{len(used)} forms**. {r[3]} common, {r[2]} uncommon, {r[1]} rare, {r[0]} very rare.

- "Read more" is the file: 1 [{F['1']}]({F['1']}), 2 [{F['2']}]({F['2']}), 3 [{F['3']}]({F['3']}), 4 [{F['4']}]({F['4']}). There stand cause, size, look, neighbours, how to generate it, and sources.
- Which spot gets what, and how much: [{F['5']}]({F['5']}), section 10. Nothing is placed by hand and nothing is put in for beauty: compute water, air, age, stone and cracks, and the rare ones come where their causes meet.
- "How often" is the researchers' judgement, not a measurement. Countries are the kinds of the trial map (src/scenes/caverns_kinds.rs); the lines on them are a first proposal.
- NOT DONE for any form: comparing with photographs. By docs/BAR.md that comes before it is built.
- Speleogens and sediments are marked by their groups; they are no speleothems, but the same rules place them.
'''
open(D+'0_LIST.md','w',encoding='utf8',newline='\n').write(H+'\n'.join(O)+'\n')
