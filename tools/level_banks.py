"""Cale le début de chaque prise sur son attaque (une note jouée doit sonner tout de suite), puis égalise le volume perçu des notes d'une même couche : écart à la tendance grave-aigu, corrigé par le gain `g` de chaque zone.
Usage : python3 tools/level_banks.py apps/web/public/sounds packages/audio-engine/src/banks.json"""
import json, subprocess, sys
import numpy as np
from scipy.signal import butter, lfilter
SR = 44100
src, dst = sys.argv[1:3]
B = json.load(open(dst))
hp = butter(2, 90 / (SR / 2), 'high')
shelf = butter(1, 1500 / (SR / 2), 'high')  # l'oreille est plus sensible au-dessus de 1,5 kHz
for name, m in B.items():
    if name.startswith('kit_'):  # tom médium : le tom aigu joué 2,5 demi-tons plus bas
        if not any(z['p'] == 5 for z in m['z']): m['z'] += [{**z, 'p': 5, 'r': 62.5} for z in m['z'] if z['p'] == 6]
        continue
    raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', f'{src}/{name}.mp3', '-ar', str(SR), '-ac', '1', '-f', 'f32le', '-'], capture_output=True, check=True).stdout
    x = np.frombuffer(raw, np.float32); off = np.argmax(np.abs(x[:SR // 4])) / SR - 0.1
    y = lfilter(*hp, x); y = y + 0.6 * lfilter(*shelf, y)
    cut = []
    for z in m['z']:
        if z.get('rel'): continue
        a = int((z['a'] + off) * SR); s = y[a:a + int(min(0.6, z['b'] - z['a']) * SR)]
        e = np.sqrt(np.convolve(s * s, np.ones(220) / 220, 'same')); t = np.argmax(e > e.max() * 0.12) / SR; d = max(0, t - 0.008)
        if d > 0.002:
            z['a'] = round(z['a'] + d, 5); cut.append(d)
            if z.get('l'): z['l'] = [round(v - d, 5) for v in z['l']]
    groups = {}
    for z in m['z']:
        z['g'] = 1.0
        if not z.get('rel'): groups.setdefault((tuple(z['v']), z.get('rr', 0)), []).append(z)
    worst = 0
    for zs in groups.values():
        lv = []
        for z in zs:
            n = 0.8 if z.get('l') else 0.45; a = int((z['a'] + off) * SR); s = y[a:a + int(min(n, z['b'] - z['a']) * SR)]
            lv.append(10 * np.log10(np.mean(s * s) + 1e-12))
        r = np.array([z['r'] for z in zs]); lv = np.array(lv)
        k = np.polyfit(r, lv, 1) if len(zs) > 3 else [0, lv.mean()]
        k = [np.clip(k[0], -0.15, 0.15), 0]; k[1] = np.median(lv - k[0] * r)
        d = np.clip(k[0] * r + k[1] - lv, -9, 6); worst = max(worst, np.abs(d).max())
        for z, v in zip(zs, d): z['g'] = round(float(10 ** (v / 20)), 3)
    print(f'{name:14} niveau corrigé de {worst:.1f} dB au plus, début avancé de {1000 * max(cut, default=0):.0f} ms au plus')
json.dump(B, open(dst, 'w'), separators=(',', ':'))
