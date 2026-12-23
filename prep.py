# Builds words.bin: every word, its senses, pronunciations, examples and vectors, for the Rust engine.
import os,re,json,struct,csv,collections,random,numpy as np,nltk
H=os.path.dirname(os.path.abspath(__file__))+'/data/'
nltk.data.path=[H+'raw/nltk']
from nltk.corpus.reader.wordnet import WordNetCorpusReader
from wordfreq import zipf_frequency
WordNetCorpusReader.map_wn=lambda self,*a:{}
D=H+'raw/';wn=WordNetCorpusReader(nltk.data.find('corpora/wordnet31'),None)
brit=json.load(open(D+'american_spellings.json'))
for k in('program','practice','meter','check','story','curb','draft','inquiry','inquire','tire','gray'):brit.pop(k,None)
brit.pop('wagon',None);brit.pop('wagons',None);brit.update(gray='grey',skillful='skilful')
def gb(s):return re.sub(r"[A-Za-z]+",lambda m:(lambda w,b:b if not b else (b.capitalize() if w[0].isupper() else b))(m[0],brit.get(m[0].lower())) or m[0],s)
pron={}
for l in open(D+'en_UK.txt',encoding='utf8'):
    w,p=l.rstrip('\n').split('\t');pron[w.lower()]=p.split(',')[0].strip().strip('/')
for r in csv.reader(open(D+'britfone.main.3.0.1.csv',encoding='utf8')):
    w=r[0].lower()
    if '(' in w or w in pron:continue
    pron[w]=r[1].strip().replace(' ','')
def P(w):
    ps=[]
    for x in re.split('[ -]',w):
        p=pron.get(x) or pron.get({v:k for k,v in ()}.get(x,x))
        if not p:return None
        ps.append(p)
    return ' '.join(ps)
bad=re.compile(r'offensive|slur|derogat|disparag|\bcontempt.*(black|jew|race|homosex)|obscene terms for (female|male) homo',re.I)
block=set('''rape rapist raping molest molester molestation paedophile pedophile paedophilia pedophilia incest lynch lynching holocaust genocide negro negroid mongoloid retard retarded tranny shemale faggot dyke nigger nigga kike spic chink wop gook coon darky squaw cripple spastic spaz mulatto half-caste oriental eskimo gypsy gyp cunt ejaculate coitus fornication intercourse suicide suicidal nazi'''.split())
Sense=collections.namedtuple('S','pos df ex toks lex')
LEX='adj.all adj.pert adv.all noun.Tops noun.act noun.animal noun.artifact noun.attribute noun.body noun.cognition noun.communication noun.event noun.feeling noun.food noun.group noun.location noun.motive noun.object noun.person noun.phenomenon noun.plant noun.possession noun.process noun.quantity noun.relation noun.shape noun.state noun.substance noun.time'.split()
POS={'n':'noun','v':'verb','a':'adjective','s':'adjective','r':'adverb'}
ent={};stop=set("a an the of or and to in on for with by from as at is are be been being that this it its his her their your one's who which when where not no any some used something someone somebody one person having made make being etc especially very more most than into out up off over other such also often usually so if has have do does you he she they we i but can may will would was were".split())
def uses(e,l,pos):
    ts=re.findall("[a-z]+(?:-[a-z]+)*",e);hd,*tl=l.split(' ')
    if tl:return any(x in ' '.join(ts) for x in (l,hd+' the '+tl[0])) or any(i+1<len(ts) and ts[i+1]==tl[0] and wn.morphy(t,pos)==hd for i,t in enumerate(ts))
    return l in ts or any(t[:2]==l[:2] and wn.morphy(t,pos)==l for t in ts)
