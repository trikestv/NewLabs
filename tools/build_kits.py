#!/usr/bin/env python3
"""Kits de production et instruments ajoutés en 1.5.0, tirés de bibliothèques CC0 (voir LICENSES.md).
Usage : build_kits.py <dossier des dépôts clonés> <dossier de sortie avec banks.json>
Un dépôt « x » attend aussi « x.txt », la liste de ses fichiers (git ls-tree -r --name-only HEAD)."""
import sys, os
sys.argv = [sys.argv[0], *sys.argv[1:3]]; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build_sounds as b, numpy as np
from scipy.signal import butter, sosfilt, resample
SR = b.SR; rng = np.random.default_rng(7)
SP = lambda n: ('sonic-pi', f'etc/samples/{n}.flac'); I = 'Idiophones/Struck Idiophones/'; D = 'Membranophones/Struck Membranophones/'
def VC(p):  # certains sons VCSL sont rangés dans un sous-dossier « Legacy »
    if os.path.exists(f'{b.SRC}/VCSL/{p}'): return 'VCSL', p
    d, f = p.rsplit('/', 1); m = [x for x in open(f'{b.SRC}/VCSL.txt').read().split('\n') if x.startswith(d) and x.endswith('/' + f)]; assert m, p; return 'VCSL', m[0]
def F(y, kind, f, n=2): return sosfilt(butter(n, f, kind, fs=SR, output='sos'), y, axis=0)
def L(src, semi=0, g=1.0, dur=None, hp=None, lp=None, at=0.0, dec=None):
    """Une couche : fichier, transposition, volume, durée, filtres, retard en ms, déclin ajouté en s."""
    y = b.load(*(SP(src) if isinstance(src, str) else src), 2); a = b.onset(y, .001, .04); y = y[a:].copy(); y[:12] *= np.linspace(0, 1, 12)[:, None]
    if semi: y = resample(y, max(64, int(len(y) / 2 ** (semi / 12))), axis=0)
    if hp: y = F(y, 'highpass', hp)
    if lp: y = F(y, 'lowpass', lp)
    if dec: y = y * np.exp(-np.arange(len(y)) / SR / dec)[:, None]
    if dur: y = y[:int(dur * SR)]
    k = min(len(y), int(min(.25, len(y) / SR * .35) * SR)); y[-k:] *= np.cos(np.linspace(0, np.pi / 2, k))[:, None] ** 2
    y = y / (np.abs(y).max() + 1e-9) * g; return np.concatenate([np.zeros((int(at * SR / 1000), 2)), y]) if at else y
def M(*ls, sat=0.0, room=0.0):
    n = max(map(len, ls)); y = np.zeros((n, 2))
    for x in ls: y[:len(x)] += x
    if room:  # petite pièce : bruit décroissant, différent à gauche et à droite
        m = int(.22 * SR); r = rng.standard_normal((m, 2)) * np.exp(-np.arange(m) / SR / .05)[:, None]; r = F(F(r, 'highpass', 500), 'lowpass', 7000); r /= np.sqrt((r ** 2).sum(0)); z = np.zeros((n + m, 2)); z[:n] = y
        N = 1 << int(np.ceil(np.log2(n + m))); w = np.fft.irfft(np.fft.rfft(y, N, axis=0) * np.fft.rfft(r, N, axis=0), N, axis=0)[:n + m]; y = z + w * room * np.abs(y).max() / (np.abs(w).max() + 1e-9)
    y = y / np.abs(y).max()
    if sat: y = np.tanh(y * (1 + sat)) / np.tanh(1 + sat)
    return y
def comp(y, th, ra):
    """Compression douce : resserre l'attaque et le corps d'une frappe jouée."""
    y = y / np.abs(y).max(); e = np.abs(y).max(1); k = np.exp(-1 / (.006 * SR)); g = np.empty(len(e)); v = 0.
    for n in range(len(e)): v = max(e[n], v * k); g[n] = v
    d = 20 * np.log10(np.maximum(g, 1e-6)); r = np.where(d > th, (th + (d - th) / ra) - d, 0); return y * (10 ** (r / 20))[:, None]
