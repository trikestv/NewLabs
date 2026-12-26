# Mesure chaque candidat : coupe les silences, vérifie la longueur des boucles, décrit le timbre, puis « écoute » avec CLAP.
import json, os, sys, numpy as np, soundfile as sf, io, warnings, time
from scipy.signal import resample_poly, get_window
from math import gcd
warnings.filterwarnings('ignore'); os.environ['TRANSFORMERS_VERBOSITY']='error'
P=json.load(open('pick.json')); C={str(x['id']):x for _,L in P for x in L}
import onnxruntime as ort; from tokenizers import Tokenizer
so=ort.SessionOptions(); so.intra_op_num_threads=2; A=ort.InferenceSession('clap/audio_model.onnx',so); X=ort.InferenceSession('clap/text_model_quantized.onnx',so)
def _mel():
    f2m=lambda f: np.where(f>=1000,15+np.log(np.maximum(f,1e-9)/1000)*27/np.log(6.4),3*f/200); m2f=lambda m: np.where(m>=15,1000*np.exp(np.log(6.4)/27*(m-15)),200*m/3)
    ff=np.linspace(0,24000,513); p=m2f(np.linspace(f2m(np.array(50.)),f2m(np.array(14000.)),66)); d=np.diff(p); s=p[:,None]-ff[None]; lo=-s[:-2]/d[:-1,None]; hi=s[2:]/d[1:,None]; w=np.maximum(0,np.minimum(lo,hi)); return (w*(2/(p[2:]-p[:-2]))[:,None]).T.astype('f4')
MEL=_mel(); WN=np.hanning(1025)[:-1].astype('f4')
def feats(L):
    o=[]
    for z in L:
        z=z[:480000]; k=480000//len(z); z=np.tile(z,k) if k>1 else z; z=np.pad(z,(0,480000-len(z))); z=np.pad(z,512,mode='reflect'); F=np.lib.stride_tricks.sliding_window_view(z,1024)[::480][:1001]*WN; S=np.abs(np.fft.rfft(F,axis=1))**2; o.append(10*np.log10(np.maximum(1e-10,S@MEL)))
    return np.stack(o)[:,None].astype('f4')
TX=json.load(open('labels.json')); names=list(TX)
tk=Tokenizer.from_file('clap/tokenizer.json'); tk.enable_padding(pad_id=1,pad_token='<pad>')
def text(L):
    E=tk.encode_batch(L); i=np.array([e.ids for e in E]); m=np.array([e.attention_mask for e in E]); f={'input_ids':i,'attention_mask':m}; f={k.name:f[k.name] for k in X.get_inputs()}; v=X.run(None,f)[0]; return v/np.linalg.norm(v,axis=1,keepdims=True)
