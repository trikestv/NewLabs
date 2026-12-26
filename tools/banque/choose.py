# Choix final : garde ce que l'étiquette ET l'écoute confirment, nomme en français, compose les packs.
import json, collections, re, numpy as np
P=json.load(open('pick.json')); C={str(x['id']):x for _,L in P for x in L}; M={k:v for k,v in json.load(open('mes.json')).items() if v}; E=np.load('emb.npz')
OKL={'kick':('kick','sub','tom','taiko'),'snare':('snare','clap','rim'),'clap':('clap','snap','snare'),'hat':('hat','ohat','shaker','tamb'),'cymbal':('crash','ride','gong','ohat','reverse'),'tom':('tom','conga','taiko','djembe','kick'),
 'perc':('conga','shaker','tamb','cowbell','djembe','perc','taiko','rim','mallet','click','snap'),'rim':('rim','click','cowbell','snap','perc'),'bass':('sub','bass','ebass','bassloop'),'stab':('stab','pluck','organ','brass','strings','lead','piano','epiano'),
 'pluck':('pluck','bell','mallet','epiano','piano'),'keys':('piano','epiano','organ','pluck','bell','mallet'),'guitar':('eguitar','aguitar','ebass','pluck'),'orch':('strings','brass','wind','stab'),'vox':('sing','beatbox'),'synth':('lead','pad','arp','pluck','stab','bass'),
 'riser':('riser','whoosh','reverse','noise','laser'),'impact':('impact','thunder','sub','taiko','kick'),'whoosh':('whoosh','reverse','wind_n','riser','laser'),'glitch':('glitch','laser','scratch','vinyl','noise','beep','perc'),
 'texture':('drone','pad','vinyl','noise','wind_n','rain'),'ambience':('rain','thunder','wind_n','birds','water','fire','city','crowd','night'),'foley':('door','metal','glass','coin','paper','click','camera','drop','steps','clock','engine')}
FAM={'rim':'perc','pluck':'note','keys':'note','guitar':'note','orch':'note','synth':'note','ambience':'ambi'}
SUB={'kick':('Kick','Kick'),'snare':('Caisse claire','Snare'),'clap':('Clap','Clap'),'snap':('Claquement de doigts','Finger snap'),'hat':('Charley fermé','Closed hat'),'ohat':('Charley ouvert','Open hat'),'crash':('Crash','Crash'),'ride':('Ride','Ride'),'gong':('Gong','Gong'),'reverse':('Cymbale inversée','Reversed cymbal'),'tom':('Tom','Tom'),'rim':('Rim','Rim'),
 'conga':('Conga','Conga'),'shaker':('Shaker','Shaker'),'tamb':('Tambourin','Tambourine'),'cowbell':('Cloche','Cowbell'),'djembe':('Djembé','Djembe'),'perc':('Percussion','Percussion'),'taiko':('Gros tambour','Big drum'),'mallet':('Lames','Mallets'),'click':('Clic','Click'),'sub':('808','808'),'bass':('Basse synthé','Synth bass'),'ebass':('Basse électrique','Electric bass'),
 'stab':('Stab','Stab'),'pluck':('Pluck','Pluck'),'bell':('Cloche mélodique','Bell'),'piano':('Piano','Piano'),'epiano':('Piano électrique','Electric piano'),'organ':('Orgue','Organ'),'eguitar':('Guitare électrique','Electric guitar'),'aguitar':('Guitare acoustique','Acoustic guitar'),'strings':('Cordes','Strings'),'brass':('Cuivres','Brass'),'wind':('Vent','Wind instrument'),'sing':('Voix chantée','Sung voice'),'beatbox':('Beatbox','Beatbox'),
 'lead':('Lead','Lead'),'pad':('Nappe','Pad'),'arp':('Arpège','Arp'),'riser':('Montée','Riser'),'impact':('Impact','Impact'),'whoosh':('Souffle','Whoosh'),'glitch':('Glitch','Glitch'),'laser':('Zap','Zap'),'vinyl':('Vinyle','Vinyl'),'scratch':('Scratch','Scratch'),'noise':('Bruit','Noise'),'beep':('Bip','Beep'),'drone':('Bourdon','Drone'),
 'rain':('Pluie','Rain'),'thunder':('Tonnerre','Thunder'),'wind_n':('Vent dehors','Outdoor wind'),'birds':('Oiseaux','Birds'),'water':('Eau','Water'),'fire':('Feu','Fire'),'city':('Ville','City'),'crowd':('Foule','Crowd'),'night':('Nuit','Night'),'door':('Porte','Door'),'metal':('Métal','Metal'),'glass':('Verre','Glass'),'coin':('Pièces','Coins'),'paper':('Papier','Paper'),'camera':('Appareil photo','Camera'),'drop':('Goutte','Water drop'),'steps':('Pas','Footsteps'),'clock':('Horloge','Clock'),'engine':('Moteur','Engine')}
