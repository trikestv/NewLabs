"""Quelles notes prendre, dans quelles bibliothèques. Lancé par build_sounds.py."""
import numpy as np
from scipy.signal import butter, sosfilt
G = globals()
def run(b):
    i, V, C, GM = b['inst'], 'VSCO-2-CE', 'VCSL', 'Discord-SFZ-GM-Bank'; A = (0, 127); SR = b['SR']
    st = 'Steinway B/Sus/JHPiano_Sus_Close_'
    i('piano', [(C, st + r'(C|E|G#)[1-7]_vl2', A, .42, 0), (C, st + r'.*[0-7]_vl3', A, .86, 0), (C, st + r'(C|E|G#)[1-7]_vl4', A, 1.0, 0)], sec=(5.6, 1.7), step=(4, 2, 4), rel=(C, r'Steinway B/Rel/.*_vl3', 4, .7), kb=128)
    i('piano_soft', [(C, r'Knight/Sustains/Player_vl1_rr1_(C#|F|A)[0-6]', A, 1.0, 0)], sec=(5, 2), step=3, kb=112)
    i('epiano', [(GM, r'005-Electric Piano 1/', A, 1.0, 0)], ch=1, sec=(6, 3), step=3, kb=96)
    i('organ', [(V, r'Keys/Organ/Loud/Rode_Man3Open', A, 1.0, 0)], sec=(3.4, 2.6), step=3, sus=True, kb=112, seq=(1, 36))
    i('marimba', [(C, r'Marimba_hit_Outrigger_.*_med', A, .75, 0), (C, r'Marimba_hit_Outrigger_.*_loud', A, 1.0, 0)], ch=1, sec=(1.8, .8), step=3, kb=96)
    i('vibraphone', [(C, r'Vibes_hard_.*_v2', A, 1.0, 0)], sec=(5, 3.5), step=2, kb=112)
    i('bass_pluck', [('karoryfer.growlybass', r'sustain/.*_p_rr1', A, .5, 1), ('karoryfer.growlybass', r'sustain/.*_p_rr2', A, .5, 2), ('karoryfer.growlybass', r'sustain/.*_f_rr1', A, 1.0, 1), ('karoryfer.growlybass', r'sustain/.*_f_rr2', A, 1.0, 2)], ch=1, sec=(4.5, 2.5), step=3, kb=96, rel=('karoryfer.growlybass', r'release/', 3, .3))
    i('contrabass', [('karoryfer.meatbass', r'pizz/[a-g]b?\d_vl2_rr1', A, .55, 1), ('karoryfer.meatbass', r'pizz/[a-g]b?\d_vl2_rr2', A, .55, 2), ('karoryfer.meatbass', r'pizz/[a-g]b?\d_vl4_rr1', A, 1.0, 1), ('karoryfer.meatbass', r'pizz/[a-g]b?\d_vl4_rr2', A, 1.0, 2)], ch=1, sec=(3, 2), step=3, kb=96)
    i('strings', [(V, r'Solo Contrabass/SusVib/.*_v1', (0, 35), 1.0, 0), (V, r'Cello Section/susvib/.*_v3_1', (36, 59), 1.0, 0), (V, r'Violin Section/susVib/.*_v1', (60, 127), .6, 0), (V, r'Violin Section/susVib/.*_v2', (60, 127), 1.0, 0)], sec=(3.8, 3.4), step=2, sus=True, kb=128)
    i('strings_stac', [(V, r'Cello Section/spic/.*RR1', (0, 57), 1.0, 1), (V, r'Cello Section/spic/.*RR2', (0, 57), 1.0, 2), (V, r'Violin Section/Spic/.*rr1', (58, 127), 1.0, 1), (V, r'Violin Section/Spic/.*rr2', (58, 127), 1.0, 2)], sec=(.9, .7), step=2, kb=128)
    i('pizzicato', [(V, r'Cello Section/pizzT/.*RR1', (0, 57), 1.0, 1), (V, r'Cello Section/pizzT/.*RR2', (0, 57), 1.0, 2), (V, r'Violin Section/Pizz/.*rr1', (58, 127), 1.0, 1), (V, r'Violin Section/Pizz/.*rr2', (58, 127), 1.0, 2)], sec=(1.1, .7), step=2, kb=128)
    i('violin', [(V, r'Solo Violin/Arco Vib/', A, 1.0, 0)], ch=1, sec=(3.4, 3), step=3, sus=True, kb=96)
    i('cello', [(V, r'Cello Section/susvib/.*_v1_1', A, .55, 0), (V, r'Cello Section/susvib/.*_v3_1', A, 1.0, 0)], sec=(3.4, 3), step=2, sus=True, kb=112)
    i('harp', [(V, r'Strings/Harp/', A, 1.0, 0)], sec=(4.5, 2), step=3, kb=112)
    i('guitar', [('spanish-classical-guitar', r'samples/', A, 1.0, 0)], ch=1, sec=(4.5, 2.2), step=2, kb=96)
    i('guitar_steel', [(GM, r'026-Acoustic Guitar', A, 1.0, 0)], sec=(4.5, 2), step=3, kb=112)
    i('guitar_clean', [('karoryfer.emilyguitar', r'notes/.*_p_rr1', A, .5, 1), ('karoryfer.emilyguitar', r'notes/.*_p_rr2', A, .5, 2), ('karoryfer.emilyguitar', r'notes/.*_f_rr1', A, 1.0, 1), ('karoryfer.emilyguitar', r'notes/.*_f_rr2', A, 1.0, 2)], ch=1, sec=(4.2, 2.2), step=3, kb=96, rel=('karoryfer.emilyguitar', r'release/', 3, .25))
    i('flute', [(V, r'Woodwinds/Flute/susvib/.*_v1_1', A, 1.0, 0)], ch=1, sec=(3.4, 2.8), step=3, sus=True, kb=96)
    i('trumpet', [(V, r'Brass/Trumpet/susvib/.*_v2', A, 1.0, 0)], ch=1, sec=(3.2, 2.8), step=2, sus=True, kb=96)
    i('sax', [(C, r'Tenor Saxophone/Non-Vibrato/.*_vl2', A, 1.0, 0)], ch=1, sec=(3.4, 2.8), step=2, sus=True, kb=96)
    i('brass', [(V, r'Brass/Tenor Trombone/sus/.*_v2', (0, 56), .6, 0), (V, r'Brass/Tenor Trombone/sus/.*_v3', (0, 56), 1.0, 0), (V, r'Brass/Trumpet/sus/.*_v3', (57, 127), 1.0, 0)], sec=(3, 2.6), step=2, sus=True, kb=112)
    # Batteries : micros rapprochés + ambiance de la même frappe
    D = 'virtuosity_drums'; m = lambda mic, a, f: (D, f'Samples/{mic}/{a}/{mic}_{f}.flac'); dr = b['drums']
    def kit(mx, dur=1.0):
        c, o, r = mx; P = {}
        P[0] = [(v, q, [(*m('kickmic', 'kick', f'kick_snoff_vl{l}_rr{q}'), c), (*m('oh', 'kick', f'kick_snoff_vl{l}_rr{q}'), o), (*m('room', 'kick', f'kick_snoff_vl{l}_rr{q}'), r)], .7 * dur) for v, l in ((.45, 2), (.82, 3), (1.0, 4)) for q in (1, 2)]
        sn = lambda art, l, d: ([(*m('snaremic', 'snare', f'snare_{art}_vl{l}'), c), (*m('oh', 'snare', f'snare_{art}_vl{l}'), o), (*m('room', 'snare', f'snare_{art}_vl{l}'), r)], d * dur)
        P[2] = [(v, q, *sn('center', l, .8)) for v, ls in ((.35, (6, 9)), (.7, (12, 15)), (1.0, (18, 20))) for q, l in enumerate(ls, 1)]
        xs = sorted(int(f.split('_vl')[1].split('.')[0]) for f in b['files'](D, r'Samples/snaremic/snare/.*crossstick_vl') if __import__('os').path.exists(f"{b['SRC']}/{D}/{f}")); P[1] = [(1.0, q, *sn('crossstick', l, .5)) for q, l in enumerate(xs[-2:], 1)]
        for pad, t, d in ((4, 'ltom', 1.2), (6, 'htom', .9)): P[pad] = [(v, 0, [(*m('mid', t, f'{t}_center_vl{l}'), c), (*m('oh', t, f'{t}_center_vl{l}'), o), (*m('room', t, f'{t}_center_vl{l}'), r)], d * dur) for v, l in ((.4, 6), (.75, 11), (1.0, 15))]
        hh = lambda a, l, q, d: ([(*m('snaremic', 'hh', f'hh_{a}_vl{l}_rr{q}'), .5 * c), (*m('oh', 'hh', f'hh_{a}_vl{l}_rr{q}'), 1.0), (*m('room', 'hh', f'hh_{a}_vl{l}_rr{q}'), r)], d)
        for pad, a, d in ((7, 'closed', .35), (8, 'open', 1.4 * dur)): P[pad] = [(v, q, *hh(a, l, q, d)) for v, l in ((.45, 2), (.8, 3), (1.0, 4)) for q in (1, 2)]
        cy = lambda a, l, d: ([(*m('oh', a, f'{a}_{a}_vl{l}_rr1'), 1.0), (*m('mid', a, f'{a}_{a}_vl{l}_rr1'), .4), (*m('room', a, f'{a}_{a}_vl{l}_rr1'), r)], d)
        P[9] = [(v, 0, *cy('crash', l, 3.0 * dur)) for v, l in ((.7, 2), (1.0, 3))]; P[10] = [(v, 0, *cy('ride', l, 2.2 * dur)) for v, l in ((.7, 2), (1.0, 3))]
        P[11] = [(1.0, q, [(V, f"VSCO 1 Percussion/varWood/Camo's Shaker/shake{q}.wav", 1.0)], .3) for q in (1, 2, 3)]; return P
    def comp(y, th, ra):  # compression de bus, comme sur une console
        e = np.abs(y).max(1); k = np.exp(-1 / (.004 * SR)); g = np.empty(len(e)); v = 0.
        for n in range(len(e)): v = max(e[n], v * k); g[n] = v
        d = 20 * np.log10(np.maximum(g, 1e-6) / (np.abs(y).max() + 1e-9)); r = np.where(d > th, (th + (d - th) / ra) - d, 0); return y * (10 ** (r / 20))[:, None]
    F = lambda y, k, f: sosfilt(butter(2, f, k, fs=SR, output='sos'), y, axis=0)
    dr('kit_acoustic', kit((1.0, .55, .3)), post=lambda p, y: comp(y, -14, 2.2) if p in (0, 2, 4, 6) else y)
    def bb(p, y):  # boom bap : frappes courtes, denses, saturées
        y = comp(y, -20, 4); y = np.tanh(y / np.abs(y).max() * (2.4 if p in (0, 2) else 1.5)); y = F(y, 'lowpass', 9500)
        if p == 0: y = y + 1.1 * F(y, 'lowpass', 90)
        n = {0: .32, 2: .3, 4: .5, 6: .4, 8: .7}.get(p); 
        if n and len(y) > n * SR: y = y[:int(n * SR)] * np.concatenate([np.ones(int(n * SR) - int(.09 * SR)), np.linspace(1, 0, int(.09 * SR))])[:, None]
        return y
    dr('kit_boombap', {k: v for k, v in kit((1.0, .7, .5), .8).items() if k != 11}, post=bb, kb=128)
    def lf(p, y): y = np.tanh(comp(y, -18, 3) / np.abs(y).max() * 1.6); y = F(F(y, 'lowpass', 5200), 'highpass', 45); q = 2 ** 9; return np.round(y * q) / q
    dr('kit_lofi', {k: v for k, v in kit((.7, .9, .9), .7).items() if k != 11}, post=lf, kb=112)
