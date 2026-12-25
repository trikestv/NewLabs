"""Prépare le graphe de séparation de NewLabs (apps/web/public/modeles/pistes.onnx).

Le réseau est HTDemucs 6 pistes (Meta, MIT), exporté en ONNX par StemSplit (MIT) :
https://huggingface.co/StemSplitio/htdemucs-6s-onnx, fichier htdemucs_6s_fp16weights.onnx.
Ce fichier contient 13 000 opérations, dont 12 000 ne calculent que des tailles et des fenêtres : le charger tel quel
demande plus de 7 Go. On garde donc seulement le réseau, sans la transformée de Fourier (faite dans separation.ts).
Les poids ne sont pas recopiés : le graphe pointe vers leur place dans le fichier d'origine, que l'appli télécharge et vérifie.

usage : python tools/build_stems.py htdemucs_6s_fp16weights.onnx apps/web/public/modeles/pistes.onnx
"""
import mmap, sys
import numpy as np, onnx, onnxruntime as ort
from onnx import TensorProto as T, helper as H, numpy_helper as N

src, dst = sys.argv[1:3]
IN = {'/Cast_1_output_0': ('spec', [1, 4, 2048, 336]), 'mix': ('mix', [1, 2, 343980])}
OUT = {'/Reshape_4_output_0': 'zspec', '/Add_4_output_0': 'zmix'}
m = onnx.load(src); g = m.graph; by = {o: n for n in g.node for o in n.output}; init = {i.name: i for i in g.initializer}
# 1. Opérations utiles : celles qui dépendent du son, en remontant depuis les sorties.
dyn = set(IN)
for n in g.node:
    if n.op_type not in ('Constant', 'Shape') and any(i in dyn for i in n.input): dyn.update(n.output)
keep, front, todo = [], set(), list(OUT)
seen = set()
while todo:
    t = todo.pop()
    if t in seen or t in IN or not t: continue
    seen.add(t)
    if t in dyn: n = by[t]; keep.append(n.name or n.output[0]); todo += n.input
    else: front.add(t)
keep = [n for n in g.node if (n.name or n.output[0]) in set(keep) and any(o in seen for o in n.output)]
# 2. Tout le reste est constant : une seule exécution suffit à le connaître.
w16 = {t for t in front if t in by and by[t].op_type == 'Cast' and by[t].input[0] in init and init[by[t].input[0]].data_type == T.FLOAT16}
calc = sorted(t for t in front if t not in init and t not in w16)
full = onnx.ModelProto(); full.CopyFrom(m); del full.graph.output[:]; full.graph.output.extend(H.make_empty_tensor_value_info(t) for t in calc)
so = ort.SessionOptions(); so.graph_optimization_level = ort.GraphOptimizationLevel.ORT_DISABLE_ALL; so.enable_cpu_mem_arena = False
val = dict(zip(calc, ort.InferenceSession(full.SerializeToString(), so, providers=['CPUExecutionProvider']).run(calc, {'mix': np.zeros((1, 2, 343980), 'f4')})))
del full
# 3. Poids : place exacte dans le fichier d'origine.
f = open(src, 'rb'); mm = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ); ini, casts, ext = [], [], 0
def weight(t):
    global ext
    raw = t.raw_data
    if len(raw) < 4096: return t
    o = mm.find(raw); assert o >= 0; ext += len(raw)
    e = onnx.TensorProto(name=t.name, data_type=t.data_type, dims=t.dims, data_location=T.EXTERNAL)
    for k, v in (('location', 'poids'), ('offset', o), ('length', len(raw))): x = e.external_data.add(); x.key = k; x.value = str(v)
    return e
used = set()
def const(t, a):
    if a.dtype == np.float32 and a.ndim > 1 and a.size > 4096:
        if (a == a[..., :1]).all() and all(n.op_type == 'Add' for n in keep if t in n.input): a = a[..., :1]  # l'addition étend toute seule
        else: casts.append(H.make_node('Cast', [t + '#16'], [t], to=T.FLOAT)); return N.from_array(a.astype(np.float16), t + '#16')
    return N.from_array(a, t)
for t in sorted(front):
    if t in val: ini.append(const(t, np.asarray(val[t])))
    elif t in w16:
        s = by[t].input[0]; casts.append(H.make_node('Cast', [s], [t], to=T.FLOAT))
        if s not in used: used.add(s); ini.append(weight(init[s]))
    else: ini.append(weight(init[t]))
