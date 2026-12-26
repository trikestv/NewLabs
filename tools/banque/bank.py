# Fabrique la banque : retire les doublons, nomme, règle le volume, range en paquets MP3 et compose les packs.
import json, pickle, re, os, collections, subprocess, numpy as np, soundfile as sf, sys, shutil
from scipy.signal import resample_poly; from math import gcd
S,L,SUB,TAGP=pickle.load(open('etape.pkl','rb')); E=np.load('emb.npz'); OUT=sys.argv[1]
# ── VCSL : percussions acoustiques ──
SUB['bassloop']=SUB['bass']; SUB.setdefault('noise',('Bruit','Noise'))
V=json.load(open('vcsl.json'))
def vm(v):
    x,sr=sf.read(v['file'],always_2d=True); m=x.mean(1); e=np.abs(m); pk=e.max(); on=np.where(e>pk*.01)[0]; a=max(0,on[0]-int(.002*sr)); b=min(len(m),on[-1]+int(.05*sr)); y=m[a:b]; F=np.abs(np.fft.rfft(y[:1<<16]*1.0,1<<16))**2; f=np.fft.rfftfreq(1<<16,1/sr); s=F.sum()+1e-12
    return dict(a=a,b=b,dur=min((b-a)/sr,7.0),cent=float(np.exp((np.log(f[1:]+1)*F[1:]).sum()/F[1:].sum())),low=float(F[f<160].sum()/s),rms=float(20*np.log10(np.sqrt((y**2).mean())/pk)),side=0.3 if x.shape[1]>1 else 0,pk=float(pk),att=1,dec=100)
W=[dict(id='v%d'%i,k='shot',f=v['f'],l='',sc=1,m=vm(v),v=v,c=dict(u='Versilian Studios',t=v['k'],tags=['acoustic'],bpm=0)) for i,v in enumerate(V)]
# ── Doublons et trop grand nombre de sons d'un même auteur ──
def dedupe(X,th,cap):
    X=sorted(X,key=lambda x:-x['sc']-(.05 if x['m']['side']>.05 else 0)); K=collections.defaultdict(list); au=collections.Counter(); o=[]
    for x in X:
        e=E[str(x['id'])].astype('f4'); f=x['f']; A=K[f]; q=(x['c']['u'],f)
        if au[q]>=cap: continue
        if A and max(float(a@e) if abs(d-x['m']['dur'])<.15*max(d,.1) else 0 for a,d in A)>th: continue
        A.append((e,x['m']['dur'])); au[q]+=1; o.append(x)
    return o
S0,L0=len(S),len(L); S=dedupe(S,.975,42)+W; L=[x for x in L if x['m']['dur']<=24]; L=dedupe(L,.965,26); print('sans doublons',S0,'->',len(S),'|',L0,'->',len(L))
# ── Étiquettes propres ──
G=[('trap',r'trap'),('drill',r'drill|uk.?drill'),('house',r'house|deep.?house'),('techno',r'techno|minimal'),('trance',r'trance'),('dubstep',r'dubstep|dub.?step|wobble'),('hip-hop',r'hip.?hop|hiphop|rap|boom.?bap'),('lo-fi',r'lo.?fi|lofi|dusty'),('funk',r'funk\w*'),('soul',r'soul|r.?b|rnb'),('jazz',r'jazz\w*|swing'),('rock',r'rock'),('metal',r'heavy.?metal|death.?metal|black.?metal|metal.?core|thrash|djent'),('reggae',r'reggae|dub|dancehall|ragga'),('afro',r'afro\w*|africa\w*|djembe'),('latin',r'latin|salsa|samba|bossa\w*|reggaeton|cuban\w*|brazil\w*'),('breakbeat',r'break\w*|jungle|dnb|d.?n.?b|drum.?(and|n).?bass'),('ambient',r'ambient|atmosph\w*|chill\w*'),('cinema',r'cinematic|epic|dramatic|suspense|horror|film'),('synthwave',r'synthwave|retro|80s'),('phonk',r'phonk|memphis'),('electro',r'electro|electronic\w*|edm'),('disco',r'disco'),('pop',r'pop'),('blues',r'blues'),('monde',r'world|tribal|ethnic|oriental|arab\w*|indian|asian'),('industriel',r'industrial'),('8 bits',r'8.?bit|chiptune|bit.?crush\w*'),('acoustique',r'acoustic|live|real'),('vintage',r'vintage|old|analog\w*'),('saturé',r'distort\w*|dirty|hard'),
   ('guitare',r'guitar\w*'),('piano',r'piano'),('synthé',r'synth\w*'),('cordes',r'strings?|violin|cello'),('cuivres',r'brass|trumpet|horn|sax\w*'),('808',r'808'),('conga',r'conga\w*'),('bongo',r'bongo\w*'),('djembé',r'djembe'),('shaker',r'shaker|maraca\w*'),('tambourin',r'tambou?rine'),('cloche',r'bells?|cowbell')]
