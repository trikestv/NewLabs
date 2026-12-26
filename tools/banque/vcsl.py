import re, collections, os, urllib.parse, requests, json, io, soundfile as sf
from concurrent.futures import ThreadPoolExecutor
L=[l.strip() for l in open('/home/claude/snd/VCSL.txt') if l.strip().endswith('.wav')]
I={ # dossier: (famille, fr, en, max)
'Agogo Bells':('perc','Agogô','Agogo',6),'Anvil':('perc','Enclume','Anvil',3),'Bell Tree':('note','Arbre à cloches','Bell tree',4),'Brake Drum':('perc','Tambour de frein','Brake drum',5),'Cabasa':('perc','Cabasa','Cabasa',4),'Cajon':('perc','Cajón','Cajon',8),'Claps':('clap','Clap acoustique','Acoustic clap',8),'Clash Cymbals 1':('cymbal','Cymbales frappées','Clash cymbals',6),'Clash Cymbals 2':('cymbal','Cymbales frappées claires','Bright clash cymbals',4),'Claves':('perc','Claves','Claves',5),'Cowbells':('perc','Cloche à vache','Cowbell',8),'Finger Cymbals':('perc','Cymbales à doigts','Finger cymbals',1),'Flexatone':('perc','Flexatone','Flexatone',4),'Gong 1':('cymbal','Gong','Gong',4),'Gong 2':('cymbal','Petit gong','Small gong',4),'Guiro':('perc','Güiro','Guiro',8),'Hand Bells, Nepalese':('note','Cloche népalaise','Nepalese bell',3),'Hi-Hat Cymbal':('hat','Charley acoustique','Acoustic hi-hat',10),'Mark Trees':('note','Carillon de barres','Mark tree',4),'Ratchet':('perc','Crécelle','Ratchet',4),'Shaker, Large':('perc','Grand shaker','Large shaker',5),'Shaker, Small':('perc','Petit shaker','Small shaker',7),'Slapstick':('perc','Fouet','Slapstick',3),'Sleigh Bells':('perc','Grelots','Sleigh bells',5),'Slit Drum':('perc','Tambour à fente','Slit drum',5),'Suspended Cymbal 1':('cymbal','Cymbale suspendue','Suspended cymbal',8),'Suspended Cymbal 2':('cymbal','Cymbale suspendue sombre','Dark suspended cymbal',7),'Tambourine 1':('perc','Tambourin','Tambourine',5),'Tambourine 2':('perc','Tambourin clair','Bright tambourine',5),'Triangles':('perc','Triangle','Triangle',8),'Vibraslap':('perc','Vibraslap','Vibraslap',3),'Woodblock':('perc','Woodblock','Woodblock',6),'Ocean Drum':('texture','Tambour océan','Ocean drum',3),'Bass Drum 1':('kick','Grosse caisse de concert','Concert bass drum',4),'Bass Drum 2':('kick','Grosse caisse d’orchestre','Orchestral bass drum',6),'Bongos':('perc','Bongos','Bongos',10),'Conga':('perc','Conga','Conga',12),'Darbuka':('perc','Darbouka','Darbuka',9),'Frame Drum':('perc','Tambour sur cadre','Frame drum',8),'Snare Drum, Modern 1':('snare','Caisse claire moderne','Modern snare',7),'Snare Drum, Modern 2':('snare','Caisse claire sèche','Dry snare',6),'Snare Drum, Modern 3':('snare','Caisse claire ouverte','Open snare',6),'Snare Drum, Rope Tension':('snare','Caisse claire à cordes','Rope snare',7),'Tom 1':('tom','Tom acoustique','Acoustic tom',7),'Tom 2':('tom','Tom acoustique grave','Low acoustic tom',7),'Timpani 1':('tom','Timbale','Timpani',7)}
G=collections.defaultdict(lambda: collections.defaultdict(list))
for l in L:
    d=l.split('/')
    if len(d)<4 or d[2] not in I: continue
    b='/'.join(d[3:])[:-4]; vs=[int(x) for x in re.findall(r'(?:v|vl|V)(\d+)',b)]; k=re.sub(r'(_|-|^)(v|vl|V)\d+|(_|-)(rr|RR)\d+|[-_]\d+$|_(Main|Mid|Close|Room|Far)|^(Main|Mid|Close)_','',b)
    if re.search(r'Far|Room|Mid',b): continue
    G[d[2]][k].append((max(vs or [0]),l))
S=[]
for ins,g in G.items():
    f,fr,en,mx=I[ins]; ks=sorted(g); step=max(1,len(ks)/mx); pick=[ks[int(i*step)] for i in range(min(mx,len(ks)))]
    if len(ks)<mx: # articulations peu nombreuses : ajoute des forces de frappe différentes
        extra=[(k,q) for k in ks for q in sorted(g[k])[: :max(1,len(g[k])//3)]]
    for n,k in enumerate(pick): S.append(dict(p=sorted(g[k])[-1][1],f=f,fr=fr,en=en,k=k,n=n+1))
print(len(S),'sons'); os.makedirs('raw_v',exist_ok=True); ses=requests.Session()
def dl(i):
    s=S[i]; o=f'raw_v/v{i}.wav'
    if not os.path.exists(o):
        r=ses.get('https://raw.githubusercontent.com/sgossner/VCSL/master/'+urllib.parse.quote(s['p']),timeout=60); r.raise_for_status(); open(o,'wb').write(r.content)
    s['file']=o; return 1
with ThreadPoolExecutor(8) as ex: print(sum(ex.map(dl,range(len(S)))))
json.dump(S,open('vcsl.json','w'),ensure_ascii=False); print([ (s['fr'],s['k']) for s in S[:14]])