def stem(w):return w[:max(3,len(w)-3)] if len(w)>5 else w[:max(3,len(w)-1)]
for lem in sorted(set(wn.all_lemma_names())):
    if not re.fullmatch(r"[a-z]+([ _-][a-z]+)?",lem):continue
    disp=gb(lem.replace('_',' '))
    p=P(disp) or P(lem.replace('_',' '))
    if not p or len(disp)<2:continue
    z=zipf_frequency(disp,'en')
    if z<(1.4 if ' ' not in disp else 2.0):continue
    ss=[];slur=False
    for s in wn.synsets(lem.replace(' ','_')):
        names=[l.name() for l in s.lemmas()]
        if lem not in names:continue  # capitalised senses are proper nouns
        df=re.split(r'\s*;\s*-+\s?[A-Z]',s.definition())[0];df=re.sub(r'[;\s]+$','',re.sub(r'\s*;(\s*;)+',';',df))
        if not df:continue
        if bad.search(df):slur=True;continue
        ex=None
        for e in s.examples():
            if uses(e.lower(),lem.replace('_',' '),s.pos()) and 12<len(e)<150:
                if ex is None or abs(len(e)-60)<abs(len(ex)-60):ex=e
        toks=[t for t in re.findall('[a-z]+',(df+' '+' '.join(names).replace('_',' ')+' '+(ex or '')).lower()) if t not in stop and t!=lem]
        ss.append(Sense(POS[s.pos()],gb(df),gb(ex) if ex else '',toks,LEX.index(s.lexname()) if s.lexname() in LEX else 0))
    if ss:
        o=ent.setdefault(disp,dict(p=p,z=z,s=[],slur=False,src=lem));o['s']+=ss[:7];o['slur']|=slur
print('entries',len(ent))
# can you have one of it? a smile, but not a laughter
def plural(w):return w[:-1]+'ies' if w[-1]=='y' and w[-2:-1] not in 'aeiou' else w+'es' if w.endswith(('s','x','z','ch','sh')) else w+'s'
seen=collections.Counter();one=collections.Counter()
def tally(t):
    ts=re.findall('[a-z]+',t.lower())
    for a,b in zip(['']+ts,ts):
        seen[b]+=1;one[b]+=a in('a','an')
for o in ent.values():
    for s in o['s']:tally(s.df+'. '+s.ex)
def count(w,o):
    if ' ' in w or w.endswith('s') and not w.endswith('ss'):return False
    return one[w]/seen[w]>.09 if seen[w]>=6 else zipf_frequency(plural(w),'en')>max(1.5,o['z']-.9)
# literature, for words with only one part of speech
books={'austen-emma':'Emma','austen-persuasion':'Persuasion','austen-sense':'Sense and Sensibility','carroll-alice':'Alice in Wonderland','chesterton-ball':'The Ball and the Cross','chesterton-brown':'Father Brown','chesterton-thursday':'The Man Who Was Thursday','melville-moby_dick':'Moby-Dick','edgeworth-parents':"The Parent’s Assistant",'bryant-stories':'Stories to Tell to Children'}
lit=collections.defaultdict(list)
for f,t in books.items():
    x=open(D+f'nltk/corpora/gutenberg/{f}.txt',encoding='latin1').read()
    x=re.sub(r'\s+',' ',x).replace('--','—').replace('_','')
    for s in re.split(r'(?<=[.!?])["\']?\s+(?=["\']?[A-Z])',x):
        s=s.strip()
        if not 45<=len(s)<=130 or not s[0].isupper() or s[-1] not in '.!?' or '"' in s or re.search(r'CHAPTER|\d|[A-Z]{3}|negro|savage|Mr\.$|Mrs\.$|St\.$|Dr\.$',s) or s.count("'")>1 or s.count('(')!=s.count(')'):continue
        for w in sorted(set(re.findall('[a-z]+',s))):
            if w in ent:lit[w].append((s,t))
random.seed(4);n=0
for w,o in ent.items():
    pos={s.pos for s in o['s']};o['lit']=None
    if len(pos)==1 and len(o['s'])<=3 and lit.get(w) and not w.endswith(('ing','ed')) and wn.morphy(w,'v') in (None,w):
        o['lit']=min(lit[w],key=lambda e:abs(len(e[0])-85)+random.random()*20);n+=1