G=[(a,re.compile(r'(?<![a-z])(?:'+b+r')(?![a-z])',re.I)) for a,b in G]
def tags(x): t=(x['c']['t']+' '+' '.join(x['c']['tags'])).replace('_',' ').replace('-',' '); return [a for a,q in G if q.search(t)]
# ── Tonalité des boucles : titre d'abord, sinon profil de hauteurs avec un seuil ──
NT={'c':0,'db':1,'c#':1,'d':2,'eb':3,'d#':3,'e':4,'f':5,'gb':6,'f#':6,'g':7,'ab':8,'g#':8,'a':9,'bb':10,'a#':10,'b':11}; KM=np.array([6.35,2.23,3.48,2.33,4.38,4.09,2.52,5.19,2.39,3.66,2.29,2.88]); Km=np.array([6.33,2.68,3.52,5.38,2.60,3.53,2.54,4.75,3.98,2.69,3.34,3.17])
def tkey(x):
    t=(x['c']['t']+' '+' '.join(x['c']['tags'])).replace('_',' ').lower(); m=re.search(r'(?<![a-z])([a-g](?:#|b(?![a-z])|.?sharp|.?flat)?)[\s-]?(maj(?:or)?|min(?:or)?|m)(?![a-z])',t)
    if not m: return None
    n=m.group(1).replace('-',' ').replace(' sharp','#').replace('sharp','#').replace(' flat','b').replace('flat','b').strip(); k=NT.get(n); return None if k is None else k+(12 if m.group(2)[0]=='m' and not m.group(2).startswith('maj') else 0)
