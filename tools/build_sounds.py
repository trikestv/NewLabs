#!/usr/bin/env python3
"""Construit les banques de sons réels de NewLabs à partir de bibliothèques CC0.
Usage : build_sounds.py <dossier des dépôts clonés> <dossier de sortie>
Chaque instrument donne un seul MP3 (notes bout à bout, précédées d'un clic de calage) et des zones dans banks.json."""
import json, os, re, subprocess, sys
import numpy as np
from scipy.signal import butter, sosfiltfilt
SRC, OUT = sys.argv[1], sys.argv[2]; SR = 44100; os.makedirs(OUT, exist_ok=True)
V, C = 'VSCO-2-CE', 'VCSL'; GM = 'Discord-SFZ-GM-Bank'
NN = {'c': 0, 'd': 2, 'e': 4, 'f': 5, 'g': 7, 'a': 9, 'b': 11}
def files(repo, pat):
    r = re.compile(pat); return [f for f in open(f'{SRC}/{repo}.txt').read().split('\n') if r.search(f)]
def midi(name):  # note écrite dans le nom ; l'octave réelle est mesurée ensuite
    m = re.findall(r'(?:^|[_\-/ ])([A-Ga-g])([#b]?)(-?\d)?(?=[_v.])', os.path.basename(name)); assert m, name
    n, a, o = m[0] if len(m) == 1 else next((x for x in m if x[2]), m[0]); return NN[n.lower()] + (1 if a == '#' else -1 if a == 'b' else 0) + 12 * (int(o or 3) + 1)
def load(repo, f, ch):
    p = f'{SRC}/{repo}/{f}'
    raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', p, '-f', 'f32le', '-ac', '2', '-ar', str(SR), '-'], capture_output=True, check=True).stdout
    x = np.frombuffer(raw, np.float32).reshape(-1, 2).astype(np.float64); return x if ch == 2 else x.mean(1, keepdims=True)
def onset(x, pre=0.003, th=0.03):
    e = np.abs(x).max(1); k = int(np.argmax(e > e.max() * th)); return max(0, k - int(pre * SR))
def pitch(x, near, octs=range(-3, 4)):
    """Autocorrélation autour de toutes les octaves possibles de la note annoncée : renvoie la hauteur MIDI exacte."""
    m = x.mean(1); a = onset(x) + int(0.12 * SR); s = m[a:a + int(0.55 * SR)]
    if len(s) < 4000: s = m[onset(x):][:int(.4 * SR)]
    n = 1 << 17; S = np.fft.rfft(s * np.hanning(len(s)), n); P = np.abs(S) ** 2; ac = np.fft.irfft(P); ac /= ac[0]; w = np.fft.irfft(np.abs(np.fft.rfft(np.hanning(len(s)), n)) ** 2); w /= w[0]
    best = None
    for o in octs:
        k = near + 12 * o
        if not 22 <= k <= 110: continue
        T = SR / (440 * 2 ** ((k - 69) / 12)); lo, hi = max(2, int(T * 2 ** (-1.3 / 12))), int(T * 2 ** (1.3 / 12)) + 2
        if hi >= len(s) * .6: continue
        q = ac[lo:hi] / np.maximum(w[lo:hi], .05); i = int(np.argmax(q)); v = q[i]; 
        # l'autocorrélation aime aussi les sous-octaves : on préfère la période la plus courte à qualité comparable
        L = lo + i; d = 0.0
        if 0 < i < len(q) - 1: a0, b0, c0 = q[i - 1], q[i], q[i + 1]; d = .5 * (a0 - c0) / (a0 - 2 * b0 + c0 + 1e-12)
        if best is None or v > best[0] + .06: best = (v, 69 + 12 * np.log2(SR / (L + d) / 440))
        elif v > best[0] - .06 and k > best[1]: best = (max(v, best[0]), 69 + 12 * np.log2(SR / (L + d) / 440))
    if best is None: return near, 0.0
    # une lame ou une cloche est inharmonique : on vérifie avec le pic spectral de la fondamentale
    q, p = best; f = 440 * 2 ** ((p - 69) / 12)
    if abs(p - round(p)) > .15:
        i0, i1 = int(f * 2 ** (-.7 / 12) * n / SR), int(f * 2 ** (.7 / 12) * n / SR) + 1; j = i0 + int(np.argmax(np.abs(S[i0:i1]))); pf = 69 + 12 * np.log2(j * SR / n / 440)
        if abs(pf - round(pf)) < abs(p - round(p)): p = pf
    return p, q
