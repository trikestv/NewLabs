# Écrit quelques sorties de référence des réseaux PyTorch, comparées en test à l'exécution JavaScript (tests/unit/compo.test.ts).
import torch, json, sys, importlib.util, io, contextlib
src,out=sys.argv[1],sys.argv[2]; code=open(__file__.replace('controle.py','train.py')).read().split("def sh(")[0]; g={}; sys.argv=['x','mel','0']; exec(code,g)
R={}
with torch.no_grad():
    m=g['Mel'](); m.load_state_dict(torch.load(src+'/mel.pt',weights_only=True)); m.eval(); s=[1,14,0,16,18,0,0,21]; f=lambda x: torch.tensor([x]); o,_=m(f(s),f([1]*8),f([1]*8),f([0]*8),f([5]*8),f(list(range(8))),f([0]*8),f([3]*8)); R['mel']=[round(float(x),4) for x in o[0,-1]]
    c=g['Cho'](); c.load_state_dict(torch.load(src+'/cho.pt',weights_only=True)); c.eval(); o,_=c(f([21,21,5,5]),f([21,21,21,5]),f([21]*4),f([0,1,2,3]),f([7]*4)); R['cho']=[round(float(x),4) for x in o[0,-1]]
    d=g['Dru'](); d.load_state_dict(torch.load(src+'/dru.pt',weights_only=True)); d.eval(); x=torch.zeros(1,4,36); x[0,1,0]=1; x[0,1,9]=.8; h=torch.zeros(1,4,9); h[0,3,0]=1; a,v,t,_=d(x,h,f([0,1,2,3]),f([0]*4),f([3]*4)); R['dru']=[round(float(q),4) for q in torch.cat([a[0,-1],v[0,-1],t[0,-1]])]
json.dump(R,open(out,'w'))
