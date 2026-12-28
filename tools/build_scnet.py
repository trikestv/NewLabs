#!/usr/bin/env python3
"""Convertit les poids de SCNet (MIT, https://github.com/starrytong/SCNet) pour notre moteur.

Fichiers d'origine, repris tels quels par ZFTurbo/Music-Source-Separation-Training (MIT) dans ses versions v.1.0.6 et v1.0.9 :
  scnet_checkpoint_musdb18.ckpt (petit) et SCNet-large_starrytong_fixed.ckpt (grand).
Usage : python3 tools/build_scnet.py scnet_checkpoint_musdb18.ckpt apps/web/public/modeles/pistes-4.bin
Le fichier est lu sans exécuter de code (`weights_only`). Sortie : poids sur 8 bits avec une échelle par ligne, dans l'ordre lu par `separe.rs`."""
import struct, sys, numpy as np, torch
src, dst = sys.argv[1:3]
D = torch.load(src, map_location='cpu', weights_only=True); D = D.get('state_dict', D.get('model', D)); D = {k.removeprefix('module.'): v.numpy().astype(np.float32) for k, v in D.items()}; vu = set(); out = []
def g(n): vu.add(n); return D[n]
def fl(x): out.append(np.ascontiguousarray(x, '<f4').tobytes())
def mat(w): w = np.ascontiguousarray(w).reshape(w.shape[0], -1); e = np.abs(w).max(1) / 127 + 1e-12; fl(e); out.append(np.clip(np.round(w / e[:, None]), -127, 127).astype(np.int8).tobytes())
def lin(w, b): mat(w); fl(b)
def norm(p): fl(g(p + '.weight')); fl(g(p + '.bias'))
d = [D['encoder.0.SDlayer.convs.0.weight'].shape[1]] + [D[f'encoder.{i}.globalconv.weight'].shape[0] for i in range(3)]
for i in range(3):
    e = f'encoder.{i}.'
    for b in range(3): c = f'{e}SDlayer.convs.{b}'; lin(g(c + '.weight')[..., 0].transpose(0, 2, 1), g(c + '.bias'))
    for b in range(3):
        for k in range(3 - b): c = f'{e}conv_modules.{b}.layers.{k}.'; norm(c + '0'); lin(g(c + '1.weight').transpose(0, 2, 1), g(c + '1.bias')); fl(g(c + '3.weight')); fl(g(c + '3.bias')); norm(c + '4'); lin(g(c + '6.weight')[..., 0], g(c + '6.bias'))
    lin(g(e + 'globalconv.weight').transpose(0, 2, 3, 1), g(e + 'globalconv.bias'))
for i in range(6):
    for v in range(2):
        p = f'separation_net.dp_modules.{i}.'; norm(f'{p}norm_layers.{v}')
        for s in ('', '_reverse'): l = f'{p}lstm_layers.{v}.'; lin(np.concatenate([g(f'{l}weight_ih_l0{s}'), g(f'{l}weight_hh_l0{s}')], 1), g(f'{l}bias_ih_l0{s}') + g(f'{l}bias_hh_l0{s}'))
        lin(g(f'{p}linear_layers.{v}.weight'), g(f'{p}linear_layers.{v}.bias'))
for i in range(3):
    c = d[3 - i]; w = g(f'decoder.{i}.0.conv.weight')
    # Le réseau d'origine présente deux fois les mêmes canaux : leurs poids s'additionnent.
    lin((w[:, :c] + w[:, c:]).transpose(0, 2, 3, 1), g(f'decoder.{i}.0.conv.bias'))
    for b in range(3): p = f'decoder.{i}.1.convtrs.{b}'; w = g(p + '.weight')[..., 0]; mat(w.transpose(2, 1, 0).reshape(-1, c)); fl(g(p + '.bias'))
assert vu == set(D), set(D) - vu
sr = (225, 372) if d[1] == 64 else (175, 392); corps = b''.join(out); n = 36 + len(corps); open(dst, 'wb').write(b'SCN1' + struct.pack('<8I', *d, *sr, n, 0) + corps); print(d, sum(v.size for v in D.values()), 'poids,', n, 'octets')
