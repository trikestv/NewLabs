#!/usr/bin/env python3
"""Convertit les poids des modèles d'accords pour notre moteur :
- BTC (MIT, https://github.com/jayg996/BTC-ISMIR19) ;
- deux des cinq réseaux « joint_chord_net_ismir_naive » de Music X Lab (MIT, https://github.com/music-x-lab/ISMIR2019-Large-Vocabulary-Chord-Recognition), pris dans le paquet PyPI `lv-chordia`.

Usage : python3 tools/build_chords.py btc_model_large_voca.pt reseau_s0.sdict reseau_s4.sdict apps/web/public/modeles/accords-2.bin
Les fichiers d'origine sont lus sans exécuter de code : seuls les types attendus sont acceptés.
Sortie : moyenne et écart-type de BTC (float32), puis tous les poids en float16 dans l'ordre lu par `chords.rs` et `reseau.rs`."""
import pickle, struct, sys, numpy as np
def load(path):
    f = open(path, 'rb'); keep = {}
    class U(pickle.Unpickler):
        def find_class(self, m, n):
            if (m, n) == ('collections', 'OrderedDict'): from collections import OrderedDict; return OrderedDict
            if (m, n) == ('_codecs', 'encode'): import _codecs; return _codecs.encode
            if n == '_rebuild_tensor_v2': return lambda st, off, size, stride, *a: ('T', st, off, size, stride)
            if n.endswith('Storage'): return n
            if m.startswith('numpy') and n in ('scalar', 'dtype'): import numpy._core.multiarray as M; return {'scalar': M.scalar, 'dtype': np.dtype}[n]
            raise pickle.UnpicklingError(f'refusé : {m}.{n}')
        def persistent_load(self, p): keep.setdefault(p[2], p[1]); return p[2]
    for _ in range(3): U(f).load()
    o = U(f).load(); D = {}
    for k in U(f).load(): n = struct.unpack('<q', f.read(8))[0]; t = {'FloatStorage': '<f4', 'LongStorage': '<i8'}[keep[k]]; D[k] = np.frombuffer(f.read(n * int(t[2])), t)
    def ten(t): _, st, off, size, stride = t; a = D[st][off:]; return np.lib.stride_tricks.as_strided(a, size, [s * a.itemsize for s in stride]).copy()
    if 'net' in o: return {k: ten(v) for k, v in o['net'].items() if isinstance(v, tuple)}
    return float(o['mean']), float(o['std']), {k: ten(v) for k, v in o['model'].items() if isinstance(v, tuple)}
def names():
    yield 'self_attn_layers.embedding_proj.weight'
    for l in range(8):
        for b in ('attn_block', 'backward_attn_block'):
            p = f'self_attn_layers.self_attn_layers.{l}.{b}.'
            for q in ('query', 'key', 'value', 'output'): yield p + f'multi_head_attention.{q}_linear.weight'
            for i in (0, 1): yield p + f'positionwise_convolution.layers.{i}.conv.weight'; yield p + f'positionwise_convolution.layers.{i}.conv.bias'
            for n in ('mha', 'ffn'): yield p + f'layer_norm_{n}.gamma'; yield p + f'layer_norm_{n}.beta'
        yield f'self_attn_layers.self_attn_layers.{l}.linear.weight'; yield f'self_attn_layers.self_attn_layers.{l}.linear.bias'
    yield 'self_attn_layers.layer_norm.gamma'; yield 'self_attn_layers.layer_norm.beta'; yield 'output_layer.output_projection.weight'; yield 'output_layer.output_projection.bias'
def second():
    for c in ('1a', '1b', '1c', '2a', '2b', '2c', '3a', '3b', '4a', '4b'): yield f'audio_feature_block.conv{c}.weight'; yield f'audio_feature_block.conv{c}.bias'
    for d in ('', '_reverse'): yield ('lstm1.weight_ih_l0' + d, 'lstm1.weight_hh_l0' + d); yield ('lstm1.bias_ih_l0' + d, 'lstm1.bias_hh_l0' + d)
    yield 'final_fc1.weight'; yield 'final_fc1.bias'
if __name__ == '__main__':
    m, s, W = load(sys.argv[1]); out = [struct.pack('<2f', m, s)]
    for n in names(): w = W[n]; w = w.transpose(0, 2, 1) if w.ndim == 3 else w; out.append(w.astype('<f2').tobytes())
    for f in sys.argv[2:-1]:
        W = load(f)
        # Deux matrices de mémoire côte à côte (ce qui entre, ce qui est gardé) ; leurs deux biais s'additionnent.
        for n in second(): w = W[n] if isinstance(n, str) else np.concatenate([W[n[0]], W[n[1]]], 1) if W[n[0]].ndim == 2 else W[n[0]] + W[n[1]]; out.append(w.astype('<f2').tobytes())
    d = b''.join(out); open(sys.argv[-1], 'wb').write(d); print(len(d), 'octets')
