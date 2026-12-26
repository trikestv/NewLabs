# Formes d'onde du synthé réglable : cycles uniques de la banque AKWF (Adventure Kid, CC0), choisis et rangés en un seul fichier de 600 points 16 bits par onde.
# Usage : python3 tools/build_waves.py AKWF-FREE.zip packages/audio-engine/dsp/src/ondes.bin
import sys, zipfile, wave, io, struct
W = [('saw', 'AKWF_bw_perfectwaves/AKWF_saw'), ('squ', 'AKWF_bw_perfectwaves/AKWF_squ'), ('tri', 'AKWF_bw_perfectwaves/AKWF_tri'), ('sin', 'AKWF_bw_perfectwaves/AKWF_sin'),
     'AKWF_bw_sawbright', 'AKWF_bw_sawrounded', 'AKWF_bw_sawgap', 'AKWF_bw_squrounded', 'AKWF_overtone', 'AKWF_fmsynth', 'AKWF_epiano', 'AKWF_eorgan', 'AKWF_piano', 'AKWF_clavinet', 'AKWF_hvoice', 'AKWF_cello', 'AKWF_violin', 'AKWF_flute', 'AKWF_oboe', 'AKWF_altosax', 'AKWF_theremin', 'AKWF_dbass', 'AKWF_distorted', 'AKWF_vgame']
z = zipfile.ZipFile(sys.argv[1]); N = [n for n in z.namelist() if n.startswith('AKWF-FREE-main/AKWF/') and n.endswith('.wav')]; out = b''
for w in W:
    key = w[1] if isinstance(w, tuple) else w + '/'; C = sorted(n for n in N if key in n); assert C, key; n = C[0] if isinstance(w, tuple) else C[len(C) // 3]
    with wave.open(io.BytesIO(z.read(n))) as f: assert f.getnframes() == 600 and f.getsampwidth() == 2 and f.getnchannels() == 1, n; d = f.readframes(600)
    out += d; print(len(out) // 1200 - 1, n.split('/')[-1])
open(sys.argv[2], 'wb').write(out)