def flat(x):
    """Aplanit une note tenue après son attaque : sans cela, un souffle qui faiblit « pompe » à chaque tour de boucle. Le vibrato est conservé."""
    h = int(.05 * SR); m = (x ** 2).mean(1); n = len(m) // h
    if n < 16: return x
    e = np.pad(m[:n * h].reshape(n, h).mean(1), 4, mode='edge'); e = 10 * np.log10(np.convolve(e, np.hanning(9) / np.hanning(9).sum(), 'valid') + 1e-10); t = (np.arange(n) + .5) * .05
    d = np.clip(np.median(e[(t > .4) & (t < 1.2)]) - e, -10, 10) * np.clip((t - .3) / .4, 0, 1); return x * (10 ** (np.interp(np.arange(len(x)) / SR, t, d) / 20))[:, None]
def loop(x, a, b, xf):
    """Point de boucle : fin fixe, début choisi là où le signal ressemble le plus à la fin."""
    m = x.mean(1); e = int(b * SR); W = int(.05 * SR); r = m[e - W:e]; lo, hi = int(a * SR), int((a + (b - a) * .45) * SR); y = m[lo - W:hi]
    c = np.correlate(y, r, 'valid'); n = np.sqrt(np.convolve(y * y, np.ones(W), 'valid')) + 1e-9; k = int(np.argmax(c / n)); return (lo + k) / SR, b
def inst(id, layers, ch=2, sec=(6, 2.5), step=3, sus=False, kb=128, pre=.003, rel=None, seq=None):
    """layers : [(repo, motif, vmax, rr)] ; step : écart minimal entre deux notes gardées, en demi-tons."""
    if id in BANKS and os.path.exists(f'{OUT}/{id}.mp3') and not os.environ.get('FORCE'): return
    got = []
    for li, (repo, pat, rng, vmax, rr) in enumerate(layers):
        fs = [f for f in files(repo, pat) if os.path.exists(f'{SRC}/{repo}/{f}')]; ps = []; sp = step[li] if isinstance(step, tuple) else step
        got0 = []
        for f in fs:  # `seq` : fichiers numérotés (1er numéro, note MIDI) au lieu d'un nom de note
            x = load(repo, f, ch); k = midi(f) if not seq else int(re.findall(r'_(\d+)\.', f)[0]) - seq[0] + seq[1]; p, q = pitch(x, k, (0,) if seq else range(-3, 4)); got0.append([k, f, x, p, q])
        if got0:  # toutes les notes d'une banque partagent le même décalage d'octave
            sure = [round((p - k) / 12) for k, f, x, p, q in got0 if q > .7] or [round((p - k) / 12) for k, f, x, p, q in got0]; o = max(set(sure), key=sure.count)
            for g in got0:
                if round((g[3] - g[0]) / 12) != o: g[3], g[4] = pitch(g[2], g[0], (o,)); g[4] = max(g[4], .5) if abs(g[3] - g[0] - 12 * o) < .6 else 0
        for k, f, x, p, q in got0:
            if q < .3: print('   ?', id, f, 'note écartée', round(p, 1), round(q, 2)); continue
            if rng[0] <= p <= rng[1]: ps.append((p, f, x))
        ps.sort(key=lambda t: t[0]); keep, last = [], -99
        for t in ps:
            if t[0] - last >= sp - .5: keep.append(t); last = t[0]
        print(f'  {id} couche {li}: {len(keep)} notes', ' '.join(f'{t[0]:.1f}' for t in keep)); got.append((keep, rng, vmax, rr))
    write(id, got, ch, sec, sus, kb, pre, rel)
def level(x):
    s = x[onset(x):][:int(.5 * SR)]; return float(np.sqrt((s ** 2).mean()) + 1e-9)
BANKS = json.load(open(f'{OUT}/banks.json')) if os.path.exists(f'{OUT}/banks.json') else {}
def sprite(id, parts, ch, kb):
    """parts : [(audio, métadonnées)]. Le clic à 0,1 s sert à recaler les zones après décodage du MP3."""
    head = np.zeros((int(.3 * SR), ch)); head[int(.1 * SR)] = .9; out, t, zs = [head], len(head), []
    for x, z in parts: z['a'] = round(t / SR, 5); z['b'] = round((t + len(x)) / SR, 5); zs.append(z); out += [x, np.zeros((int(.06 * SR), ch))]; t += len(x) + int(.06 * SR)
    y = np.concatenate(out); assert np.abs(y).max() <= 1.0, (id, np.abs(y).max())
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(SR), '-ac', str(ch), '-i', '-', '-c:a', 'libmp3lame', '-b:a', f'{kb}k', '-map_metadata', '-1', f'{OUT}/{id}.mp3'], input=y.astype(np.float32).tobytes(), check=True)
    BANKS[id] = {'ch': ch, 'sec': round(t / SR, 2), 'z': zs}; json.dump(BANKS, open(f'{OUT}/banks.json', 'w'), separators=(',', ':')); print(f'{id}: {t / SR:.0f} s, {os.path.getsize(f"{OUT}/{id}.mp3") / 1e6:.2f} Mo, {len(zs)} zones')
