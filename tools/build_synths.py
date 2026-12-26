#!/usr/bin/env python3
"""Banques ajoutées en 1.10.0 : synthés, 808, chœurs, bois, cuivres… tirés de bibliothèques CC0 (voir LICENSES.md).
Usage : build_synths.py <dossier des dépôts clonés> <dossier de sortie>
Un dépôt « x » attend aussi « x.txt », la liste de ses fichiers (git ls-tree -r --name-only HEAD)."""
import sys, os
sys.argv = [sys.argv[0], *sys.argv[1:3]]; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build_sounds as b, numpy as np
from scipy.signal import butter, sosfilt
SR, A = b.SR, (0, 127); OB, SU, V, C = 'cc0-obxf-multisamples', 'cc0-synth-multisamples', 'VSCO-2-CE', 'VCSL'
def syn(id, repo, name, sus=True, sec=(3.8, 3.6), shift=0, kb=128, ch=2, lo=24):
    """Un synthé échantillonné : une prise par octave, nommée par son numéro de note MIDI. `shift` : le son sort une octave plus bas que la touche.
    Un synthé est juste par construction ; un désaccord volontaire entre oscillateurs trompe la mesure note par note, donc seul un écart commun à toutes les prises est corrigé."""
    if id in b.BANKS and os.path.exists(f'{b.OUT}/{id}.mp3') and not os.environ.get('FORCE'): return
    keep, ct = [], []
    for f in sorted(b.files(repo, name + r'/.*__\d+\.flac')):
        k = int(f.rsplit('__', 1)[1][:-5]) + shift; x = b.load(repo, f, ch)
        if k < lo: continue
        if ch == 2:  # écoute en mono (téléphone, enceinte) : les côtés ne dépassent jamais le centre
            m, d = x.mean(1), (x[:, 0] - x[:, 1]) / 2; w = np.sqrt((d ** 2).mean() / ((m ** 2).mean() + 1e-12)); d = d * min(1, .7 / w); x = np.stack([m + d, m - d], 1)
        q, c = b.pitch(x, k, (0,)); keep.append((k, f, x)); ct += [100 * (q - k)] if c > .5 else []
    m = float(np.median(ct)) if ct else 0; m = m if abs(m) > 8 and np.ptp(ct) < 40 else 0; keep = [(k + m / 100, f, x) for k, f, x in sorted(keep, key=lambda t: t[0])]
    print(f'  {id} :', ' '.join(f'{k:.2f}' for k, _, _ in keep), '| écarts mesurés (centièmes)', ' '.join(f'{c:.0f}' for c in ct)); b.write(id, [(keep, A, 1.0, 0)], ch, sec, sus, kb, .003)
def bass808():
    """Une vraie grosse caisse de boîte à rythmes, jouée à toutes les hauteurs : c'est ainsi qu'on fait une 808. Son déclin naturel (19,6 dB par seconde) est compensé, le réglage « Déclin » de l'instrument donne la longueur."""
    if 'bass808' in b.BANKS and not os.environ.get('FORCE'): return
    x = b.load('sonic-pi', 'etc/samples/bd_boom.flac', 1); x = x[b.onset(x, .001):]; t = np.arange(len(x)) / SR; x = x * (10 ** (19.6 * np.clip(t - .12, 0, 1.3) / 20))[:, None]
    c = b.load('sonic-pi', 'etc/samples/bd_808.flac', 1); c = sosfilt(butter(2, 900, 'highpass', fs=SR, output='sos'), c[b.onset(c, .001):], axis=0)[:int(.05 * SR)]; c *= np.linspace(1, 0, len(c))[:, None] ** 2; x[:len(c)] += c / np.abs(c).max() * np.abs(x).max() * .22
    p, _ = b.pitch(x[int(.2 * SR):], 35, (0,)); m = x.mean(1); f = 440 * 2 ** ((p - 69) / 12); e = 1.22; n = round((e - .35) * f); ls = e - n / f; k = int(ls * SR); w = m[int(e * SR) - 2000:int(e * SR)]
    k += int(np.argmax([np.dot(m[k + d - 2000:k + d], w) for d in range(-200, 200)])) - 200; y = x[:int(e * SR) + 64] * .5 / np.abs(x).max(); print('  808 :', round(p, 2), 'boucle', round(k / SR, 4), e)
    b.sprite('bass808', [(y, {'l': [round(k / SR, 5), e], 'r': round(float(p), 3), 'k': [0, 127], 'v': [0.0, 1.0], 'g': 1.0})], 1, 112)
