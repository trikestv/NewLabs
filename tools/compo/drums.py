import csv, io, zipfile, mido, numpy as np, pickle, collections
Z=zipfile.ZipFile('egmd.zip'); names={n.split('/',1)[1]:n for n in Z.namelist() if n.endswith(('.midi','.mid'))}
# 0 grosse caisse, 1 caisse claire, 2 charleston fermé, 3 ouvert, 4 tom grave, 5 tom médium, 6 tom aigu, 7 crash, 8 ride
MAP={35:0,36:0,38:1,40:1,37:1,42:2,22:2,44:2,46:3,26:3,43:4,58:4,45:5,47:5,48:6,50:6,49:7,55:7,57:7,52:7,51:8,59:8,53:8}
ST=['rock','funk','jazz','hiphop','latin','soul','afrocuban','punk','neworleans','country','pop','reggae','gospel','dance','afrobeat','blues','middleeastern']
seen=set(); O=[]; miss=0
for r in csv.DictReader(open('egmd.csv')):
    if r['id'] in seen or r['time_signature']!='4-4': continue
    f=names.get(r['midi_filename']); 
    if not f: miss+=1; continue
    seen.add(r['id']); m=mido.MidiFile(file=io.BytesIO(Z.read(f))); tb=m.ticks_per_beat; H=[]
    for tr in m.tracks:
        t=0
        for e in tr:
            t+=e.time
            if e.type=='note_on' and e.velocity>0 and e.note in MAP: H.append((t/tb*4,MAP[e.note],e.velocity))
    if len(H)<16 and r['beat_type']=='beat': continue
    S=int(max(h[0] for h in H)+.5)+1; S=(S+15)//16*16; X=np.zeros((S,9,3),np.float32)
    for t,k,v in H:
        s=int(t+.5)
        if s<S and v/127>X[s,k,1]: X[s,k]=(1,v/127,t-s)
    O.append((ST.index(r['style'].split('/')[0]),int(r['beat_type']=='fill'),int(r['bpm']),X))
print(len(O),miss,sum(len(x[3]) for x in O)/16,collections.Counter(ST[x[0]] for x in O if not x[1])); pickle.dump(O,open('drums.pkl','wb'))