def write(id, got, ch, sec, sus, kb, pre, rel=None):
    parts = []
    for li, (keep, rng, vmax, rr) in enumerate(got):
        med = np.median([level(t[2]) for t in keep]); v0 = max([g[2] for g in got[:li] if g[1] == rng and g[3] == rr] or [0.0])
        for i, (p, f, x) in enumerate(keep):
            a = onset(x, pre); u = np.clip((p - 36) / 60, 0, 1); L = sec[0] + (sec[1] - sec[0]) * u; n = min(len(x) - a, int(L * SR)); y = x[a:a + n].copy()
            z = {}
            if sus:
                y = flat(y); e = min(n / SR - .02, L); ls, le = loop(y, min(1.0, e * .3), e, .25); y = y[:int(le * SR) + 64]; z['l'] = [round(ls, 5), round(le, 5)]
            else: k = min(n, int(.35 * SR)); y[-k:] *= np.cos(np.linspace(0, np.pi / 2, k))[:, None] ** 2
            y[:64] *= np.linspace(0, 1, 64)[:, None]
            # volume des notes d'une même couche rapproché de la médiane, sans effacer le caractère de l'instrument
            g = (med / level(y)) ** .6 * .16 / med; g = min(g, .97 / np.abs(y).max()); lo = rng[0] if i == 0 else int(np.floor((keep[i - 1][0] + p) / 2)) + 1; hi = rng[1] if i == len(keep) - 1 else int(np.floor((p + keep[i + 1][0]) / 2))
            z.update(r=round(float(p), 3), k=[int(lo), int(hi)], v=[v0, vmax], g=round(float(med / level(y)) ** 0 * 1.0, 3)); 
            if rr: z['rr'] = rr
            parts.append((y * g, z))
    if rel:  # bruits de relâchement (étouffoirs, doigts qui quittent la corde), joués à la fin de la note
        repo, pat, sp, L = rel; ps = sorted(((midi(f), f) for f in files(repo, pat) if os.path.exists(f'{SRC}/{repo}/{f}')), key=lambda t: t[0]); sh = 0
        # même décalage d'octave que les notes principales
        k0 = [midi(f) for p, f, x in got[-1][0]]; k1 = [p for p, f, x in got[-1][0]]; sh = int(round(np.median(np.array(k1) - np.array(k0)) / 12)) * 12; keep, last = [], -99
        for k, f in ps:
            if k - last >= sp: keep.append((k + sh, f)); last = k
        for i, (k, f) in enumerate(keep):
            x = load(repo, f, ch); y = x[:int(L * SR)].copy(); n = min(len(y), int(.1 * SR)); y[-n:] *= np.linspace(1, 0, n)[:, None]; y[:64] *= np.linspace(0, 1, 64)[:, None]; g = min(.97 / (np.abs(y).max() + 1e-9), .16 / med * .8)
            parts.append((y * g, {'r': k, 'k': [0 if i == 0 else (keep[i - 1][0] + k) // 2 + 1, 127 if i == len(keep) - 1 else (k + keep[i + 1][0]) // 2], 'v': [0.0, 1.0], 'g': 1.0, 'rel': 1}))
    sprite(id, parts, ch, kb)
def drums(id, pads, kb=160, post=None):
    """pads : {pad: [(vmax, rr, [(fichier, gain)…], durée)]}. Les micros d'une même frappe sont sommés en phase."""
    if id in BANKS and os.path.exists(f'{OUT}/{id}.mp3') and not os.environ.get('FORCE'): return
    parts = []
    for pad, ls in pads.items():
        vs = sorted({l[0] for l in ls}); pk = 0; tmp = []
        for vmax, rr, mics, dur in ls:
            xs = [load(r, f, 2) * g for r, f, g in mics]; n = max(len(x) for x in xs); y = np.zeros((n, 2))
            for x in xs: y[:len(x)] += x
            a = onset(y, .002, .05); y = y[a:a + int(dur * SR)]; k = min(len(y), int(.12 * SR)); y[-k:] *= np.cos(np.linspace(0, np.pi / 2, k))[:, None] ** 2; y[:24] *= np.linspace(0, 1, 24)[:, None]
            if post: y = post(pad, y)
            tmp.append((vmax, rr, y)); 
        for vmax, rr, y in tmp:  # chaque couche est normalisée : la vélocité règle ensuite le volume, la couche règle le timbre
            y = y / np.abs(y).max() * .9; v0 = max([v for v in vs if v < vmax] or [0.0]); parts.append((y, {'p': pad, 'v': [v0, vmax], 'rr': rr, 'g': 1.0}))
    sprite(id, parts, 2, kb)

if __name__ == '__main__':
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import sounds_list; sounds_list.run(globals())