def akey(y,sr):
    c=np.zeros(12); n=8192; w=np.hanning(n); f=np.fft.rfftfreq(n,1/sr); ok=(f>55)&(f<1800); pc=(np.round(12*np.log2(np.maximum(f,1)/440))+69).astype(int)%12
    for i in range(0,len(y)-n,n//2): A=np.abs(np.fft.rfft(y[i:i+n]*w)); p=np.zeros_like(A); p[1:-1]=np.where((A[1:-1]>A[:-2])&(A[1:-1]>=A[2:]),A[1:-1],0); np.add.at(c,pc[ok],np.sqrt(p[ok]))
    if c.sum()<=0: return -1
    c=(c-c.mean())/(c.std()+1e-9); r=[(float(np.corrcoef(c,np.roll(P,k))[0,1]),k+o) for o,P in((0,KM),(12,Km)) for k in range(12)]; r.sort(reverse=True); rel=lambda k:(k-12+3)%12 if k>11 else k; nx=next(q for q in r[1:] if rel(q[1])!=rel(r[0][1])); return r[0][1] if r[0][0]>.72 and r[0][0]-nx[0]>.08 else -1
def rs(x,a,b=44100):
    if a==b: return x
    g=gcd(int(a),b); return resample_poly(x,b//g,int(a)//g,axis=0)
def load(x):
    m=x['m']; y,sr=sf.read(x['v']['file'] if 'v' in x else f"raw/{x['id']}",always_2d=True); y=y[:,:2]; y=y[m['a']:m['b']]
    if 'v' in x: y=y[:int(7*sr)]
    if x['k']=='loop': y=np.pad(y,((0,max(0,round(m['beats']*60/x['c']['bpm']*sr)-len(y))),(0,0)))
    y=y-y.mean(0); y=rs(y,sr); 
    if y.shape[1]==2 and (m['side']<.02): y=y.mean(1,keepdims=True)
    n=len(y); a,b=(88,int(44.1*(12 if n<44100 else 40))) if x['k']!='loop' else (100,160); a=min(a,n//8); b=min(b,n//3); y[:a]*=np.linspace(0,1,a)[:,None] if x['k']!='loop' or np.abs(y[0]).max()>.02 else 1; y[-b:]*=np.linspace(1,0,b)[:,None]
    pk=np.abs(y).max()+1e-9
    if x['k']=='loop': r=np.sqrt((y**2).mean()); y=y*min(.93/pk,.16/r)
    else: y=y*(.89/pk if x['f'] not in('ambi','texture') else min(.89/pk,.12/np.sqrt((y**2).mean())))
    return y.astype('f4')
# ── Noms ──
FEM={'snare','perc','reverse','cowbell','bass','ebass','bell','eguitar','aguitar','strings','sing','pad','riser','rain','water','city','crowd','night','door','drop','clock','mallet'}; PLU={'strings':'s','brass':'s','coin':'s','birds':'s','mallet':'s'}
AF={'grave':('grave','grave','deep'),'clair':('clair','claire','bright'),'court':('court','courte','short'),'long':('long','longue','long'),'sature':('saturé','saturée','gritty'),'doux':('doux','douce','soft'),'large':('large','large','wide'),'sourd':('sourd','sourde','muffled')}
Q={}
for f in {x['f'] for x in S}:
    X=[x['m'] for x in S if x['f']==f]; Q[f]={k:np.quantile([m[k] for m in X],[.25,.75]) for k in('cent','dur','rms')}
def adj(x):
    m,q=x['m'],Q.get(x['f']); o=[]
    if q is None: return o
    if m['cent']<q['cent'][0]: o.append('grave' if x['f'] in('kick','bass','tom','impact','perc','note') else 'sourd')
    elif m['cent']>q['cent'][1]: o.append('clair')
    if m['rms']>q['rms'][1]: o.append('sature' if x['f'] in('kick','snare','clap','tom','bass') else 'large' if m['side']>.25 else '')
    elif m['rms']<q['rms'][0] and x['f'] not in('kick',): o.append('doux' if x['f'] in('note','stab','vox','perc','snare') else '')
    if m['dur']<q['dur'][0]: o.append('court')
    elif m['dur']>q['dur'][1]: o.append('long')
    return [a for a in o if a][:2]
def mood(x,a):
    m=x['m']; o=[]; q=Q.get(x['f'])
    if q is not None:
        if m['cent']<q['cent'][0]: o+=['dark'];
        if m['cent']>q['cent'][1]: o+=['bright']
        if m['rms']>q['rms'][1]: o+=['hard']
        if m['rms']<q['rms'][0]: o+=['soft']
    if x['k']=='shot': o+=['short'] if m['dur']<.25 else ['long'] if m['dur']>2.5 else []
    if m['low']>.55: o+=['deep']
    if m['side']>.3: o+=['wide']
    t=' '.join(x['c']['tags']).lower()
    if re.search(r'dark|horror|creepy|scary|sad',t) and 'dark' not in o: o+=['dark']
    if re.search(r'soft|calm|gentle|chill',t) and 'soft' not in o: o+=['soft']
    return o
nb=collections.Counter()
def label(x):
    T=x['tg']
    if x['k']=='loop':
        l=x['l']; fr,en={'drums':('Batterie','Drums'),'perc':('Percussions','Percussion'),'bass':('Basse','Bass'),'vox':('Voix','Vocals'),'glitch':('Séquence glitch','Glitch sequence'),'texture':('Texture','Texture')}.get(x['f'],(None,None))
        if not fr: fr,en={'piano':('Piano','Piano'),'epiano':('Piano électrique','Electric piano'),'organ':('Orgue','Organ'),'eguitar':('Guitare électrique','Electric guitar'),'aguitar':('Guitare acoustique','Acoustic guitar'),'strings':('Cordes','Strings'),'brass':('Cuivres','Brass'),'wind':('Instrument à vent','Wind instrument'),'bell':('Cloches','Bells'),'mallet':('Lames','Mallets'),'pad':('Nappe','Pad'),'arp':('Arpège','Arpeggio'),'stab':('Accords synthé','Synth chords'),'pluck':('Pluck','Pluck'),'song':('Instrumentale','Instrumental')}.get(l,('Synthé','Synth'))
        g=next((t for t in T if t in('trap','drill','house','techno','trance','dubstep','hip-hop','lo-fi','funk','soul','jazz','rock','metal','reggae','afro','latin','breakbeat','ambient','synthwave','phonk','disco','blues','electro')),''); ge={'afro':'afro','latin':'latin'}.get(g,g)
        b=f" {g}" if g else ''; be=f" {ge}" if ge else ''; k=(fr+b,round(x['c']['bpm'])); nb[k]+=1; n=f" {round(x['c']['bpm'])}"; z=f" n°{nb[k]}" if nb[k]>1 else ''; ze=f" #{nb[k]}" if nb[k]>1 else ''; return fr+b+n+z,(be.strip().capitalize()+' '+en.lower() if be else en)+n+ze
    if 'v' in x: fr,en=x['v']['fr'],x['v']['en']; k=fr; nb[k]+=1; return f"{fr} {nb[k]}",f"{en} {nb[k]}"
    l=x['l']; fr,en=SUB[l]; t=' '.join(x['c']['tags']).lower()+' '+x['c']['t'].lower(); g='f' if l in FEM else 'm'
    if x['f']=='perc':
        for w,a,b in TAGP['perc']:
            if re.search(r'(?<![a-z])'+w,t): fr,en=a,b; g='f' if w in('conga','clave','cowbell','maraca') else 'm'; l=''; break
    if x['f']=='kick': fr,en,g='Kick','Kick','m'
    if x['f']=='bass' and l=='sub': fr,en,g='808','808','f'
    if l=='sub' and x['f']=='impact': fr,en,g='Impact','Impact','m'
    if l=='taiko' and x['f']=='impact': fr,en,g='Impact','Impact','m'
    A=adj(x); p=PLU.get(l,'') if x['f'] in('note','foley','ambi') or l in PLU else ''; inf=lambda a:(AF[a][1 if g=='f' else 0]+(p if not AF[a][0].endswith(('s','x')) or g=='f' else '')); a=' '.join(inf(q) for q in A); ae=' '.join(AF[q][2] for q in A); k=(fr,a); nb[k]+=1; n=nb[k]; return ' '.join(q for q in(fr,a,str(n)) if q),' '.join(q for q in((ae.capitalize()+' '+(en if en.isupper() or en[0].isdigit() else en.lower())) if ae else en,str(n)) if q)
ALL=[]
for x in sorted(S,key=lambda x:(x['f'],x['l'],-x['sc']))+sorted(L,key=lambda x:(x['f'],x['c']['bpm'],-x['sc'])): x['tg']=tags(x); x['n']=label(x); x['mo']=mood(x,0); ALL.append(x)
# ── Paquets ──
shutil.rmtree(OUT,ignore_errors=True); os.makedirs(OUT); SR=44100; files={}; recs=[]; click=np.zeros((int(.35*SR),1),'f4'); click[int(.1*SR)]=.95
def flush(name,buf):
    ch=max(b.shape[1] for _,b in buf); parts=[np.repeat(click,ch,1)]; pos=len(click)
    for x,y in buf: y=np.repeat(y,ch,1) if y.shape[1]<ch else y; x['at']=pos/SR; x['len']=len(y)/SR; x['file']=name; gap=np.zeros((int(.06*SR),ch),'f4'); parts+=[y,gap]; pos+=len(y)+len(gap)
    z=np.concatenate(parts); w=f'/tmp/{name}.wav'; sf.write(w,z,SR,subtype='FLOAT'); subprocess.run(['ffmpeg','-v','error','-y','-i',w,'-c:a','libmp3lame','-q:a','3' if buf[0][0]['k']=='shot' else '4','-joint_stereo','1',f'{OUT}/{name}.mp3'],check=True); os.remove(w); files[name]=[round(len(z)/SR,2),ch]
def w32(y): n=32; c=np.abs(y).max(1); v=np.array([c[int(i*len(c)/n):max(int(i*len(c)/n)+1,int((i+1)*len(c)/n))].max() for i in range(n)]); return ''.join(str(int(min(9,q*9.99))) for q in v/(v.max()+1e-9))
cur=None; buf=[]; sec=0; no=collections.Counter()
for x in ALL:
    y=load(x); st=y.shape[1]; key=('b_' if x['k']=='loop' else '')+x['f']+('s' if st>1 else 'm'); lim=(60 if x['k']=='loop' else 55)
    x['w']=w32(y); x['key']=-1
    if x['k']=='loop' and x['f'] in('melo','bass','vox'): k=tkey(x); x['key']=k if k is not None else akey(y.mean(1),SR)
    if buf and (key!=cur or sec+len(y)/SR>lim): no[cur]+=1; flush(f'{cur}{no[cur]}',buf); buf=[]; sec=0
    cur=key; buf.append((x,y)); sec+=len(y)/SR
if buf: no[cur]+=1; flush(f'{cur}{no[cur]}',buf)
pickle.dump((ALL,files),open('banque.pkl','wb')); sz=sum(os.path.getsize(f'{OUT}/{f}') for f in os.listdir(OUT)); print('fichiers',len(files),'Mo',sz/1e6,'boucles Mo',sum(os.path.getsize(f'{OUT}/{f}') for f in os.listdir(OUT) if f.startswith('b_'))/1e6); print(collections.Counter((x['k'],x['f']) for x in ALL)); import random
for x in random.Random(5).sample(ALL,24): print(x['n'],x['tg'][:4],x['mo'],round(x['len'],2),x['key'])