if not os.path.exists('text.npy'): np.save('text.npy',text([TX[n] for n in names]))
T=np.load('text.npy')
def rs(x,a,b):
    if a==b: return x
    g=gcd(a,b); return resample_poly(x,b//g,a//g).astype('f4')
def meas(id,c):
    x,sr=sf.read(f'raw/{id}',dtype='float32',always_2d=True); x=x[:,:2]; x=x-x.mean(0); m=x.mean(1); pk=float(np.abs(x).max()); 
    if pk<0.01: return None
    hop=max(1,sr//400); n=len(m)//hop; 
    if n<6: return None
    e=np.sqrt((x[:n*hop].reshape(n,hop,-1)**2).mean((1,2))+1e-14); d=20*np.log10(e/e.max()); on=np.where(d>-42)[0]; a=max(0,on[0]*hop-int(.002*sr)); b=min(len(m),(on[-1]+1)*hop+int(.03*sr))
    clip=float((np.abs(x)>0.995*pk).mean()) if pk>0.98 else 0.0
    r=dict(id=int(id),sr=sr,ch=x.shape[1],len=len(m),a=int(a),b=int(b),pk=pk,clip=clip)
    if c['k']=='loop':
        bt=len(m)/sr*c['bpm']/60; best=None
        for N in (4,8,16,32,64):
            q=bt-N
            if -0.03*N**.5<=q<=0.9: best=(N,q)
        if not best or a>sr*60/c['bpm']*.9: return None
        r['beats']=best[0]; r['ex']=best[1]; r['a']=0; r['b']=int(min(len(m),round(best[0]*60/c['bpm']*sr)))
        # le début du fichier doit être proche d'une attaque ou d'un son déjà présent
    y=m[r['a']:r['b']]; D=len(y)/sr; r['dur']=D
    if D<0.03: return None
    if len(x[0])==2: z=x[r['a']:r['b']]; r['side']=float(np.sqrt(((z[:,0]-z[:,1])**2).mean()/((z**2).mean()*2+1e-12)))
    else: r['side']=0.0
    N=min(len(y),int(sr*1.0) if c['k']!='loop' else len(y)); w=y[:N]*np.hanning(2*N)[N:] if c['k']!='loop' else y; nf=1<<int(np.ceil(np.log2(max(2048,min(N,1<<17))))); S=np.abs(np.fft.rfft(w[:nf],nf))**2; f=np.fft.rfftfreq(nf,1/sr); s=S.sum()+1e-12
    r['cent']=float(np.exp((np.log(f[1:]+1)*S[1:]).sum()/S[1:].sum())); r['low']=float(S[f<160].sum()/s); r['hi']=float(S[f>5000].sum()/s); r['flat']=float(np.exp(np.log(S[(f>200)&(f<10000)]+1e-14).mean())/(S[(f>200)&(f<10000)].mean()+1e-14))
    h=max(1,sr//1000); k=len(y)//h; q=np.sqrt((y[:k*h].reshape(k,h)**2).mean(1)+1e-14); i=int(q.argmax()); r['att']=float(i); t=np.where(q[i:]<q[i]*.1)[0]; r['dec']=float(t[0]) if len(t) else float(k-i); tail=np.sort(q)[:max(3,k//10)].mean(); r['snr']=float(20*np.log10(q.max()/tail)); r['rms']=float(20*np.log10(np.sqrt((y**2).mean())+1e-9)-20*np.log10(pk))
    # hauteur : autocorrélation sur la partie tenue
    j=y[min(len(y)//4,int(.05*sr)):][:int(.4*sr)]
    if len(j)>int(.06*sr):
        j=(j-j.mean())*np.hanning(len(j)); F=np.fft.rfft(j,2*len(j)); ac=np.fft.irfft(np.abs(F)**2); ac/=ac[0]+1e-12; lo,hi=int(sr/1200),min(len(j)-1,int(sr/28)); g=ac[lo:hi]
        if len(g)>3:
            p=int(g.argmax()); thr=g[p]*.93; pk2=[u for u in range(1,len(g)-1) if g[u]>thr and g[u]>=g[u-1] and g[u]>=g[u+1]]; p=pk2[0] if pk2 else p; r['f0']=float(sr/(p+lo)); r['conf']=float(g[p])
    z=rs(y[:int(sr*(10 if c['k']!='loop' else 10))],sr,48000); z=z/(np.abs(z).max()+1e-9)*.8
    return r,z
out={}; 
if os.path.exists('mes.json'): out=json.load(open('mes.json')); 
E=dict(np.load('emb.npz')) if os.path.exists('emb.npz') else {}
ids=[i for i in sorted(os.listdir('raw')) if i in C and i not in out]; print('à faire',len(ids),flush=True); t=time.time(); B=[]
def flush():
    global B
    if not B: return
    F=feats([z for _,z in B]); v=A.run(None,{A.get_inputs()[0].name:F})[0]; v=v/np.linalg.norm(v,axis=1,keepdims=True)
    for (r,_),q in zip(B,v):
        s=T@q; o=np.argsort(-s)[:6]; r['lab']=[(names[k],round(float(s[k]),3)) for k in o]; out[str(r['id'])]=r; E[str(r['id'])]=q.astype('f2')
    B=[]
lim=float(sys.argv[1]) if len(sys.argv)>1 else 1e9
for n,i in enumerate(ids):
    if time.time()-t>lim: break
    try: q=meas(i,C[i])
    except Exception as e: q=None
    if q is None: out[i]=None; continue
    B.append(q)
    if len(B)>=8: flush()
    if n%400==399: print(n+1,round(time.time()-t),flush=True)
flush(); json.dump(out,open('mes.json','w')); np.savez('emb.npz',**E); print('mesurés',len(out),'gardés',sum(v is not None for v in out.values()),round(time.time()-t))