# 4. Noms courts, puis écriture.
ren = {k: v[0] for k, v in IN.items()} | OUT; c = 0
def nm(t):
    global c
    if t and t not in ren: ren[t] = 'n%d' % c; c += 1
    return ren.get(t, '')
nodes = []
for n in casts + keep:
    k = H.make_node(n.op_type, [nm(i) for i in n.input], [nm(o) for o in n.output]); k.attribute.extend(n.attribute); k.domain = n.domain; nodes.append(k)
# 5. Attention par tranches : une matrice de 2688 x 2688 x 8 pèse 231 Mo d'un coup, on la calcule en plusieurs fois (même résultat).
def slices(nodes, k=6):
    use = {}; [use.setdefault(i, []).append(n) for n in nodes for i in n.input]; out, drop = [], set()
    mm = {n.output[0]: n for n in nodes if n.op_type == 'MatMul'}
    for n in nodes:
        if id(n) in drop: continue
        a = mm.get(n.input[0]) if n.op_type == 'Softmax' else None
        if a is None or len(use[a.output[0]]) != 1 or len(use[n.output[0]]) != 1 or use[n.output[0]][0].op_type != 'MatMul': out.append(n); continue
        b = use[n.output[0]][0]; pre = n.output[0]; out.remove(a); V = b.input[1]
        out.append(('ATT', a, n, b, pre, V, k)); drop.add(id(b))
    return out
def order(items):
    res = []; done = {i.name for i in ini} | {v[0] for v in IN.values()}; wait = []
    def ready(x): return all((not i) or i in done for i in ([x[1].input[0], x[1].input[1], x[5]] if isinstance(x, tuple) else x.input))
    def emit(x):
        if isinstance(x, tuple):
            _, a, n, b, pre, V, k = x; q = [f'{pre}q{i}' for i in range(k)]; r = [f'{pre}r{i}' for i in range(k)]; sp = H.make_node('Split', [a.input[0], 'att_len'], q, axis=1) ; L = att[a.input[0]] ; name = f'len{L}'
            if name not in done: ini.append(N.from_array(np.full(k, L // k, 'i8'), name)); done.add(name)
            sp.input[1] = name; res.append(sp)
            for i in range(k):
                res.append(H.make_node('MatMul', [q[i], a.input[1]], [q[i] + 'm'])); s = H.make_node('Softmax', [q[i] + 'm'], [q[i] + 's']); s.attribute.extend(n.attribute); res.append(s); res.append(H.make_node('MatMul', [q[i] + 's', V], [r[i]]))
            res.append(H.make_node('Concat', r, [b.output[0]], axis=1)); done.update([b.output[0]])
        else: res.append(x); done.update(x.output)
    for x in items:
        wait.append(x); go = True
        while go:
            go = False
            for w in list(wait):
                if ready(w): wait.remove(w); emit(w); go = True
    assert not wait; return res
for t in ini: t.name = nm(t.name)
sh = onnx.shape_inference.infer_shapes(H.make_model(H.make_graph(nodes, 'x', [H.make_tensor_value_info(a, T.FLOAT, s) for a, s in IN.values()], [], ini), opset_imports=[H.make_opsetid('', 17)], ir_version=8), data_prop=True)
att = {v.name: v.type.tensor_type.shape.dim[1].dim_value for v in sh.graph.value_info if len(v.type.tensor_type.shape.dim) > 1}
nodes = order(slices(nodes))
G = H.make_graph(nodes, 'pistes', [H.make_tensor_value_info(a, T.FLOAT, s) for a, s in IN.values()], [H.make_tensor_value_info('zspec', T.FLOAT, None), H.make_tensor_value_info('zmix', T.FLOAT, None)], ini)
M = H.make_model(G, opset_imports=[H.make_opsetid('', 17)], producer_name='NewLabs', ir_version=8); M.doc_string = 'HTDemucs 6 sources (Meta, MIT), export StemSplit (MIT), graphe allege par NewLabs'
open(dst, 'wb').write(M.SerializeToString()); print(len(g.node), '->', len(nodes), 'opérations,', len(M.SerializeToString()), 'octets,', ext, 'octets de poids lus dans le fichier d\'origine')
