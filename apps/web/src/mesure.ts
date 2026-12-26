// Mesures sur le son : bandes de fréquences, corrélation, hauteur de voix. Aucune IA ici, seulement du calcul ; les conseils viennent de ces chiffres.
import type { Pcm } from '@newlabs/project-format';
/** Transformée de Fourier rapide, sur place, taille puissance de 2. */
export function fft(re: Float64Array, im: Float64Array) {
  const n = re.length; for (let i = 1, j = 0; i < n; i++) { let b = n >> 1; for (; j & b; b >>= 1) j ^= b; j ^= b; if (i < j) { [re[i], re[j]] = [re[j], re[i]]; [im[i], im[j]] = [im[j], im[i]]; } }
  for (let L = 2; L <= n; L <<= 1) { const a = (-2 * Math.PI) / L, wr = Math.cos(a), wi = Math.sin(a), H = L >> 1; for (let i = 0; i < n; i += L) { let cr = 1, ci = 0; for (let k = 0; k < H; k++) { const p = i + k, q = p + H, xr = re[q] * cr - im[q] * ci, xi = re[q] * ci + im[q] * cr; re[q] = re[p] - xr; im[q] = im[p] - xi; re[p] += xr; im[p] += xi; const t = cr * wr - ci * wi; ci = cr * wi + ci * wr; cr = t; } } }
}
/** Bornes des bandes, en Hz : sous-grave, grave, bas médium, médium, présence, aigu. */
export const BANDS = [20, 60, 120, 400, 1500, 5000, 16000];
export const BANDN: [string, string][] = [['Sous-grave', 'Sub'], ['Grave', 'Bass'], ['Bas médium', 'Low mids'], ['Médium', 'Mids'], ['Présence', 'Presence'], ['Aigu', 'Highs']];
const N = 4096, WIN = Float64Array.from({ length: N }, (_, i) => 0.5 - 0.5 * Math.cos((2 * Math.PI * i) / N));
/** Énergie par bande et par tranche d'environ 0,1 s. */
export function bandFrames(p: Pcm, hop = 4096): Float32Array[] {
  const n = p.ch[0].length, out: Float32Array[] = [], re = new Float64Array(N), im = new Float64Array(N), ix = BANDS.map(f => Math.min(N / 2, Math.max(1, Math.round((f * N) / p.sr))));
  for (let a = 0; a + N <= n; a += hop) { const l = p.ch[0], r = p.ch[1] ?? l; for (let i = 0; i < N; i++) { re[i] = 0.5 * (l[a + i] + r[a + i]) * WIN[i]; im[i] = 0; } fft(re, im); const b = new Float32Array(6); for (let k = 0; k < 6; k++) { let s = 0; for (let i = ix[k]; i < Math.max(ix[k] + 1, ix[k + 1]); i++) s += re[i] * re[i] + im[i] * im[i]; b[k] = s / (N * N * 0.09375); } out.push(b); } return out;
}
export const dB = (e: number) => 10 * Math.log10(e + 1e-12);
export type Meas = { peak: number; rms: number; crest: number; corr: number; lowW: number; bands: number[]; fr: Float32Array[]; act: number };
/** Résumé d'un rendu : crête et niveau en dB, corrélation gauche-droite, largeur des graves, part de chaque bande, part du temps où ça joue. */
export function measure(p: Pcm): Meas {
  const l = p.ch[0], r = p.ch[1] ?? l, n = l.length; let pk = 0, s = 0, lr = 0, ll = 0, rr = 0, a = 0, b = 0, ms = 0, mm = 0; const k = 1 - Math.exp((-2 * Math.PI * 120) / p.sr);
  for (let i = 0; i < n; i++) { const x = l[i], y = r[i], m = Math.max(Math.abs(x), Math.abs(y)); if (m > pk) pk = m; ll += x * x; rr += y * y; lr += x * y; a += k * (x - a); b += k * (y - b); ms += (a - b) ** 2; mm += (a + b) ** 2; } s = (ll + rr) / 2;
  const fr = bandFrames(p), T = [0, 0, 0, 0, 0, 0], E = fr.map(f => f.reduce((q, v) => q + v, 0)), top = Math.max(1e-12, ...E); let act = 0; fr.forEach((f, i) => { if (E[i] > top * 1e-3) { act++; f.forEach((v, j) => { T[j] += v; }); } }); const sum = T.reduce((q, v) => q + v, 0) || 1, rms = 10 * Math.log10(s / Math.max(1, n) + 1e-12), peak = 20 * Math.log10(pk + 1e-9);
  return { peak, rms, crest: peak - rms, corr: ll * rr > 1e-12 ? lr / Math.sqrt(ll * rr) : 1, lowW: mm > 1e-9 ? ms / mm : 0, bands: T.map(v => v / sum), fr, act: fr.length ? act / fr.length : 0 };
}
/** Écart en dB entre la voix et le reste, dans la bande des paroles (1,5 à 5 kHz et médium), seulement quand la voix est là. Négatif : la voix est couverte. */
export function overlap(v: Float32Array[], o: Float32Array[]): number { const b = (f: Float32Array) => f[3] * 0.5 + f[4], top = Math.max(1e-12, ...v.map(b)); let a = 0, c = 0; v.forEach((f, i) => { if (b(f) > top * 0.02 && o[i]) { a += b(f); c += b(o[i]); } }); return c > 1e-10 ? dB(a) - dB(c) : 40; }