def kit(id, pads, kb=144, squeeze=None, g=1.0):
    if id in b.BANKS and os.path.exists(f'{b.OUT}/{id}.mp3') and not os.environ.get('FORCE'): return
    parts = []
    for p, ls in pads.items():
        if not isinstance(ls, list): ls = [(1.0, 0, ls)]
        vs = sorted({v for v, _, _ in ls})
        for v, q, y in ls:
            if squeeze and p != 11: y = comp(y, *squeeze)
            parts.append((y / np.abs(y).max() * .9, {'p': p, 'v': [max([x for x in vs if x < v] or [0.0]), v], 'rr': q, 'g': g}))
    b.sprite(id, parts, 2, kb)
vary = lambda f, *a: [(1.0, i, f(x)) for i, x in enumerate(a, 1)]  # deux prises proches, pour les roulements
clap = lambda i, **k: L(VC(I + f'Claps/Clap_rr{i}.wav'), **k); solo = lambda v, **k: L(VC(I + f'Claps/SoloClap_vl{v}.wav'), **k); shk = lambda n, i, **k: L(VC(I + f'Shaker, Small/Mid_ShakerHighFaster_{n}_rr{i}.wav'), **k)

def kits():
    kit('kit_808', {0: M(L('bd_boom', -4, 1.0, 1.25), L('bd_808', 0, .55), L('bd_ada', 0, .18, hp=900), sat=.5), 1: M(L(VC(I + 'Claves/Claves1_Hit_v3_rr1_Mid.wav'), dur=.12)), 2: M(L('elec_hi_snare', 0, 1.0), L('sn_dub', -1, .55, .22, hp=1500), sat=.3), 3: M(clap(1, hp=700, dur=.3), clap(3, hp=900, g=.7, at=11, dur=.3), clap(5, hp=900, g=.8, at=22, dur=.4), room=.35, sat=.5),
        4: M(L('elec_blup', -13, dur=.75), sat=.2), 5: M(L('elec_blup', -8, dur=.6), sat=.2), 6: M(L('elec_blup', -3, dur=.5), sat=.2), 7: vary(lambda s: M(L('hat_raw', s, dur=.11)), 0, .25), 8: M(L('hat_gump', 0, 1, .45), L('drum_cymbal_open', 2, .35, .5, hp=6000)), 9: M(L('elec_cymbal', 0, .6), L('drum_splash_hard', 1, 1, 2.4, hp=1500)), 10: M(L('ride_tri', 0, 1, 2.0, hp=600)), 11: vary(lambda i: M(shk('Down', i, dur=.16)), 1, 2)}, g=.88)
    kit('kit_trap', {0: M(L('bd_haus', 0, .75), L('bd_klub', 0, 1.0), L('bd_boom', -3, .5, .75), sat=1.0), 1: M(L('perc_snap', 0, 1, .16, hp=350)), 2: M(L('sn_dub', 0, 1.0), L('sn_dolf', 2, .75, .25), clap(2, hp=1200, g=.35, dur=.25), sat=.8), 3: M(solo(4, hp=400), clap(4, g=.8, at=9, hp=700, dur=.35), L('sn_dub', 3, .35, hp=2500), room=.4, sat=.6),
        4: M(L('drum_tom_lo_hard', -3), sat=.6), 5: M(L('drum_tom_mid_hard', -2), sat=.6), 6: M(L('drum_tom_hi_hard', 0), sat=.6), 7: [(.5, i, M(L('hat_snap', s, dur=.1, lp=11000))) for i, s in ((1, -.2), (2, .1))] + [(1.0, i, M(L('hat_snap', s, dur=.12), L('hat_star', s, .3, .06))) for i, s in ((1, 0), (2, .3))], 8: M(L('hat_cats', 0, 1), L('drum_cymbal_open', 3, .4, .42, hp=6500)), 9: M(L('drum_splash_hard', 0, 1, 2.6, hp=400)), 10: M(L('ride_via', 0, 1, 2.4, hp=300)), 11: vary(lambda i: M(L(VC(I + f'Cabasa/Cabasa1_Hit_rr{i}_Mid.wav'), dur=.2)), 1, 2)})
    kit('kit_club', {0: M(L('bd_klub', 0, 1.0), L('bd_tek', 0, .5, .12), L('bd_haus', 1, .35, .1, hp=700), sat=.9), 1: M(L(VC(I + 'Claves/Claves2_Hit_v3_rr1_Mid.wav'), dur=.15), L('elec_tick', 0, .4)), 2: M(L('elec_hi_snare', -1, .8), L('sn_generic', 1, 1.0, .3), sat=.6), 3: M(clap(1, hp=500, dur=.35), clap(2, g=.8, at=7, hp=600, dur=.35), clap(6, g=.8, at=17, hp=600, dur=.4), room=.6, sat=.5),
        4: M(L('drum_tom_lo_hard', 0, dur=.5), sat=.4), 5: M(L('drum_tom_mid_hard', 0, dur=.45), sat=.4), 6: M(L('drum_tom_hi_hard', 2, dur=.4), sat=.4), 7: vary(lambda s: M(L('hat_zild', s, 1, .1, hp=3000), L('hat_cab', s, .5, .08)), 0, -.3), 8: M(L('drum_cymbal_soft', 1, 1, .38, hp=3500), L('hat_gump', 2, .4, .3)), 9: M(L('drum_cymbal_hard', 0, 1, 1.6), L('drum_splash_hard', -2, .7, 2.4)), 10: M(L('ride_via', 2, 1, 2.0, hp=500)), 11: vary(lambda i: M(shk('Up', i, dur=.14)), 1, 2)})
    S4 = lambda a, v, r=1, **k: L(VC(D + f'Snare Drum, Modern 3/Snare4_{a}_v{v}_rr{r}_Mid.wav'), **k)
    kit('kit_drill', {0: M(L('bd_gas', 0, 1.0), L('bd_boom', -2, .55, .6), L('bd_tek', 0, .35, .06, hp=600), sat=1.2), 1: vary(lambda r: M(S4('Xstick', 2, r, semi=3, dur=.16)), 1, 2), 2: vary(lambda r: M(S4('rimshot', 4, r, semi=4, dur=.22, hp=220), L('sn_dolf', 5, .6, .16), sat=.9), 1, 2), 3: M(L('perc_snap', 1, 1, .18, hp=500), clap(3, g=.7, hp=900, dur=.25), room=.35, sat=.6),
        4: M(L('drum_tom_lo_hard', -5, dur=.8), sat=.7), 5: M(L('drum_tom_mid_hard', -4, dur=.6), sat=.7), 6: M(L('drum_tom_hi_hard', -2, dur=.5), sat=.7), 7: [(.5, i, M(L('hat_hier', s, dur=.09, lp=12000))) for i, s in ((1, 0), (2, .3))] + [(1.0, i, M(L('hat_hier', s, dur=.1), L('hat_gem', s, .4, .08))) for i, s in ((1, 0), (2, .3))], 8: M(L('drum_cymbal_open', 2, 1, .42, hp=4500)), 9: M(L('drum_splash_hard', 2, 1, 2.0, hp=600)), 10: M(L('perc_bell', 0, 1, 1.8, hp=700)), 11: vary(lambda i: M(shk('Down', i, dur=.12, semi=2)), 1, 2)})
    S3 = lambda a, v, r=1, **k: L(VC(D + f'Snare Drum, Modern 2/Snare3M_{a}_v{v}_rr{r}_Mid.wav'), **k)
    kit('kit_rnb', {0: M(L('drum_bass_soft', 0, 1.0, lp=5000), L('bd_pure', 0, .75), sat=.3), 1: vary(lambda r: M(S3('Xstick', 2, r, dur=.25), room=.25), 1, 2), 2: [(v, r, M(S3('HitSN', l, r, dur=.32), L('sn_dub', 0, .3, .2, hp=2500), room=.2, sat=.5)) for v, l in ((.55, 3), (1.0, 5)) for r in (1, 2)], 3: M(L('perc_snap', 0, 1, .2, hp=500), L('perc_snap', .4, .6, .2, hp=700, at=8), room=.55),
        4: M(L('drum_tom_lo_soft', 0)), 5: M(L('drum_tom_mid_soft', 0)), 6: M(L('drum_tom_hi_soft', 0)), 7: vary(lambda s: M(L('drum_cymbal_closed', s, dur=.14, hp=3000)), 0, .3), 8: M(L('drum_cymbal_open', 0, 1, .6, hp=1500)), 9: M(L('drum_splash_soft', 0)), 10: M(L('ride_tri', -1, 1, 2.6, hp=400)), 11: vary(lambda i: M(L(VC(I + f'Shaker, Small/Mid_ShakerLowFaster_Down_rr{i}.wav'), dur=.18)), 1, 2)}, g=1.12)
    kit('kit_electro', {0: M(L('bd_zome', 0, 1), L('bd_pure', 0, .5), sat=.6), 1: M(L('elec_twip', 3, 1, .1), L('elec_wood', 9, .7, .14)), 2: M(L('sn_zome', 0, 1), L('elec_snare', 3, .5, .2, hp=600), sat=.5), 3: M(L('elec_filt_snare', 0, 1, .32)), 4: M(L('elec_fuzz_tom', 0, 1)), 5: M(L('elec_bong', -5, 1)), 6: M(L('elec_ping', -7, 1)), 7: vary(lambda s: M(L('hat_bdu', s)), 0, .4), 8: M(L('hat_zan', 1, 1, .21, hp=1500), L('hat_psych', 0, .5)), 9: M(L('elec_chime', 0, 1, 2.0)), 10: M(L('elec_triangle', -3, 1)), 11: M(L('hat_yosh', 0, 1))})
    caj = lambda h, d, r, **k: L(VC(I + f'Cajon/Cajon_hit{h}_{d}_rr{r}.wav'), **k); cg = lambda n, v, r: M(L(VC(D + f'Conga/{n}_HitN_v{v}_rr{r}_Sum.wav'), dur=.8)); have = lambda p: os.path.exists(f'{b.SRC}/VCSL/{p}')
    top = 3 if have(I + 'Cajon/Cajon_hit3_f_rr1.wav') else 2; bg = lambda v, r: M(L(VC(D + f'Bongos/BongoH_Hit1_v{v}_rr{r}_Mid.wav'), dur=.5))
    kit('kit_perc', {0: [(v, r, M(caj(top, d, r, dur=.6, lp=6000), sat=.8)) for v, d in ((.5, 'mp'), (1.0, 'f')) for r in (1, 2)], 1: [(v, 0, M(L(VC(I + f'Claves/Claves1_Hit_v{l}_rr1_Mid.wav'), dur=.3))) for v, l in ((.5, 2), (1.0, 3))], 2: [(v, r, M(caj(1, d, r, dur=.35))) for v, d in ((.5, 'mp'), (1.0, 'fff')) for r in (1, 2)], 3: [(v, 0, M(solo(l), room=.2)) for v, l in ((.4, 2), (.75, 3), (1.0, 4))],
        4: [(v, r, cg('Tumba', l, r)) for v, l in ((.5, 2), (1.0, 4)) for r in (1, 2)], 5: [(v, r, cg('Conga', l, r)) for v, l in ((.5, 2), (1.0, 3)) for r in (1, 2)], 6: [(v, r, bg(l, r)) for v, l in ((.5, 2), (1.0, 3)) for r in (1, 2)], 7: vary(lambda i: M(shk('Down', i, dur=.16)), 1, 2), 8: [(v, 0, M(L(VC(I + f'Tambourine 1/Tamb1_Hit_v{l}_rr1_Mid.wav'), dur=.6))) for v, l in ((.6, 1), (1.0, 2))], 9: M(L(VC(I + 'Suspended Cymbal 1/susCymb1_hit_f1.wav'), dur=3.2)), 10: [(v, 0, M(L(VC(I + f'Cowbells/Cowbell1_Normal_v{l}_rr1_Mid.wav'), dur=.5))) for v, l in ((.6, 2), (1.0, 3))], 11: vary(lambda i: M(L(VC(I + f'Cabasa/Cabasa1_Rub_v2_rr{i}_Mid.wav'), dur=.3)), 1, 2)}, squeeze=(-18, 3), g=1.15)
    R = 'karoryfer.big-rusty-drums'; rs = lambda d, f, ms, dur: M(*[L((R, f'Samples/{d}/{m}/{f}.flac'), g=g, dur=dur) for m, g in ms])
    def mic(d, f, ms, dur, sat=0.0, low=0):  # micros d'une même frappe : sommés sans les recaler, pour garder leur phase
        xs = [b.load(R, f'Samples/{d}/{m}/{f}.flac', 2) * g for m, g in ms]; n = max(map(len, xs)); y = np.zeros((n, 2))
        for x in xs: y[:len(x)] += x
        a = b.onset(y, .002, .05); y = y[a:a + int(dur * SR)]; y[:24] *= np.linspace(0, 1, 24)[:, None]; k = int(min(.2, dur * .3) * SR); y[-k:] *= np.cos(np.linspace(0, np.pi / 2, min(k, len(y))))[:, None] ** 2; y = y / np.abs(y).max()
        if sat: y = np.tanh(y * (1 + sat)) / np.tanh(1 + sat)
        if low: y = y + 1.2 * F(y, 'lowpass', low); y = np.tanh(y / np.abs(y).max() * 1.4)
        return y
    kit('kit_rock', {0: [(v, r, mic('kick_24/kick', f'k_vl{l}_rr{r}', (('kick', 1), ('oh', .45)), .7, 2.6, 75)) for v, l in ((.45, 6), (.8, 10), (1.0, 14)) for r in (1, 2)], 1: [(1.0, r, mic('snare_14/sidestick', f'sn_ss_vl4_rr{r}', (('top', 1), ('oh', .5)), .5)) for r in (1, 2)], 2: [(v, r, mic('snare_14/center', f'sn_center_vl{l}_rr{r}', (('top', 1), ('btm', .35), ('oh', .6)), .75, .5)) for v, l in ((.4, 4), (.75, 7), (1.0, 10)) for r in (1, 2)], 3: [(1.0, 0, M(clap(2), clap(5, g=.7, at=8), room=.45))],
        4: [(v, 0, mic('tom_18/center', f't18_vl{l}_rr1', (('cl', 1), ('oh', .5)), 1.3, .3)) for v, l in ((.5, 4), (1.0, 7))], 5: [(v, 0, mic('tom_15/center', f't15_vl{l}_rr1', (('cl', 1), ('oh', .5)), 1.1, .3)) for v, l in ((.5, 3), (1.0, 5))], 6: [(v, 0, mic('tom_14/center', f't14_vl{l}_rr1', (('cl', 1), ('oh', .5)), 1.0, .3)) for v, l in ((.5, 3), (1.0, 5))], 7: [(v, r, mic('hihat_14/tc', f'ht_tc_vl{l}_rr{r}', (('cl', .7), ('oh', 1)), .3)) for v, l in ((.45, 3), (.8, 5), (1.0, 8)) for r in (1, 2)], 8: [(v, r, mic('hihat_14/open', f'ht_open_vl{l}_rr{r}', (('cl', .7), ('oh', 1)), 1.6)) for v, l in ((.6, 3), (1.0, 5)) for r in (1, 2)],
        9: [(v, 0, mic('crash_17/cr', f'cr_vl{l}_rr1', (('cl', .6), ('oh', 1)), 3.2)) for v, l in ((.6, 3), (1.0, 5))], 10: [(v, 0, mic('ride_22/rd', f'rd_vl{l}_rr1', (('cl', .6), ('oh', 1)), 2.4)) for v, l in ((.5, 4), (1.0, 8))], 11: vary(lambda i: M(shk('Down', i, dur=.18)), 1, 2)}, squeeze=(-20, 3.5), g=1.1)
    W = 'karoryfer.swirly-drums'; sw = lambda d, f, dur, **k: L((W, f'Samples/{d}/{f}.wav'), dur=dur, **k)
    kit('kit_jazz', {0: [(v, r, M(sw('marching_kick', f'marching_kick_vl{l}_rr{r}_beater', .7), sw('marching_kick', f'marching_kick_vl{l}_rr{r}_reso', .7, g=.7))) for v, l in ((.45, 8), (.8, 13), (1.0, 18)) for r in (1, 2)], 1: [(1.0, r, M(sw('snare_edge', f'snare_edge_vl6_rr{r}_top', .4))) for r in (1, 2)], 2: [(v, r, M(sw('snare_main', f'snare_hit_vl{l}_rr{r}_top', .7), sw('snare_main', f'snare_hit_vl{l}_rr{r}_btm', .7, g=.35))) for v, l in ((.4, 5), (.75, 8), (1.0, 11)) for r in (1, 2)], 3: [(1.0, r, M(sw('snare_stir', f'stir_dl2_rr{r}', .9))) for r in (1, 2)],
        4: [(v, 0, M(sw('tom_floor', f'tom_floor_vl{l}_rr1', 1.3))) for v, l in ((.5, 6), (1.0, 10))], 5: [(v, 0, M(sw('tom_mhi', f'tom_mhi_vl{l}_rr1', 1.0))) for v, l in ((.5, 5), (1.0, 9))], 6: [(v, 0, M(sw('tom_vhi', f'tom_vhi_vl{l}_rr1', .9))) for v, l in ((.5, 5), (1.0, 8))], 7: [(v, r, M(sw('hat_tight', f'hh_tight_vl{l}_rr{r}', .3))) for v, l in ((.45, 6), (.8, 10), (1.0, 14)) for r in (1, 2)], 8: [(v, r, M(sw('hat_open', f'hh_open_vl{l}_rr{r}', 1.4))) for v, l in ((.6, 7), (1.0, 12)) for r in (1, 2)], 9: [(v, 0, M(sw('crash', f'crash_vl{l}_rr1', 3.0))) for v, l in ((.6, 6), (1.0, 11))], 10: [(v, r, M(sw('ride', f'ride_vl{l}_rr{r}', 2.2))) for v, l in ((.5, 6), (1.0, 12)) for r in (1, 2)], 11: vary(lambda i: M(L(VC(I + f'Shaker, Small/Mid_ShakerDouble_Down_rr{i}.wav'), dur=.22)), 1, 2)}, squeeze=(-20, 3), g=1.2)

