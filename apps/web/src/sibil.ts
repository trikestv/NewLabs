// Calibration du « DeEsser sur mesure » : cinq « S » et cinq « CH » deviennent un profil de voix. Calcul pur, sans micro ni page : les mêmes mesures sur le site, dans l'application et dans le plugin.
// Le moteur (`packages/audio-engine/dsp/src/sibil.rs`) reconnaît les consonnes avec les mêmes filtres : largeur → Q, et rapport entre les deux bandes, doivent rester d'accord.
export type Quoi = 's' | 'ch';
/** Ce qu'une prise raconte. `sp` : densité par bande, en dB, sur `NB` bandes régulières à l'oreille. */
export type Mesure = { sp: number[]; moy: number; max: number; f: number; duree: number };
/** Portrait d'une consonne. Fréquences en Hz, niveaux en dB sous le maximum du micro, excès en dB au-dessus de la courbe lissée. */
export type Son = { f: number; bas: number; haut: number; pics: { f: number; e: number; q: number }[]; moy: number; max: number; /** agressivité, de 0 (douce) à 8 dB */ dur: number; sp: number[] };
export type Profil = { id: number; nom: string; t: number; s: Son; ch: Son; /** rapport des deux bandes qui sépare les S des CH, et demi-écart entre eux */ lim: number; sep: number };
export const F0 = 1000, F1 = 16000, NB = 64, bande = (i: number) => F0 * (F1 / F0) ** ((i + 0.5) / NB), rangDe = (f: number) => (Math.log(f / F0) / Math.log(F1 / F0)) * NB - 0.5;
const db = (x: number) => 10 * Math.log10(Math.max(1e-14, x)), lin = (d: number) => 10 ** (d / 10), moyenne = (x: number[]) => x.reduce((a, b) => a + b, 0) / Math.max(1, x.length), borne = (x: number, a: number, b: number) => Math.max(a, Math.min(b, x));
const mediane = (x: number[]) => { const y = [...x].sort((a, b) => a - b), n = y.length; return n ? (y[(n - 1) >> 1] + y[n >> 1]) / 2 : 0; };

/** Transformée de Fourier sur place, taille puissance de deux. */
function fft(re: Float64Array, im: Float64Array) { const n = re.length; for (let i = 1, j = 0; i < n; i++) { let b = n >> 1; for (; j & b; b >>= 1) j ^= b; j ^= b; if (i < j) { [re[i], re[j]] = [re[j], re[i]]; [im[i], im[j]] = [im[j], im[i]]; } } for (let l = 2; l <= n; l <<= 1) { const a = (-2 * Math.PI) / l, h = l >> 1, wr = Math.cos(a), wi = Math.sin(a); for (let i = 0; i < n; i += l) { let c = 1, s = 0; for (let k = i; k < i + h; k++) { const x = re[k + h] * c - im[k + h] * s, y = re[k + h] * s + im[k + h] * c; re[k + h] = re[k] - x; im[k + h] = im[k] - y; re[k] += x; im[k] += y; const t = c * wr - s * wi; s = c * wi + s * wr; c = t; } } } }
const T = 2048;
/** Puissance par raie, en moyenne sur le passage (fenêtre de Hann, recouvrement de moitié). Une raie vaut `sr / 2048`. */
export function puissance(x: Float32Array): Float64Array { const P = new Float64Array(T / 2), re = new Float64Array(T), im = new Float64Array(T); let n = 0; for (let a = 0; a === 0 || a + T <= x.length; a += T / 2, n++) { for (let i = 0; i < T; i++) { re[i] = (x[a + i] ?? 0) * (0.5 - 0.5 * Math.cos((2 * Math.PI * i) / T)); im[i] = 0; } fft(re, im); for (let k = 0; k < T / 2; k++) P[k] += (re[k] ** 2 + im[k] ** 2) / (T * T * 0.1875); } for (let k = 0; k < T / 2; k++) P[k] /= n; return P; }
const entre = (P: Float64Array, sr: number, a: number, b: number) => { let s = 0; for (let k = Math.max(1, Math.round((a * T) / sr)); k <= Math.min(P.length - 1, Math.round((b * T) / sr)); k++) s += P[k]; return s; };
/** Le spectre en bandes régulières à l'oreille, en dB. Au-delà de ce que le micro transmet, la bande est vide. */
export function courbe(P: Float64Array, sr: number): number[] { return Array.from({ length: NB }, (_, i) => { const a = F0 * (F1 / F0) ** (i / NB), b = F0 * (F1 / F0) ** ((i + 1) / NB), k0 = (a * T) / sr, k1 = (b * T) / sr; let s = 0, w = 0; for (let k = Math.floor(k0); k <= Math.ceil(k1); k++) { const c = borne(Math.min(k + 0.5, k1) - Math.max(k - 0.5, k0), 0, 1); s += (P[k] ?? 0) * c; w += c; } return db(s / Math.max(1e-9, w)); }); }

