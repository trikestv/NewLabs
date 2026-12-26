# Assemble les trois réseaux entraînés (train.py) dans apps/web/public/compo.bin et écrit un échantillon de contrôle.
import torch, json, numpy as np, sys
src,out=sys.argv[1],sys.argv[2]; idx={}; D=[]; at=0
for k in('mel','cho','dru'):
    s=torch.load(f'{src}/{k}.pt',weights_only=True); idx[k]={}
    for n,t in s.items():
        a=t.numpy(); 
        if n=='L': a=np.tril(a,-1)
        a=a.reshape(a.shape[0],-1) if a.ndim>1 else a.reshape(-1,1); idx[k][n]=[a.shape[0],a.shape[1],at]; D.append(a.astype(np.float16).ravel()); at+=a.size
h=json.dumps(idx,separators=(',',':')).encode(); h+=b' '*(-len(h)%4)
open(out,'wb').write(len(h).to_bytes(4,'little')+h+np.concatenate(D).tobytes()); print(out,at,'poids')
