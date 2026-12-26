import torch, torch.nn as nn, torch.nn.functional as F, numpy as np, pickle, time, sys, json, math
torch.set_num_threads(int(sys.argv[3]) if len(sys.argv)>3 else 2); torch.manual_seed(7); rng=np.random.default_rng(7)
kind=sys.argv[1]; T_MAX=float(sys.argv[2])*60
class Mel(nn.Module):
    """Mélodie ou basse au seizième de temps, guidée par la grille d'accords."""
    def __init__(s,H=320):
        super().__init__(); s.tok=nn.Embedding(39,40); s.ch=nn.Embedding(36,24); s.pos=nn.Embedding(16,16); s.bar=nn.Embedding(4,8); s.cond=nn.Embedding(16,12)
        s.gru=nn.GRU(40*3+24*2+16+8+12,H,batch_first=True); s.out=nn.Linear(H,39)
    def forward(s,p,p16,p32,c,cn,pos,bar,cond,h=None):
        x=torch.cat([s.tok(p),s.tok(p16),s.tok(p32),s.ch(c),s.ch(cn),s.pos(pos),s.bar(bar),s.cond(cond)],-1); y,h=s.gru(x,h); return s.out(F.dropout(y,.1,s.training)),h
class Cho(nn.Module):
    """Suite d'accords, un par demi-mesure."""
    def __init__(s,H=112):
        super().__init__(); s.ch=nn.Embedding(37,24); s.pos=nn.Embedding(8,8); s.cond=nn.Embedding(8,8); s.gru=nn.GRU(24*3+8+8,H,batch_first=True); s.out=nn.Linear(H,36)
    def forward(s,p,p2,p8,pos,cond,h=None):
        x=torch.cat([s.ch(p),s.ch(p2),s.ch(p8),s.pos(pos),s.cond(cond)],-1); y,h=s.gru(x,h); return s.out(F.dropout(y,.1,s.training)),h
class Dru(nn.Module):
    """Batterie : frappe, force et décalage de 9 éléments à chaque seizième."""
    def __init__(s,H=176):
        super().__init__(); s.pos=nn.Embedding(16,16); s.bar=nn.Embedding(4,8); s.cond=nn.Embedding(34,16); s.gru=nn.GRU(9*4+16+8+16,H,batch_first=True); s.out=nn.Linear(H,27); s.L=nn.Parameter(torch.zeros(9,9))
    def forward(s,x,hit,pos,bar,cond,h=None):
        y,h=s.gru(torch.cat([x,s.pos(pos),s.bar(bar),s.cond(cond)],-1),h); o=s.out(F.dropout(y,.15,s.training)); return o[...,:9]+hit@torch.tril(s.L,-1).T,o[...,9:18],o[...,18:],h
def sh(a,n,fill): return np.concatenate([np.full((n,)+a.shape[1:],fill,a.dtype),a[:-n]]) if len(a)>n else np.full_like(a,fill)
L=256
if kind in('mel','cho'):
    D=pickle.load(open('mel.pkl','rb')); rng.shuffle(D); val,tr=D[:300],D[300:]; W=np.array([3. if d[0]==3 else 1.6 if d[0]==2 else 1. for d in tr]); W/=W.sum()
