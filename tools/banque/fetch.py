import json, os, io, time, sys, threading
import pyarrow.parquet as pq, pyarrow as pa, requests, soundfile as sf
from concurrent.futures import ThreadPoolExecutor, as_completed
B='https://huggingface.co/datasets/benjamin-paine/freesound-laion-640k/resolve/main/data/'
P=json.load(open('pick.json')); os.makedirs('raw',exist_ok=True); os.makedirs('ok',exist_ok=True)
class Rng(io.RawIOBase):  # fichier virtuel : le bloc voulu est en mémoire, le reste est lu à la demande
    def __init__(s,url): s.u=url; s.p=0; s.ses=requests.Session(); r=s.ses.head(url,allow_redirects=True,timeout=60); s.n=int(r.headers['content-length']); s.c={}
    def seekable(s): return True
    def readable(s): return True
    def tell(s): return s.p
    def seek(s,o,w=0): s.p=o if w==0 else s.p+o if w==1 else s.n+o; return s.p
    def get(s,a,b):
        for (x,y),d in s.c.items():
            if x<=a and b<=y: return d[a-x:b-x]
        for k in range(6):
            try:
                r=s.ses.get(s.u,headers={'Range':f'bytes={a}-{b-1}'},timeout=120); r.raise_for_status(); d=r.content
                if len(d)==b-a: s.c[(a,b)]=d; return d
            except Exception as e: err=e
            time.sleep(1+2*k)
        raise IOError('lecture')
    def read(s,n=-1):
        if n<0: n=s.n-s.p
        n=min(n,s.n-s.p); d=s.get(s.p,s.p+n); s.p+=n; return d
def one(i):
    (f,rg,off,sz),L=P[i]; done=f'ok/{i}'
    if os.path.exists(done): return 0
    r=Rng(B+f); p=pq.ParquetFile(r); r.c.clear(); t=p.read_row_group(rg,columns=['audio.bytes']); col=t.column(0); n=0
    for x in L:
        v=col[x['ri']].as_py(); v=v['bytes'] if isinstance(v,dict) else v
        if not v: continue
        try: h=sf.info(io.BytesIO(v))
        except Exception: continue
        d=h.duration; lim=45 if x['k']=='loop' else 25 if x['c'] in('ambience','texture') else 9
        if d>lim or d<0.02 or h.samplerate<32000: continue
        open(f"raw/{x['id']}",'wb').write(v); n+=1
    open(done,'w').write(str(n)); return n
t=time.time(); d=n=0
with ThreadPoolExecutor(4) as ex:
    fu={ex.submit(one,i):i for i in range(len(P))}
    for q in as_completed(fu):
        d+=1
        try: n+=q.result()
        except Exception as e: print('ECHEC',fu[q],repr(e)[:150],flush=True)
        if d%25==0: print(d,n,round(time.time()-t),flush=True)
print('FIN',d,n,round(time.time()-t))
