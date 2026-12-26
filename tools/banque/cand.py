import pyarrow.parquet as pq, re, collections, json, random
R=pq.read_table('cc0.parquet').to_pylist()
BAD=re.compile(r"\b(amen|sampled from|movie|trailer|trump|obama|hitler|nazi|porn|sex\w*|moan\w*|orgasm|fuck\w*|shit|bitch|nigg\w*|fart\w*|burp\w*|vomit|toilet|cough\w*|sneeze|scream\w*|gun\w*|rifle|pistol|weapon|speech|talk\w*|speaking|spoken|consonant|vowel|language|word|words|news|radio|tv|commercial|cover|remix|star.?wars|mario|zelda|minecraft|pokemon|nintendo|sega|sonic|windows|iphone|samsung|nokia|multisample|midi-velocity\w*|single-note|test|asmr|dubstep-screamer|kill|dead|baby|child\w*|kid\w*|gospel|church|quran|prayer|allah|jesus|anthem|national|christmas|jingle.bells|happy.birthday|field-recording-only|bohemian|beatles|queen|michael|jackson|kanye|drake|eminem|metallica|nirvana|james.brown|funky.drummer|break.?beat.?classic|apache|think.break)\b",re.I)
CAT=[ # (famille, regex titre, regex étiquettes obligatoire ou None)
('kick',r'\b(kicks?|bass.?drums?|bd|kick.?drum)\b'),('snare',r'\b(snares?|sd|snare.?drum)\b'),('clap',r'\b(claps?|handclaps?|finger.?snaps?|snaps?)\b'),('hat',r'\b(hi.?hats?|hihats?|hh|closed.?hat|open.?hat|hats?)\b'),
('cymbal',r'\b(crash(?!ing)|ride|cymbals?|splash.?cymbal|china.?cymbal|gong)\b'),('tom',r'\b(toms?|floor.?tom)\b'),('rim',r'\b(rim.?shots?|rim|side.?stick|cross.?stick|wood.?block|claves?)\b'),
('perc',r'\b(conga\w*|bongo\w*|shakers?|tambou?rines?|cowbells?|djembes?|triangle|maracas?|guiro|cabasa|timbales?|darbuka|tabla|cajon|agogo|udu|talking.?drum|log.?drum|percussion|perc|taiko|frame.?drum|castanets?|vibraslap|cuica)\b'),
('bass',r'\b(808|sub.?bass|bass.?(hit|shot|note|stab|drop|one)|reese|sub.?drop|wobble|bass)\b'),
('stab',r'\b(stabs?|chords?|orchestra.?hit|orch.?hit|synth.?hit|rave.?stab|hoover)\b'),('pluck',r'\b(plucks?|bells?|kalimba|music.?box|glockenspiel|marimba|vibraphone|xylophone|chimes?|tubular)\b'),
('keys',r'\b(piano|rhodes|organ|electric.?piano|harpsichord|keys|wurli\w*|clav\w*)\b'),('guitar',r'\b(guitars?|strum\w*|ukulele|banjo|mandolin|sitar|harp|koto|oud|lute)\b'),
('orch',r'\b(violins?|cello|strings?|viola|orchestra\w*|brass|trumpets?|trombone|horns?|sax\w*|flutes?|clarinet|oboe)\b'),('vox',r'\b(vocals?|vox|choir|chant|vocal.?chop|voice.?sample|humming|beatbox\w*|adlib\w*)\b'),
('synth',r'\b(synths?|leads?|pads?|arps?|arpeggio|sequence|acid|303)\b'),
('riser',r'\b(risers?|uplifters?|build.?ups?|rise|sweeps?|swell|snare.?roll)\b'),('impact',r'\b(impacts?|booms?|braam|downlifters?|sub.?drop|cinematic.?hit|explosion|hit.?fx)\b'),('whoosh',r'\b(whoosh\w*|swoosh\w*|swish\w*|reverse\w*|transition\w*)\b'),
('glitch',r'\b(glitch\w*|bit.?crush\w*|stutter\w*|zap\w*|laser\w*|bleeps?|noise.?hit|scratch\w*|turntable|vinyl|tape.?stop)\b'),
('texture',r'\b(drones?|texture\w*|ambient|atmosphere|soundscape|crackle|hiss)\b'),('ambience',r'\b(rain|thunder|wind|forest|birds?|ocean|sea.?waves|river|city|street|traffic|subway|train.?station|cafe|crowd|night|crickets|fire|fireplace|park|beach|market)\b'),
('foley',r'\b(door|coins?|keys?.?jingl\w*|camera|shutter|lighter|zipper|paper|glass|bottle|typewriter|cash.?register|clock|tick\w*|footsteps?|cloth|matches|switch|button|spray|can|water.?drop\w*|bubble\w*|heartbeat|breath\w*)\b')]
CAT=[(a,re.compile(b,re.I)) for a,b in CAT]
LOOP=re.compile(r'\b(loops?|beats?|looped|groove|break|riff|bassline|melody|drumloop|drum.?loop|bpm|\d{2,3}.?bpm)\b',re.I); BPM=re.compile(r'(?<!\d)(\d{2,3}(?:\.\d+)?)\s*[-_ ]?\s*bpm|bpm\s*[-_ :=]*(\d{2,3})(?!\d)',re.I)
out=[]
for r in R:
    tags=' '.join(r['tags'] or []); ti=(r['title'] or '').rstrip('. '); tx=ti+' '+tags; full=tx+' '+(r['description'] or '')
    if BAD.search(tx): continue
    if re.search(r'not my|from a (song|movie|film|cd|record)|copyright|sampled (from|off)|belongs to',full,re.I): continue
    m=BPM.search(full.replace('_',' ')); bpm=float(m.group(1) or m.group(2)) if m else 0; bpm=bpm if 55<=bpm<=200 else 0
    lp=bool(LOOP.search(tx.replace('_',' '))); c=None
    for a,q in CAT:
        if q.search(ti.replace('_',' ').replace('-',' ')): c=a; break
    if not c:
        for a,q in CAT:
            if any(q.fullmatch(t.replace('_',' ').replace('-',' ')) for t in (r['tags'] or [])): c=a; break
    if not c and not (lp and bpm): continue
    k='loop' if lp and bpm else 'shot' if not lp else None
    if not k: continue
    out.append(dict(id=r['freesound_id'],t=ti,tags=r['tags'] or [],u=r['username'],bpm=bpm,k=k,c=c or 'mix',f=r['file'],rg=r['rg'],ri=r['ri'],off=r['off'],sz=r['sz'],d=(r['description'] or '')[:300]))