/** Volume de 10 ms en 10 ms : grave de la voix (sous 900 Hz) et aigu (au-dessus de 1,8 kHz), en puissance. Deux filtres simples suffisent, la suite vérifie au spectre. */
export class Suivi { private z = [0, 0, 0, 0]; private n = 0; private s = [0, 0, 0]; grave: number[] = []; aigu: number[] = []; pas: number; private c: number; private g: number; constructor(sr: number) { this.pas = Math.round(sr / 100); this.c = 1 - Math.exp((-2 * Math.PI * 1800) / sr); this.g = 1 - Math.exp((-2 * Math.PI * 900) / sr); }
  /** Ajoute du son. Renvoie le nombre de tranches prêtes. */
  met(x: Float32Array) { const z = this.z; for (const v of x) { z[0] += this.c * (v - z[0]); z[1] += this.c * (v - z[0] - z[1]); const h = v - z[0] - z[1]; z[2] += this.g * (v - z[2]); z[3] += this.g * (z[2] - z[3]); this.s[0] += z[3] * z[3]; this.s[1] += h * h; if (++this.n === this.pas) { this.grave.push(this.s[0] / this.n); this.aigu.push(this.s[1] / this.n); this.s = [0, 0, 0]; this.n = 0; } } return this.aigu.length; } }

export type Refus = 'faible' | 'court' | 'voix' | 'sature' | 'bruit';
/** Une prise passe-t-elle ? Trop faible, trop courte, chantée au lieu d'être soufflée, saturée, ou noyée dans le bruit de la pièce : on le dit au lieu de fausser le profil. */
export function mesure(x: Float32Array, sr: number, bruit = 1e-9): Mesure | Refus {
  let sat = 0; for (const v of x) if (Math.abs(v) >= 0.985) sat++; if (sat > sr * 0.002) return 'sature';
  const S = new Suivi(sr); S.met(x); const m = Math.max(...S.aigu, 0); if (db(m) < -58) return Math.max(...S.grave, 0) > lin(-45) ? 'voix' : 'faible';
  // le cœur de la consonne : tout ce qui reste à moins de 12 dB du plus fort, sans l'attaque ni la fin
  const s = m * lin(-12); let a = 0, b = 0, d = -1, trou = 0; for (let i = 0; i <= S.aigu.length; i++) { const ok = i < S.aigu.length && S.aigu[i] >= s; if (ok) { if (d < 0) d = i; trou = 0; } else if (d >= 0 && (++trou > 4 || i === S.aigu.length)) { const f = i - trou + 1; if (f - d > b - a) { a = d; b = f; } d = -1; trou = 0; } }
  if (b - a < 15) return 'court'; const k = Math.max(2, Math.round((b - a) * 0.12)), y = x.subarray((a + k) * S.pas, (b - k) * S.pas), P = puissance(y); const g = entre(P, sr, 90, 900), h = entre(P, sr, 1800, 15000);
  if (g > h * 2) return 'voix'; if (h < bruit * 4) return 'bruit'; const N = S.aigu.slice(a + k, b - k).map(db), sp = courbe(P, sr); return { sp, moy: db(moyenne(N.map(lin))), max: Math.max(...N), f: centre(sp), duree: (b - a) / 100 };
}
/** Fréquence au milieu de l'énergie, à l'oreille : autant de bruit au-dessous qu'au-dessus. */
const cumul = (sp: number[], p: number) => { const i0 = Math.floor(rangDe(1700)), L = sp.map((v, i) => (i < i0 ? 0 : lin(v) * bande(i))), tot = L.reduce((a, b) => a + b, 0); let s = 0; for (let i = 0; i < NB; i++) { if (s + L[i] >= tot * p) return bande(i - 0.5 + (tot * p - s) / Math.max(1e-30, L[i])); s += L[i]; } return F1; }, centre = (sp: number[]) => cumul(sp, 0.5);
const lisse = (sp: number[], l: number) => sp.map((_, i) => { let s = 0, w = 0; for (let j = 0; j < NB; j++) { const k = Math.exp(-0.5 * ((j - i) / l) ** 2); s += sp[j] * k; w += k; } return s / w; });
const OCT = NB / 4;

