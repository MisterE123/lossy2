# packs the paintings: python3 tools/art.py DIR (art.tsv and NN.jpg, 512 x 512) -> assets/art.bin
import struct,sys
d=sys.argv[1]; o=b''; n=0
for l in open(d+'/art.tsv',encoding='utf8'):
    f=l.rstrip('\n').split('\t')
    if not f[0].strip().isdigit(): continue
    t='\t'.join(f[1:]).encode(); j=open(f'{d}/{f[0]}.jpg','rb').read(); o+=struct.pack('<I',len(t))+t+struct.pack('<I',len(j))+j; n+=1
open('assets/art.bin','wb').write(b'ART1'+struct.pack('<I',n)+o); print(n,len(o))