print(len(out),collections.Counter((x['k'],x['c']) for x in out).most_common())
W={'kick':3,'snare':3,'clap':4,'hat':3,'cymbal':2.5,'tom':3,'rim':3,'perc':2,'bass':1.5,'stab':3,'pluck':1.2,'keys':1,'guitar':1,'orch':.8,'vox':1.5,'synth':.8,'riser':4,'impact':2.5,'whoosh':3,'glitch':1.5,'texture':.6,'ambience':.35,'foley':.35,'mix':1}
g=collections.defaultdict(list)
for x in out: g[(x['f'],x['rg'],x['off'],x['sz'])].append(x)
def val(L):
    s=0; seen=collections.Counter()
    for x in L: seen[(x['u'],x['c'])]+=1; s+=(7 if x['k']=='loop' else W[x['c']])/(seen[(x['u'],x['c'])]**.5)
    return s
G=sorted(g.items(),key=lambda q:-val(q[1])/(q[0][3]/1e6+15)); n=sz=0; pick=[]
for k,L in G:
    if sz>4.6e10: break
    pick.append((k,L)); sz+=k[3]; n+=len(L)
print(len(G),'groupes ; choisis',len(pick),'Go',sz/1e9,'candidats',n,collections.Counter((x['k'],x['c']) for _,L in pick for x in L).most_common(50))
json.dump([[list(k),L] for k,L in pick],open('pick.json','w'))