def bmel(S,n):
    o=[]
    for i in (rng.choice(len(S),n,p=W) if S is not val else rng.integers(0,len(S),n)):
        g,m,M,C,B=S[i]; v=0
        if B is not None and rng.random()<.35: M,v=B,1
        c=np.repeat(C,8)[:len(M)].astype(np.int64); cn=np.repeat(sh(C[::-1],1,C[-1])[::-1],8)[:len(M)].astype(np.int64); M=M.astype(np.int64)
        a=16*rng.integers(0,max(1,(len(M)-L)//16+1)); t=np.arange(len(M)); f=[sh(M,1,1),sh(M,16,1),sh(M,32,1),c,cn,t%16,t//16%4,np.full(len(M),v*8+m*4+g),M]
        w=np.ones(len(M),np.int64); f.append(w); o.append([np.pad(x[a:a+L],(0,max(0,L-len(x[a:a+L])))) for x in f])
    return [torch.from_numpy(np.stack([x[j] for x in o])) for j in range(10)]
def bcho(S,n):
    o=[]; l=64
    for i in (rng.choice(len(S),n,p=W) if S is not val else rng.integers(0,len(S),n)):
        g,m,M,C,B=S[i]; C=C.astype(np.int64); a=8*rng.integers(0,max(1,(len(C)-l)//8+1)); t=np.arange(len(C)); f=[sh(C,1,36),sh(C,2,36),sh(C,8,36),t%8,np.full(len(C),m*4+g),C,np.ones(len(C),np.int64)]; o.append([np.pad(x[a:a+l],(0,max(0,l-len(x[a:a+l])))) for x in f])
    return [torch.from_numpy(np.stack([x[j] for x in o])) for j in range(7)]
if kind=='dru':
    D=pickle.load(open('drums.pkl','rb')); rng.shuffle(D); val,tr=D[:40],D[40:]; cnt={}
    for d in tr: cnt[d[0]]=cnt.get(d[0],0)+len(d[3])
    W=np.array([len(d[3])/cnt[d[0]]**.6 for d in tr]); W/=W.sum()
def bdru(S,n):
    o=[]
    for i in (rng.choice(len(S),n,p=W) if S is not val else rng.integers(0,len(S),n)):
        g,fi,bpm,X=S[i]; T=len(X); a=16*rng.integers(0,max(1,(T-L)//16+1)); t=np.arange(T); f=[np.concatenate([sh(X[...,0],1,0),sh(X[...,1],1,0),sh(X[...,0],16,0),sh(X[...,0],32,0)],1),X[...,0],t%16,t//16%4,np.full(T,g+17*fi),X[...,1],X[...,2],np.ones(T,np.float32)]
        o.append([np.pad(x[a:a+L],((0,max(0,L-len(x[a:a+L]))),)+((0,0),)*(x.ndim-1)) for x in f])
    return [torch.from_numpy(np.stack([x[j] for x in o])) for j in range(8)]
def loss(net,b):
    if kind=='mel': o,_=net(*b[:8]); l=F.cross_entropy(o.transpose(1,2),b[8],reduction='none'); return (l*b[9]).sum()/b[9].sum()
    if kind=='cho': o,_=net(*b[:5]); l=F.cross_entropy(o.transpose(1,2),b[5],reduction='none'); return (l*b[6]).sum()/b[6].sum()
    lo,ve,of,_=net(b[0],b[1],b[2],b[3],b[4]); m=b[7][...,None]; return ((F.binary_cross_entropy_with_logits(lo,b[1],reduction='none')*m).sum()+4*(((torch.sigmoid(ve)-b[5])**2+(torch.tanh(of)*.5-b[6])**2)*b[1]*m).sum())/m.sum()
net={'mel':Mel,'cho':Cho,'dru':Dru}[kind](); bat={'mel':bmel,'cho':bcho,'dru':bdru}[kind]; n={'mel':48,'cho':96,'dru':32}[kind]
print(kind,sum(p.numel() for p in net.parameters()),'paramètres',flush=True); vb=[bat(val,64) for _ in range(6)]
opt=torch.optim.AdamW(net.parameters(),2e-3,weight_decay=.01); t0=time.time(); i=0; best=9; run=0
while True:
    q=(time.time()-t0)/T_MAX
    if q>=1: break
    for g in opt.param_groups: g['lr']=2.5e-3*min(1,(i+1)/200)*(.03+.97*.5*(1+math.cos(math.pi*q)))
    net.train(); l=loss(net,bat(tr,n)); opt.zero_grad(); l.backward(); nn.utils.clip_grad_norm_(net.parameters(),1.); opt.step(); i+=1; run=.98*run+.02*l.item() if i>1 else l.item()
    if i%250==0:
        net.eval()
        with torch.no_grad(): v=np.mean([loss(net,b).item() for b in vb])
        if v<best: best=v; torch.save(net.state_dict(),kind+'.pt')
        print(i,round(time.time()-t0),'s appris',round(run,4),'contrôle',round(float(v),4),flush=True)
print('FIN',i,'meilleur',round(float(best),4))