TAGP={'perc':[('bongo','Bongo','Bongo'),('djembe','Djembé','Djembe'),('conga','Conga','Conga'),('tabla','Tabla','Tabla'),('darbuka','Darbouka','Darbuka'),('cajon','Cajón','Cajon'),('triangle','Triangle','Triangle'),('maraca','Maracas','Maracas'),('guiro','Güiro','Guiro'),('tambourine','Tambourin','Tambourine'),('cowbell','Cloche à vache','Cowbell'),('clave','Clave','Clave'),('woodblock','Woodblock','Woodblock'),('castanet','Castagnettes','Castanets'),('shaker','Shaker','Shaker')]}
def rel(v,lo): return v>=lo
S=[]; drop=collections.Counter()
for k,m in M.items():
    c=C[k]; lab=dict(m['lab']); top=[x[0] for x in m['lab']]; s0=m['lab'][0][1]
    if c['k']=='loop': continue
    fam=c['c']; ok=[l for l in top[:3] if l in OKL.get(fam,())]
    if not ok: drop['écoute '+fam]+=1; continue
    l=ok[0]; sc=lab[l]
    if s0-sc>0.09 or sc<(0.30 if fam in('riser','whoosh','glitch','texture','foley','vox','synth','stab') else 0.34): drop['faible '+fam]+=1; continue
    if 'speech' in top[:2] or ('junk' in top[:2]) or ('song' in top[:2]): drop['parole']+=1; continue
    if m['clip']>0.02 and fam not in('kick','bass','impact','snare'): drop['sature']+=1; continue
    d=m['dur']; mx={'kick':1.6,'snare':1.5,'clap':1.5,'hat':2.2,'tom':2.5,'perc':2.5,'rim':1.2,'cymbal':8,'bass':6,'stab':5,'pluck':6,'keys':7,'guitar':7,'orch':7,'vox':6,'synth':8,'riser':9,'impact':8,'whoosh':6,'glitch':5,'texture':25,'ambience':25,'foley':5}[fam]
    if d>mx: drop['long '+fam]+=1; continue
    if fam=='kick' and (m['low']<0.25 or l not in('kick','sub')): drop['kick sans grave']+=1; continue
    if fam=='hat' and m['cent']<3000: drop['hat grave']+=1; continue
    if fam=='snare' and m['low']>0.6: drop['snare grave']+=1; continue
    if fam in('kick','snare','clap','hat','rim','perc','tom') and m['snr']<22: drop['bruit']+=1; continue
    f=FAM.get(fam,fam)
    if fam=='snare' and l=='clap' and sc>lab.get('snare',0)+.05: f='clap'
    if fam=='tom' and l in('conga','djembe'): f='perc'
    if fam=='riser' and l in('whoosh','reverse'): f='whoosh'
    if fam=='impact' and l=='kick' and m['dur']<.8: f='kick'
    if fam=='texture' and l=='rain': f='ambi'
    if fam=='perc' and l in ('taiko',): f='tom'
    if fam=='hat' and l=='hat' and d>0.55: l='ohat'
    if fam=='hat' and l=='ohat' and d<0.16: l='hat'
    S.append(dict(id=int(k),k='shot',f=f,l=l,sc=sc,m=m,c=c))
L=[]
for k,m in M.items():
    c=C[k]
    if c['k']!='loop': continue
    top=[x[0] for x in m['lab']]; lab=dict(m['lab']); l=top[0]; tx=(c['t']+' '+' '.join(c['tags'])).lower()
    if 'speech' in top[:2] or m['clip']>.05 or m['lab'][0][1]<.3: drop['boucle parole/faible']+=1; continue
    dr={'drumloop','percloop','kick','snare','clap','hat','ohat','ride','tom','conga','shaker','tamb','cowbell','djembe','perc','taiko','rim','crash'}
    if l in('song',): f='melo' if not re.search(r'drum|beat|perc|break|kick|snare',tx) else 'drums'; t='Mix' 
    elif l in dr: f='perc' if l in('percloop','conga','shaker','tamb','cowbell','djembe') and not re.search(r'drum|beat|break|kick|snare',tx) else 'drums'
    elif l in('bassloop','sub','bass','ebass'): f='bass'
    elif l in('sing','beatbox'): f='vox' if l=='sing' else 'drums'
    elif l in('noise','vinyl','drone','wind_n','rain','glitch','laser','riser','whoosh','scratch','impact'): f='texture' if l in('drone','noise','vinyl','wind_n','rain') else 'glitch'
    elif l in OKL['foley'] or l in('birds','city','crowd','night','water','fire','animal','junk'): drop['boucle bruit']+=1; continue
    else: f='melo'
    L.append(dict(id=int(k),k='loop',f=f,l=l,sc=m['lab'][0][1],m=m,c=c))
print(len(S),len(L),drop.most_common(40)); print(collections.Counter(x['f'] for x in S).most_common(),'\n',collections.Counter(x['f'] for x in L).most_common())
import pickle; pickle.dump((S,L,SUB,TAGP),open('etape.pkl','wb'))
