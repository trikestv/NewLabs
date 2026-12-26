import csv, orjson, numpy as np, random, sys, os
from multiprocessing import Pool
csv.field_size_limit(10**8); keep=set(open('garder.txt').read().split('\n')); L=[]
for r in csv.DictReader(open('P/PDMX/PDMX.csv')):
    p=r['path'].replace('./data/','PDMX/data/')
    if p in keep: g=r['genres']; b=3 if any(k in g for k in('pop','rock','electronic','hiphop','rbfunk','jazz','soundtrack')) else 2 if 'folk' in g or 'world' in g else 1 if 'classical' in g else 0; L.append((p,b))
random.Random(1).shuffle(L); A=[x for x in L if x[1]!=1]; B=[x for x in L if x[1]==1][:9000]; L=A+B; random.Random(2).shuffle(L)
MAJ=np.zeros(12); MAJ[[0,2,4,5,7,9,11]]=1; Q=[(0,4,7),(0,3,7),(0,3,6)]; TP=np.zeros((36,12)); 
for r in range(12):
    for q,iv in enumerate(Q):
        for k,i in enumerate(iv): TP[q*12+r,(r+i)%12]=[1.25,1,.9][k]
TPn=TP/np.linalg.norm(TP,axis=1,keepdims=True)
def voix(t0,pick,off,q,S,k,bas,lo):
    on={}
    for n in t0['notes']:
        if n['is_grace'] or n['duration']<=0 or n['time']<off: continue
        s=round((n['time']-off)/q)
        if s>=S: continue
        if s not in on or pick(n['pitch'],on[s][0])==n['pitch']: on[s]=(n['pitch'],max(1,round(n['duration']/q)))
    if len(on)<24: return None
    med=np.median([v[0] for v in on.values()]); sh=-k
    while med+sh<bas: sh+=12
    while med+sh>=bas+12: sh-=12
    M=np.ones(S,np.uint8)
    for s in sorted(on):
        pi=on[s][0]+sh
        if pi<lo or pi>lo+36: continue
        M[s]=2+pi-lo; e=s+1
        while e<min(S,s+on[s][1]) and e not in on: M[e]=0; e+=1
    return M
def one(a):
    p,b=a
    try: d=orjson.loads(open('P/'+p,'rb').read())
    except Exception: return None
    ts=d['time_signatures']
    if not ts or any((t['numerator'],t['denominator']) not in((4,4),(2,2),(2,4)) for t in ts): return None
    R=d['resolution']; T=[t for t in d['tracks'] if not t['is_drum'] and len(t['notes'])>30]
    if not T: return None
    # la première mesure peut être incomplète : on cale la grille sur la deuxième barre
    bl=[x['time'] for x in d['barlines']]; off=(bl[1]%(4*R)) if len(bl)>1 and bl[1]<4*R else 0
    N=[(n['time']-off,n['duration'],n['pitch']) for t in T for n in t['notes'] if not n['is_grace'] and n['duration']>0 and n['time']>=off]
    if len(N)<50: return None
    end=max(n[0]+n[1] for n in N); S=min(int(end/R*4)+1,16*120); q=R/4
    if S<16*8: return None
    H=np.zeros((S//8+1,12)); pc=np.zeros(12); bass=np.full(S//8+1,999.)
    for t,du,pi in N:
        a0=t/q; a1=(t+du)/q
        for h in range(int(a0//8),min(int((a1-1e-6)//8),len(H)-1)+1):
            o=min(a1,(h+1)*8)-max(a0,h*8)
            if o>0: H[h,pi%12]+=o; bass[h]=min(bass[h],pi)
        pc[pi%12]+=du
    fit=[(pc*np.roll(MAJ,k)).sum() for k in range(12)]; k=int(np.argmax(fit))
    if fit[k]/pc.sum()<.93: return None
    H=np.roll(H,-k,1); bb=(bass-k)%12; ch=[]
    for h in range(len(H)):
        if H[h].sum()<1: ch.append(ch[-1] if ch else 0); continue
        v=H[h]/np.linalg.norm(H[h]); s=TPn@v
        for r in range(36):
            if bass[h]<900 and r%12==int(bb[h]): s[r]+=.12
        ch.append(int(np.argmax(s)))
    M=voix(T[0],max,off,q,S,k,60,48)
    if M is None: return None
    B=None
    if len(T)>1:
        low=min(T[1:],key=lambda t:np.median([n['pitch'] for n in t['notes']]))
        B=voix(low,min,off,q,S,k,36,24)
    # mode : majeur ou mineur, d'après les accords de tonique
    c=np.array(ch); mi=int((c==12+9).sum()*1.0>(c==0).sum()); return b,mi,M,np.array(ch,np.uint8),B
if __name__=='__main__':
    o=[]; n=0
    with Pool(2) as P_:
        for x in P_.imap_unordered(one,L,chunksize=40):
            n+=1
            if x: o.append(x)
            if n%5000==0: print(n,len(o),flush=True)
            if len(o)>=26000: break
    import pickle; pickle.dump(o,open('mel.pkl','wb')); print('FIN',n,len(o),sum(len(x[2]) for x in o)/16,'mesures')