def run():
    fp = lambda id, repo, **k: b.inst(id, [(repo, r'samples/', A, 1.0, 0)], **{'sec': (3.6, 3), 'step': 3, 'sus': True, 'kb': 112, **k})
    bass808()
    syn('bass_sub', SU, 'Basses/FM_Bass', shift=-12, ch=1, kb=80); syn('bass_analog', SU, 'Basses/Bassment', shift=-12); syn('bass_reese', OB, 'Basses/Thick_Unison', ch=1, kb=96); fp('bass_fm', 'synth-bass-2', sus=False, sec=(3, 1.5), ch=1, kb=96)
    syn('lead_saw', OB, 'Leads/Super_Saw'); fp('lead_square', 'synth-square', ch=1, kb=80, step=6, sec=(2.6, 2.4)); syn('lead_dark', OB, 'Leads/Muuger', shift=-12, ch=1, kb=96); syn('lead_theremin', SU, 'Leads/Theremin', ch=1, kb=96)
    syn('pad_warm', OB, 'Pads/Warmth', shift=-12); syn('pad_air', OB, 'Pads/Unfolding'); syn('pad_dark', OB, 'Pads/Dark_Future', shift=-12); fp('choir', 'synth-pad-choir'); syn('choir_ooh', OB, 'Voices/Choir_Ooh_2')
    syn('pluck', OB, 'Plucks/J60_Saw_Pluck', sus=False, sec=(1.4, 1.2)); syn('pluck_glass', OB, 'Mallets/Mallet_Synth', sus=False, sec=(3.2, 2.6)); syn('strings_synth', OB, 'Strings/String_Machine', ch=1, kb=96); syn('brass_synth', OB, 'Brass/Silky_Polybrass'); syn('organ_rotary', OB, 'Organs/Rotary_Organ_2')
    b.inst('bell', [(C, r'Hand Chimes/', A, 1.0, 0)], ch=1, sec=(6, 4), step=3, kb=96)
    b.inst('clarinet', [(V, r'Clarinet/susLong/.*_v2', A, 1.0, 0)], ch=1, sec=(3.4, 2.8), step=3, sus=True, kb=96)
    b.inst('oboe', [(V, r'Oboe/Vib/.*_v3', A, 1.0, 0)], ch=1, sec=(3.2, 2.8), step=3, sus=True, kb=96)
    b.inst('bassoon', [(V, r'Bassoon/vib/.*_v2_1', A, 1.0, 0)], ch=1, sec=(3.2, 2.8), step=3, sus=True, kb=96)
    b.inst('horn', [(V, r'F Horn/sus/.*_v2', A, .7, 0), (V, r'F Horn/sus/.*_v3', A, 1.0, 0)], ch=1, sec=(3.2, 2.8), step=3, sus=True, kb=96)
    b.inst('trombone', [(V, r'Tenor Trombone/vib/.*_v1_1', A, 1.0, 0)], ch=1, sec=(3.2, 2.8), step=2, sus=True, kb=96)
    b.inst('viola', [(V, r'Viola Section/susvib/.*_v2', A, 1.0, 0)], sec=(3.4, 3), step=3, sus=True, kb=112)
    b.inst('ocarina', [(C, r'Ocarina, Typical/Sustains/Sus/', A, 1.0, 0)], ch=1, sec=(2.8, 2.4), step=3, sus=True, kb=96)
    b.inst('dantranh', [(C, r'Dan Tranh/Normal/.*_mf_1', A, .6, 0), (C, r'Dan Tranh/Normal/.*_ff_1', A, 1.0, 0)], ch=1, sec=(4, 2.5), step=3, kb=96)
    b.inst('strumstick', [(C, r'Strumstick/Finger/.*_vl1', A, .5, 0), (C, r'Strumstick/Finger/.*_vl3', A, 1.0, 0)], ch=1, sec=(2.6, 1.8), step=3, kb=96)
if __name__ == '__main__': run()
