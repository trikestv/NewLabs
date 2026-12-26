# Dictionnaire de rimes : mots courants (wordfreq, CC BY-SA 4.0) prononcés par eSpeak NG, rangés par sonorité finale.
# Usage : python3 tools/build_rhymes.py apps/web/public/rimes     (pip install wordfreq espeakng_loader phonemizer-fork)
import sys, re, os, json, collections, wordfreq, espeakng_loader
from phonemizer.backend import EspeakBackend
from phonemizer.backend.espeak.wrapper import EspeakWrapper
EspeakWrapper.set_library(espeakng_loader.get_library_path()); EspeakWrapper.set_data_path(espeakng_loader.get_data_path())
V = 'aeiouyøœəɛɔɑɪʊʌæɐɜɚɝãõɑ̃ɛ̃ɔ̃œ̃'; NAS = '\u0303'
def tail(p, lang):
    """Sonorité finale : dernière voyelle prononcée et tout ce qui la suit ; en anglais, à partir de la dernière voyelle accentuée."""
    p = p.strip().replace('ː', '').replace('‿', '').replace('-', '')
    if lang == 'en':
        i = max(p.rfind('ˈ'), p.rfind('ˌ')); q = p[i + 1:] if i >= 0 else p
        m = re.search('[' + V + ']', q); return q[m.start():].replace('ˈ', '').replace('ˌ', '') if m else ''
    p = p.replace('ˈ', '').replace('ˌ', ''); p = re.sub('ə$', '', p); k = [i for i, c in enumerate(p) if c in V and c != NAS]
    if not k: return ''
    return p[k[-1]:]
for lang, code, n in (('fr', 'fr-fr', 42000), ('en', 'en-us', 36000)):
    W = [w for w in wordfreq.top_n_list(lang, n * 2) if re.fullmatch(r"[a-zàâäçéèêëîïôöùûüœæÿ]{2,}", w)][:n]
    P = EspeakBackend(code, preserve_punctuation=False, with_stress=True, language_switch='remove-flags').phonemize(W, strip=True); G = collections.defaultdict(list)
    bad = set('pute putes bite bites nigger niggers nigga niggas fuck fucking pédé pédés cunt slut'.split())
    for w, p in zip(W, P):
        t = tail(p, lang)
        if t and w not in bad: G[t].append(w)
    L = sorted((k, v) for k, v in G.items() if len(v) > 1); os.makedirs(sys.argv[1], exist_ok=True); f = f'{sys.argv[1]}/{lang}.txt'
    open(f, 'w', encoding='utf8').write('\n'.join(k + ' ' + ' '.join(v) for k, v in L)); print(lang, len(W), 'mots', len(L), 'sonorités', os.path.getsize(f) // 1024, 'ko', [x for x in L if 'amour' in x[1] or 'night' in x[1]][0][1][:12])