/** Hauteur de la voix toutes les 20 ms (autocorrélation normalisée, 65 à 1 100 Hz). 0 quand il n'y a pas de note. */
export function pitchTrack(p: Pcm): { f0: Float32Array; e: Float32Array; hop: number } {
  const q = Math.max(1, Math.floor(p.sr / 11025)), sr = p.sr / q, l = p.ch[0], r = p.ch[1] ?? l, n = Math.floor(l.length / q), x = new Float32Array(n); let y = 0; const k = 1 - Math.exp((-2 * Math.PI * 1800) / p.sr); let z = 0; for (let i = 0; i < n * q; i++) { y += k * ((l[i] + r[i]) / 2 - y); z += k * (y - z); if (i % q === 0) x[i / q] = z; }
  const hop = Math.round(sr * 0.02), W = Math.round(sr * 0.032), lo = Math.floor(sr / 1100), hi = Math.ceil(sr / 65), m = Math.max(0, Math.floor((n - W - hi) / hop)), f0 = new Float32Array(m), e = new Float32Array(m), c = new Float32Array(hi + 2);
  for (let t = 0; t < m; t++) { const a = t * hop; let e0 = 0; for (let i = 0; i < W; i++) e0 += x[a + i] ** 2; e[t] = e0 / W; if (e0 < 1e-5) continue; let e1 = 0; for (let i = lo; i < lo + W; i++) e1 += x[a + i] ** 2; let best = 0; for (let L = lo; L <= hi; L++) { let s = 0; for (let i = 0; i < W; i++) s += x[a + i] * x[a + i + L]; c[L] = (2 * s) / (e0 + e1 + 1e-9); if (c[L] > best) best = c[L]; e1 += x[a + L + W] ** 2 - x[a + L] ** 2; }
    if (best < 0.72) continue; for (let L = lo + 1; L < hi; L++) if (c[L] > best * 0.9 && c[L] >= c[L - 1] && c[L] >= c[L + 1]) { const d = (c[L - 1] - c[L + 1]) / (2 * (c[L - 1] - 2 * c[L] + c[L + 1]) || 1); f0[t] = sr / (L + d); break; } }
  // Une valeur isolée, à plus de trois demi-tons de ses deux voisines, est une erreur de lecture.
  for (let t = 1; t + 1 < m; t++) if (f0[t] && f0[t - 1] && f0[t + 1] && Math.abs(Math.log2(f0[t] / f0[t - 1])) > 0.25 && Math.abs(Math.log2(f0[t] / f0[t + 1])) > 0.25) f0[t] = 0; return { f0, e, hop: hop / sr };
}
export type Vox = { sung: number; lo: number; hi: number; med: number; off: number; far: number; noise: number; level: number; dyn: number; ess: number; pop: number; peak: number };
/** Portrait d'une prise : tessiture (notes MIDI), justesse en centièmes de demi-ton, bruit de fond, écart de volume, sifflantes, souffles graves. `scale` : 12 notes permises. */
export function voxStats(p: Pcm, scale: boolean[] | null): Vox | null {
  const { f0, e } = pitchTrack(p), S = [...f0], st: number[] = []; for (let t = 2; t + 2 < S.length; t++) { const w = S.slice(t - 2, t + 3); if (w.every(v => v > 0)) { const m = w.map(v => 69 + 12 * Math.log2(v / 440)), a = Math.min(...m), b = Math.max(...m); if (b - a < 0.6) st.push(m.sort((x, y) => x - y)[2]); } }
  const E = [...e].map(dB).filter(v => v > -110).sort((a, b) => a - b); if (E.length < 20) return null; const at = (A: number[], q: number) => A[Math.min(A.length - 1, Math.floor(A.length * q))], lev = at(E, 0.85), loud = E.filter(v => v > lev - 24), M = [...st].sort((a, b) => a - b), dev = st.map(m => { let b = 9; for (let k = Math.floor(m) - 2; k <= m + 2; k++) if (!scale || scale[((k % 12) + 12) % 12]) b = Math.min(b, Math.abs(m - k)); return b * 100; }).sort((a, b) => a - b);
  const m = measure(p), fr = m.fr, pr = fr.map(f => f.reduce((q, v) => q + v, 0)), top = Math.max(...pr), on = fr.filter((_, i) => pr[i] > top * 0.01), ess = on.map(f => f[5] / (f[3] + f[4] + f[5] + 1e-12)).sort((a, b) => a - b), pop = on.filter(f => f[0] > (f[1] + f[2] + f[3]) * 1.5).length / Math.max(1, on.length);
  return { sung: st.length / Math.max(1, S.length), lo: M.length ? at(M, 0.05) : 0, hi: M.length ? at(M, 0.95) : 0, med: M.length ? at(M, 0.5) : 0, off: dev.length ? at(dev, 0.5) : 0, far: dev.length ? dev.filter(x => x > 35).length / dev.length : 0, noise: at(E, 0.05), level: lev, dyn: at(loud, 0.95) - at(loud, 0.1), ess: ess.length ? at(ess, 0.92) : 0, pop, peak: m.peak };
}