/** Réunit cinq prises. La médiane laisse de côté une prise ratée ; un pic n'est retenu que s'il revient dans au moins trois prises sur cinq. */
export function portrait(M: Mesure[]): Son {
  const N = M.map(m => m.sp.map(v => v - m.moy)), moy = Array.from({ length: NB }, (_, i) => mediane(N.map(s => s[i]))), sp = lisse(moy, 0.8), f = centre(sp), bas = cumul(sp, 0.12), haut = cumul(sp, 0.88);
  const R = (s: number[]) => { const a = lisse(s, 0.8), b = lisse(s, OCT * 0.55); return a.map((v, i) => v - b[i]); }, r = R(moy), par = N.map(R), L: Son['pics'] = [], i0 = rangDe(bas * 0.8), i1 = rangDe(Math.min(haut * 1.2, 15000));
  for (let i = Math.max(1, Math.ceil(i0)); i <= Math.min(NB - 2, i1); i++) { if (r[i] < 1.2 || r[i] < r[i - 1] || r[i] <= r[i + 1]) continue; if (sp[i] < Math.max(...sp) - 14 || par.filter(p => Math.max(p[i - 1], p[i], p[i + 1]) > 0.8).length < Math.ceil(M.length * 0.6)) continue; let a = i, b = i; while (a > 0 && r[a] > r[i] / 2) a--; while (b < NB - 1 && r[b] > r[i] / 2) b++; const w = borne((b - a) / OCT, 0.12, 1), k = 2 ** w, d = (r[i - 1] - r[i + 1]) / (2 * (r[i - 1] - 2 * r[i] + r[i + 1]) || 1); L.push({ f: bande(i + borne(d, -0.5, 0.5)), e: r[i] * 1.5, q: borne(Math.sqrt(k) / (k - 1), 2, 10) }); }
  const pics = L.sort((a, b) => b.e - a.e).filter((p, i, A) => A.slice(0, i).every(q => Math.abs(Math.log2(p.f / q.f)) > 0.28)).slice(0, 2);
  // agressive : un pic qui siffle, une énergie ramassée dans peu de place, ou perchée très haut
  const larg = Math.log2(haut / bas), dur = borne((pics[0] ? Math.max(0, pics[0].e - 2) * 0.45 : 0) + Math.max(0, 1.5 - larg) * 2.2 + Math.max(0, moyenne(M.map(m => m.max)) - moyenne(M.map(m => m.moy)) - 2) * 0.3, 0, 8);
  return { f, bas, haut, pics, moy: moyenne(M.map(m => m.moy)), max: Math.max(...M.map(m => m.max)), dur, sp: sp.map(v => Math.round(v * 10) / 10) };
}
const octaves = (s: Son) => borne(Math.log2(s.haut / s.bas), 0.5, 2), qDe = (w: number) => { const k = 2 ** w; return Math.sqrt(k) / (k - 1); };
/** Les deux bandes sont écoutées plus étroites qu'elles ne sont corrigées, pour moins se mélanger. Même valeur dans `sibil.rs`. */
const SERRE = 1.8;
/** Ce qu'un passe-bande du moteur laisse passer d'un spectre, en dB. */
const passe = (sp: number[], f: number, q: number) => db(sp.reduce((s, v, i) => { const x = bande(i) / f; return s + (lin(v) * bande(i)) / (1 + (q * (x - 1 / x)) ** 2); }, 0));
export function profil(S: Mesure[], CH: Mesure[], nom: string, id: number, t: number): Profil { const s = portrait(S), ch = portrait(CH), d = (m: Mesure) => passe(m.sp, s.f, qDe(octaves(s)) * SERRE) - passe(m.sp, ch.f, qDe(octaves(ch)) * SERRE), a = mediane(S.map(d)), b = mediane(CH.map(d)); return { id, nom, t, s, ch, lim: (a + b) / 2, sep: borne((a - b) / 2, 1, 20) }; }
/** Les réglages cachés que le moteur attend. */
export function versEffet(p: Profil): Record<string, number> { const un = (k: string, s: Son) => ({ [k + 'f']: s.f, [k + 'w']: octaves(s), [k + 'p1']: s.pics[0]?.f ?? 0, [k + 'e1']: s.pics[0]?.e ?? 0, [k + 'q1']: s.pics[0]?.q ?? 5, [k + 'p2']: s.pics[1]?.f ?? 0, [k + 'e2']: s.pics[1]?.e ?? 0, [k + 'l']: s.dur }); return Object.fromEntries(Object.entries({ ...un('s', p.s), ...un('c', p.ch), lim: p.lim, sep: p.sep, prof: p.id, fs: p.s.f, fc: p.ch.f }).map(([k, v]) => [k, Math.round(v * 100) / 100])); }
/** Réglages de l'effet qui appartiennent à la voix, pas au preset. */
export const DE_LA_VOIX = ['sf', 'sw', 'sp1', 'se1', 'sq1', 'sp2', 'se2', 'sl', 'cf', 'cw', 'cp1', 'ce1', 'cq1', 'cp2', 'ce2', 'cl', 'lim', 'sep', 'prof'];
/** Un numéro que le moteur garde sans arrondi. */
export const numero = () => 1 + Math.floor(Math.random() * 15_999_998);
/** Lit un profil venu d'un fichier ou du compte. `null` s'il est abîmé. */
export function lisProfil(x: any): Profil | null {
  const n = (v: any, a: number, b: number) => { if (typeof v !== 'number' || !isFinite(v)) throw 0; return borne(v, a, b); }, son = (s: any): Son => ({ f: n(s.f, 1000, 16000), bas: n(s.bas, 1000, 16000), haut: n(s.haut, 1000, 16000), pics: (Array.isArray(s.pics) ? s.pics : []).slice(0, 2).map((p: any) => ({ f: n(p.f, 1000, 16000), e: n(p.e, 0, 40), q: n(p.q, 1, 14) })), moy: n(s.moy, -120, 0), max: n(s.max, -120, 6), dur: n(s.dur, 0, 8), sp: Array.from({ length: NB }, (_, i) => n(s.sp[i], -160, 60)) });
  try { const id = n(x.id, 1, 16e6), nom = typeof x.nom === 'string' ? x.nom.trim().slice(0, 60) : ''; return { id: Math.round(id), nom: nom || 'Voix', t: n(x.t, 0, 1e14), s: son(x.s), ch: son(x.ch), lim: n(x.lim, -30, 30), sep: n(x.sep, 1, 20) }; } catch { return null; }
}