print('lit',n,'any example',sum(1 for o in ent.values() if o['lit'] or any(s.ex for s in o['s'])))
# vectors
need=set()
for w,o in ent.items():
    need|={w.replace(' ','_'),o['src'].replace(' ','_'),o['src'].replace('-','_')}
    for s in o['s']:need|=set(s.toks)
V={}
for l in open(D+'nb_en.txt',encoding='utf8'):
    i=l.index(' ')
    if l[:i] in need:V[l[:i]]=np.fromstring(l[i+1:],dtype=np.float32,sep=' ')
print('vectors',len(V))
def wv(w,o):
    for k in(o['src'].replace(' ','_').replace('-','_'),w.replace(' ','_')):
        if k in V:return V[k]
unit=lambda v:v/(np.linalg.norm(v)+1e-9)
ent={w:o for w,o in ent.items() if wv(w,o) is not None and (' ' not in w or o['lit'] or any(s.ex for s in o['s']))};words=sorted(ent)
M=np.stack([unit(wv(w,ent[w])) for w in words]);mean=M.mean(0);X=M-mean
_,_,Vt=np.linalg.svd(X[np.random.RandomState(0).permutation(len(X))[:12000]],full_matrices=False);K=128;B=Vt[:K]
df=collections.Counter(t for o in ent.values() for s in o['s'] for t in set(s.toks));N=sum(df.values())
def proj(v):
    v=unit((unit(v)-mean)@B.T);return np.clip(np.round(v*320),-127,127).astype(np.int8).tobytes()
ids={w:i for i,w in enumerate(words)}
alias={}
for w,o in ent.items():
    if o['src'].replace('_',' ')!=w:alias[o['src'].replace('_',' ')]=ids[w]
for f in pron:
    if f in ids or f in alias:continue
    for pos in 'nvar':
        m=wn.morphy(f,pos)
        if m:
            m=gb(m.replace('_',' '))
            if m in ids and m!=f:alias[f]=ids[m];break
print('kept',len(words),'aliases',len(alias))
out=bytearray();S=lambda s:struct.pack('<H',len(s.encode()))+s.encode()
recs=[];flag=0;cnt=0
for w in words:
    o=ent[w];r=bytearray();hasex=bool(o['lit']) or any(s.ex for s in o['s'])
    cand=hasex and not o['slur'] and w not in block and o['z']<5.3
    cnt+=cand
    r+=bytes([(1 if cand else 0)|(2 if count(w,o) else 0),int(o['z']*30),len(o['s'])])+proj(wv(w,o))+S(w)+S(o['p'])
    r+=S(o['lit'][0] if o['lit'] else '')+S(o['lit'][1] if o['lit'] else '')
    base=unit(wv(w,o))
    for s in o['s']:
        g=sum((V[t]/np.linalg.norm(V[t])/np.sqrt(1+df[t]) for t in s.toks if t in V),np.zeros(300,np.float32))
        r+=bytes([['noun','verb','adjective','adverb'].index(s.pos)|s.lex<<2])+proj(unit(g)+.6*base if g.any() else base)+S(s.df)+S(s.ex)
    recs.append(bytes(r))
print('candidates',cnt)
al=sorted(alias.items());ab=[S(k)+struct.pack('<I',v) for k,v in al]
def table(rs):
    off=[];p=0
    for r in rs:off.append(p);p+=len(r)
    return struct.pack('<I',len(rs))+struct.pack(f'<{len(rs)}I',*off)+b''.join(rs)
t1=table(recs);t2=table(ab)
open(H+'words.bin','wb').write(b'CTH1'+struct.pack('<II',K,12+len(t1))+t1+t2)
print('size',(12+len(t1)+len(t2))/1e6)