def extend(id, pads):
    """Ajoute à un kit existant les sons qui lui manquent."""
    have = {z['p'] for z in b.BANKS[id]['z']}; pads = {p: y for p, y in pads.items() if p not in have}
    if not pads: return
    import subprocess, json; raw = subprocess.run(['ffmpeg', '-v', 'error', '-i', f'{b.OUT}/{id}.mp3', '-f', 'f32le', '-ac', '2', '-ar', str(SR), '-'], capture_output=True, check=True).stdout; x = np.frombuffer(raw, np.float32).reshape(-1, 2).astype(float)
    off = int(np.argmax(np.abs(x[:SR // 4, 0]))) - int(.1 * SR); x = x[off:] if off > 0 else np.concatenate([np.zeros((-off, 2)), x]); out, t = [x, np.zeros((int(.06 * SR), 2))], len(x) + int(.06 * SR)
    for p, y in pads.items(): y = y / np.abs(y).max() * .9; b.BANKS[id]['z'].append({'p': p, 'v': [0.0, 1.0], 'rr': 0, 'g': 1.0, 'a': round(t / SR, 5), 'b': round((t + len(y)) / SR, 5)}); out += [y, np.zeros((int(.06 * SR), 2))]; t += len(y) + int(.06 * SR)
    y = np.concatenate(out); b.BANKS[id]['sec'] = round(t / SR, 2); subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(SR), '-ac', '2', '-i', '-', '-c:a', 'libmp3lame', '-b:a', '192k', '-map_metadata', '-1', f'{b.OUT}/{id}.mp3'], input=np.clip(y, -1, 1).astype(np.float32).tobytes(), check=True); json.dump(b.BANKS, open(f'{b.OUT}/banks.json', 'w'), separators=(',', ':')); print(id, 'complété :', sorted(pads))
def fill():
    old = lambda y: np.round(F(np.tanh(y * 1.6), 'lowpass', 5200) * 512) / 512; sh = M(L(VC(I + 'Shaker, Small/Mid_ShakerLowFaster_Down_rr1.wav'), dur=.18))
    extend('kit_acoustic', {3: M(clap(1), clap(4, g=.8, at=9), room=.35)}); extend('kit_boombap', {3: M(clap(2, hp=300), clap(6, g=.8, at=12, hp=400), room=.25, sat=1.5), 11: sh}); extend('kit_lofi', {3: old(M(clap(3), clap(5, g=.8, at=10), room=.4)), 11: old(sh)})
def instruments():
    i, C, A = b.inst, 'VCSL', (0, 127); SG, BB, WX = 'karoryfer.shinyguitar', 'karoryfer.black-and-blue-basses', 'karoryfer.weresax'
    i('guitar_jazz', [(SG, r'electric/[a-g]b?\d_vl2_rr1', A, .5, 1), (SG, r'electric/[a-g]b?\d_vl2_rr2', A, .5, 2), (SG, r'electric/[a-g]b?\d_vl4_rr1', A, 1.0, 1), (SG, r'electric/[a-g]b?\d_vl4_rr2', A, 1.0, 2)], ch=1, sec=(3.8, 2), step=3, kb=96)
    i('bass_pick', [(BB, r'babyblue/reg/.*_f_rr1', A, .6, 1), (BB, r'babyblue/reg/.*_f_rr2', A, .6, 2), (BB, r'babyblue/reg/.*_ff_rr1', A, 1.0, 1), (BB, r'babyblue/reg/.*_ff_rr2', A, 1.0, 2)], ch=1, sec=(3.6, 2.2), step=4, kb=96)
    i('sax_alto', [(WX, r'alto/.*_p_rr1_cnd', A, .5, 0), (WX, r'alto/.*_f_rr1_cnd', A, 1.0, 0)], ch=1, sec=(3.0, 2.6), step=2, sus=True, kb=96)
    i('epiano_fm', [(C, r'TX81Z/FM Piano/.*_vl1', A, .4, 0), (C, r'TX81Z/FM Piano/.*_vl2', A, .8, 0), (C, r'TX81Z/FM Piano/.*_vl3', A, 1.0, 0)], ch=1, sec=(4, 2), step=4, kb=96)
    i('harpsichord', [(C, r'Harpsichord, French/Sustains/.*_rr1', A, 1.0, 0)], sec=(3.6, 1.8), step=2, kb=112)
    i('kalimba', [(C, r'Kalimba, Tanzania/.*_rr\d', A, 1.0, 0)], ch=1, sec=(1.8, 1.2), step=2, kb=96)
    i('glock', [(C, r'Struck Idiophones/Glockenspiel/glock_medium', A, .6, 0), (C, r'Struck Idiophones/Glockenspiel/glock_loud', A, 1.0, 0)], ch=1, sec=(3, 2.2), step=3, kb=96)
    i('tubular', [(C, r'Tubular Bells 1/chimes_.*_pp?_rr', A, .55, 0), (C, r'Tubular Bells 1/chimes_.*_ff?_rr', A, 1.0, 0)], sec=(4.5, 3.5), step=2, kb=112)
    i('zither', [(C, r'Dan Tranh/Normal/.*_mf_1', A, .5, 0), (C, r'Dan Tranh/Normal/.*_ff_1', A, 1.0, 0)], ch=1, sec=(3.6, 2.4), step=2, kb=96)
    i('recorder', [(C, r'Baroque Alto Recorder/SusVib/', A, 1.0, 0)], ch=1, sec=(3, 2.6), step=2, sus=True, kb=96)
    i('harmonica', [(C, r'Harmonica-Hohner-Special20-C/Sustains/Normal/', A, 1.0, 0)], ch=1, sec=(2.6, 2.4), step=2, sus=True, kb=96)
if __name__ == '__main__': kits(); fill(); instruments()
