# Packs the outlines of just the letters the desktop app draws into assets/type.bin.
# python3 fonts.py <folder with lexend-latin*.woff2> ; phonetic letters come from DejaVu Sans.
import sys,os,struct
from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.basePen import BasePen
D=sys.argv[1];H=os.path.dirname(os.path.abspath(__file__))
class Quad(BasePen):
    def __init__(s,gs,k):super().__init__(gs);s.k=k;s.out=[];s.cur=None
    def p(s,t):return (round(t[0]*s.k),round(t[1]*s.k))
    def _moveTo(s,p):s.out.append([p]);s.cur=p
    def _lineTo(s,p):s.out[-1]+=[None,p];s.cur=p
    def _qCurveToOne(s,c,p):s.out[-1]+=[c,p];s.cur=p
    def _curveToOne(s,a,b,p):raise Exception('cubic')
def glyph(f,ch):
    gs=f.getGlyphSet();n=f.getBestCmap().get(ch)
    if n is None:return None
    k=1000/f['head'].unitsPerEm;pen=Quad(gs,k);gs[n].draw(pen);b=bytearray()
    cs=[c for c in pen.out if len(c)>2]
    b+=struct.pack('<hB',round(gs[n].width*k),len(cs))
    for c in cs:
        seg=[(c[i],c[i+1]) for i in range(1,len(c),2)];x,y=pen.p(c[0]);b+=struct.pack('<Bhh',len(seg),x,y)
        assert len(seg)<256
        for q,p in seg:
            p=pen.p(p)
            if q is None:b+=struct.pack('<Bhh',0,*p)
            else:b+=struct.pack('<Bhhhh',1,*pen.p(q),*p)
    return bytes(b)
base=list(range(32,127))+list(range(160,384))+[0x2013,0x2014,0x2018,0x2019,0x201c,0x201d,0x2022,0x2026,0x20ac,0xfffd]
ipa=[ord(c) for c in 'əɡɪʊθðŋʃʒɑɒɔʌɜɐɹɛːˈˌɬʲx̃']
dj=TTFont('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf');out=bytearray();fonts=[]
for w in(400,500,700):
    fs=[TTFont(f'{D}/lexend-latin{e}-{w}-normal.woff2') for e in('','-ext')];g={}
    for c in (base+ipa if w==400 else [c for c in base if c<256 or c>384]):
        for f in fs+[dj]:
            r=glyph(f,c)
            if r:g[c]=r+b'\0'*(len(r)%2);break
    ks=sorted(g);off=[];p=0
    for k in ks:off.append(p);p+=len(g[k])
    fonts.append(struct.pack('<H',len(ks))+struct.pack(f'<{len(ks)}H',*ks)+struct.pack(f'<{len(ks)}H',*[o//2 for o in off])+b''.join(g[k] for k in ks))
    print(w,len(ks),p)
hd=12;pos=[]
for f in fonts:pos.append(hd);hd+=len(f)
open(H+'/assets/type.bin','wb').write(struct.pack('<3I',*pos)+b''.join(fonts));print(hd)
