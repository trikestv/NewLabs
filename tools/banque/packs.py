# Packs par style : chaque son est noté par ses étiquettes, son tempo et sa ressemblance avec le style (modèle CLAP), puis réparti sans trop de reprises.
import json, pickle, numpy as np, collections, sys, re, onnxruntime as ort; from tokenizers import Tokenizer
ALL,files=pickle.load(open('banque.pkl','rb')); E=np.load('emb.npz'); X=ort.InferenceSession('clap/text_model_quantized.onnx'); tk=Tokenizer.from_file('clap/tokenizer.json'); tk.enable_padding(pad_id=1,pad_token='<pad>')
def text(L): e=tk.encode_batch(L); f={'input_ids':np.array([q.ids for q in e]),'attention_mask':np.array([q.attention_mask for q in e])}; v=X.run(None,{k.name:f[k.name] for k in X.get_inputs()})[0]; return v/np.linalg.norm(v,axis=1,keepdims=True)
D=[ # id, nom, anglais, descriptions, couleur, étiquettes, invite, tempos, dosage particulier
('trap','Trap','Trap','808 longues, charleys nerveux, claps secs','Long 808s, busy hats, dry claps','#F28CC8',['trap','808'],'trap hip hop',[(130,165),(65,82)],{'bass':8,'hat':8,'clap':5}),
('drill','Drill','Drill','Basses glissantes, percussions décalées, ton sombre','Sliding basses, offbeat percussion, dark tone','#6FB3FF',['drill','trap','808'],'dark uk drill',[(138,150),(69,75)],{'bass':8,'perc':8,'hat':7}),
('rapfr','Rap français','French rap','Kicks lourds, pianos et guitares mélancoliques','Heavy kicks, melancholic pianos and guitars','#FF7A90',['hip-hop','piano','guitare','cordes'],'melancholic rap with piano',[(80,102),(138,150)],{'note':8,'melo':6}),
('hiphop','Hip-hop','Hip-hop','Batteries qui claquent, vinyle et cuivres','Cracking drums, vinyl and brass','#F9A03F',['hip-hop','funk','breakbeat','cuivres','vintage'],'boom bap hip hop',[(80,102)],{'drums':9,'snare':6,'glitch':4}),
('rnb','R&B','R&B','Claquements de doigts, basses rondes, accords doux','Finger snaps, round basses, soft chords','#FF9F5A',['soul','piano','jazz'],'smooth soul r&b',[(60,98)],{'clap':7,'note':8,'melo':5}),
('afro','Afrobeat','Afrobeats','Congas, shakers et djembés, batteries dansantes','Congas, shakers and djembes, dancing drums','#3DDC97',['afro','conga','djembé','shaker','monde'],'african percussion afrobeat',[(95,118)],{'perc':16,'lperc':8,'kick':4,'snare':3}),
('amapiano','Amapiano','Amapiano','Percussions profondes, shakers, basses percutées','Deep percussion, shakers, struck basses','#FACC15',['afro','house','shaker','conga'],'deep amapiano house percussion',[(106,120)],{'perc':14,'bass':7,'lperc':6}),
('dancehall','Dancehall','Dancehall','Rythmes syncopés, basses reggae, échos','Syncopated beats, reggae basses, echoes','#22D3EE',['reggae'],'dancehall reggae dub',[(70,110)],{'drums':7,'perc':8,'lbass':5}),
('reggaeton','Reggaeton','Reggaeton','Caisses claires sèches, percussions latines','Dry snares, Latin percussion','#FF6B5B',['latin','conga','bongo','reggae'],'reggaeton latin percussion',[(86,104)],{'perc':12,'snare':7,'lperc':5}),
('pop','Pop','Pop','Batteries nettes, claps larges, mélodies claires','Clean drums, wide claps, bright melodies','#F9C74F',['pop','acoustique','disco','guitare'],'bright pop music',[(98,130)],{'clap':6,'melo':6}),
('rock','Rock','Rock','Batterie acoustique, guitares et basse électriques','Acoustic drums, electric guitars and bass','#FF8A5C',['rock','metal','blues','guitare','acoustique'],'rock electric guitar and acoustic drums',[(85,180)],{'cymbal':6,'tom':6,'melo':8,'note':7}),
('house','House','House','Kicks ronds, charleys ouverts, stabs d’accords','Round kicks, open hats, chord stabs','#C6E265',['house','disco','funk'],'house music',[(116,130)],{'kick':8,'hat':8,'stab':6,'drums':8}),
('techno','Techno','Techno','Kicks durs, bruits métalliques, séquences froides','Hard kicks, metallic noise, cold sequences','#9DB2FF',['techno','industriel','trance'],'hard industrial techno',[(124,150)],{'kick':9,'glitch':8,'drums':8}),
('lofi','Lo-fi','Lo-fi','Batteries poussiéreuses, vinyle, pianos feutrés','Dusty drums, vinyl, felted pianos','#FFB26B',['lo-fi','vintage','jazz','piano'],'lofi chill hip hop with vinyl noise',[(60,92)],{'texture':6,'note':8,'foley':5}),
('phonk','Phonk','Phonk','Cloches, 808 saturées, batteries sales','Cowbells, driven 808s, dirty drums','#D946EF',['phonk','808','saturé','cloche','hip-hop'],'distorted memphis phonk with cowbell',[(110,165),(60,80)],{'bass':8,'perc':8,'drums':7}),
('cine','Cinématique','Cinematic','Impacts, montées, gros tambours et cordes','Impacts, risers, big drums and strings','#A78BFA',['cinema','cordes','cuivres'],'epic cinematic trailer',[(55,200)],{'impact':14,'riser':8,'whoosh':8,'tom':8,'texture':8,'kick':2,'snare':2,'clap':0,'hat':0,'drums':2,'bass':3}),
('ambient','Ambient','Ambient','Nappes, textures et paysages sonores','Pads, textures and soundscapes','#8FC7D9',['ambient'],'calm ambient soundscape',[(55,110)],{'texture':16,'ambi':14,'note':10,'kick':1,'snare':0,'clap':0,'hat':0,'drums':1,'bass':2,'melo':5}),
('edm','EDM','EDM','Montées, impacts, basses synthé et claps énormes','Risers, impacts, synth basses and huge claps','#8B5CF6',['electro','trance','dubstep','synthé'],'energetic edm festival electro',[(124,132),(138,152)],{'riser':7,'whoosh':6,'impact':5,'lbass':6,'stab':5})]
BASE=dict(kick=6,snare=5,clap=4,hat=6,cymbal=2,tom=2,perc=5,bass=5,stab=3,note=5,vox=2,riser=2,impact=2,whoosh=3,glitch=2,texture=1,ambi=0,foley=1,drums=6,lbass=3,melo=4,lperc=3)
EN=dict(kick='kick drum',snare='snare drum',clap='clap',hat='hi-hat',cymbal='cymbal',tom='tom drum',perc='percussion',bass='bass note',stab='synth stab',note='melodic note',vox='vocal',riser='riser',impact='impact',whoosh='transition',glitch='glitch',texture='texture',ambi='ambience',foley='sound',drums='drum loop',lbass='bass line',melo='melody loop',lperc='percussion loop')
fam=lambda x: {'bass':'lbass','perc':'lperc'}.get(x['f'],x['f']) if x['k']=='loop' else x['f']
G=collections.defaultdict(list)
for i,x in enumerate(ALL): x['i']=('b' if x['k']=='loop' else 's')+str(i+1); G[fam(x)].append(x)
pos=[f for f in BASE]; T={}; pr=[(d[0],f) for d in D for f in pos]; v=text([f"{next(d[7] for d in D if d[0]==a)} {EN[f]}" for a,f in pr]); 
for k,q in zip(pr,v): T[k]=q
use=collections.Counter(); P=[]
for d in sorted(D,key=lambda d:-sum(d[9].values())):
    cnt={**BASE,**d[9]}; ids=[]
    for f,n in cnt.items():
        L=G.get(f,[])
        if not n or not L: continue
        M=np.array([E[str(x['id'])].astype('f4')@T[(d[0],f)] if str(x['id']) in E else 0.25 for x in L]); M=(M-M.mean())/(M.std()+1e-9); sc=[]
        for x,m in zip(L,M):
            s=m*.6+sum(1.3 for t in d[6] if t in x['tg'])-use[x['i']]*1.1+(x['sc']-.4)*1.5
            if x['k']=='loop': s+=1.4 if any(a<=x['c']['bpm']<=b for a,b in d[8]) else -2.2
            sc.append(s)
        a=collections.Counter()
        for j in np.argsort(-np.array(sc)):
            x=L[j]
            if a[x['c']['u']]>=max(2,n//3): continue
            a[x['c']['u']]+=1; ids.append(x['i']); use[x['i']]+=1
            if sum(a.values())>=n: break
    P.append((d,ids))
order={d[0]:i for i,d in enumerate(D)}; P.sort(key=lambda p:order[p[0][0]])
A=sorted({x['c']['u'] for x in ALL}); ai={a:i for i,a in enumerate(A)}; TG=sorted({t for x in ALL for t in x['tg']}); ti={t:i for i,t in enumerate(TG)}; r=lambda v,n=4: round(float(v),n)
sons=[[x['i'],x['n'][0],x['n'][1],x['f'],int(x['m'].get('beats',0)) if x['k']=='loop' else 0,x['file'],r(x['at']),r(x['len']),r(x['c']['bpm'],2) if x['k']=='loop' else 0,x['key'],[ti[t] for t in x['tg']],x['mo'],x['w'],ai[x['c']['u']],x['id'] if isinstance(x['id'],int) else 'VCSL : '+x['v']['p'].split('/')[2]] for x in ALL]
J=dict(v=1,sons=sons,packs=[dict(id=d[0],n=d[1],e=d[2],d=d[3],de=d[4],c=d[5],s=ids) for d,ids in P],files=files,auteurs=A,tags=TG); s=json.dumps(J,ensure_ascii=False,separators=(',',':')); open(sys.argv[1]+'/index.json','w').write(s)
print(len(sons),'sons',len(A),'auteurs',len(s)//1024,'ko'); [print(d[1],len(ids),round(np.mean([use[i] for i in ids]),2),[next(x for x in ALL if x['i']==i)['n'][0] for i in ids[-6:]]) for d,ids in P]; print('sons dans au moins un pack',len(use))
# sources complètes, pour la licence
with open(sys.argv[1]+'/sources.txt','w') as f:
    f.write('Banque de sons NewLabs. Tous les sons sont sous licence CC0 1.0 (domaine public).\nUne ligne par son : nom dans NewLabs | titre d’origine | auteur | page d’origine\n\n')
    for x in ALL: f.write(f"{x['n'][0]} | {x['c']['t']} | {x['c']['u']} | "+(f"https://freesound.org/s/{x['id']}/" if isinstance(x['id'],int) else f"https://github.com/sgossner/VCSL/blob/master/{x['v']['p']}")+'\n')
