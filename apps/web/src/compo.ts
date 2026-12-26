// Compositeur : trois petits réseaux récurrents entraînés pour NewLabs (accords, mélodie et basse, batterie), exécutés ici en JavaScript, sans connexion.
// Données d'entraînement et recette : tools/compo. Le studio choisit la tonalité, le style et la densité ; le réseau choisit les notes.
type M = { r: number; c: number; d: Float32Array }; type Net = Record<string, M>;
export type Nets = { mel: Net; cho: Net; dru: Net };
/** Fichier : longueur de l'index, index JSON, puis les poids en demi-précision. */
export function readNets(b: ArrayBuffer): Nets {
  const v = new DataView(b), n = v.getUint32(0, true), h = JSON.parse(new TextDecoder().decode(new Uint8Array(b, 4, n))) as Record<string, Record<string, [number, number, number]>>, base = 4 + n, out: any = {};
  const f16 = (x: number) => { const s = x & 0x8000 ? -1 : 1, e = (x >> 10) & 31, f = x & 1023; return e ? s * 2 ** (e - 15) * (1 + f / 1024) : s * 2 ** -14 * (f / 1024); };
  for (const [k, T] of Object.entries(h)) { out[k] = {}; for (const [t, [r, c, at]] of Object.entries(T)) { const d = new Float32Array(r * c); for (let i = 0; i < d.length; i++) d[i] = f16(v.getUint16(base + (at + i) * 2, true)); out[k][t] = { r, c, d }; } } return out;
}
const sig = (x: number) => 1 / (1 + Math.exp(-x));
/** Une étape de réseau récurrent à portes. */
function gru(N: Net, x: Float32Array, h: Float32Array) {
  const H = h.length, W = N['gru.weight_ih_l0'], U = N['gru.weight_hh_l0'], a = N['gru.bias_ih_l0'].d, b = N['gru.bias_hh_l0'].d, wx = new Float32Array(3 * H), wh = new Float32Array(3 * H), n = x.length, o = new Float32Array(H);
  for (let i = 0; i < 3 * H; i++) { let s = a[i], q = i * n; for (let j = 0; j < n; j++) s += W.d[q + j] * x[j]; wx[i] = s; s = b[i]; q = i * H; for (let j = 0; j < H; j++) s += U.d[q + j] * h[j]; wh[i] = s; }
  for (let i = 0; i < H; i++) { const r = sig(wx[i] + wh[i]), z = sig(wx[H + i] + wh[H + i]), c = Math.tanh(wx[2 * H + i] + r * wh[2 * H + i]); o[i] = (1 - z) * c + z * h[i]; } return o;
}
const lin = (N: Net, h: Float32Array) => { const W = N['out.weight'], b = N['out.bias'].d, o = new Float32Array(W.r); for (let i = 0; i < W.r; i++) { let s = b[i]; for (let j = 0; j < W.c; j++) s += W.d[i * W.c + j] * h[j]; o[i] = s; } return o; };
const cat = (L: Float32Array[]) => { const o = new Float32Array(L.reduce((s, x) => s + x.length, 0)); let p = 0; for (const x of L) { o.set(x, p); p += x.length; } return o; };
const emb = (N: Net, k: string, i: number) => { const m = N[k + '.weight']; return m.d.subarray(i * m.c, (i + 1) * m.c); };
export type Rnd = () => number;
export const seeded = (s: number): Rnd => () => { s = (s + 0x6d2b79f5) | 0; let t = Math.imul(s ^ (s >>> 15), 1 | s); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
/** Tirage selon les probabilités du réseau : `temp` règle l'audace, `keep` coupe les choix les plus improbables. */
export function pick(o: Float32Array, temp: number, rnd: Rnd, keep = 0.93) {
  let m = -1e9; for (const x of o) if (x > m) m = x; const p = [...o].map((x, i) => ({ i, p: Math.exp((x - m) / Math.max(0.05, temp)) })).sort((a, b) => b.p - a.p); let s = 0; for (const x of p) s += x.p; let c = 0, n = 0; while (n < p.length && c < keep * s) c += p[n++].p; let r = rnd() * c; for (let i = 0; i < n; i++) { r -= p[i].p; if (r <= 0) return p[i].i; } return p[0].i;
}
// ── Entrées des réseaux ──
export const stepMel = (N: Net, h: Float32Array, a: { p: number; p16: number; p32: number; c: number; cn: number; pos: number; bar: number; cond: number }): [Float32Array, Float32Array] => { const s = gru(N, cat([emb(N, 'tok', a.p), emb(N, 'tok', a.p16), emb(N, 'tok', a.p32), emb(N, 'ch', a.c), emb(N, 'ch', a.cn), emb(N, 'pos', a.pos), emb(N, 'bar', a.bar), emb(N, 'cond', a.cond)]), h); return [lin(N, s), s]; };
export const stepCho = (N: Net, h: Float32Array, a: { p: number; p2: number; p8: number; pos: number; cond: number }): [Float32Array, Float32Array] => { const s = gru(N, cat([emb(N, 'ch', a.p), emb(N, 'ch', a.p2), emb(N, 'ch', a.p8), emb(N, 'pos', a.pos), emb(N, 'cond', a.cond)]), h); return [lin(N, s), s]; };
export const stepDru = (N: Net, h: Float32Array, x: Float32Array, pos: number, bar: number, cond: number): [Float32Array, Float32Array] => { const s = gru(N, cat([x, emb(N, 'pos', pos), emb(N, 'bar', bar), emb(N, 'cond', cond)]), h); return [lin(N, s), s]; };
const size = (N: Net) => N['out.weight'].c;

// ── Musique ── les réseaux travaillent en do majeur ou la mineur ; on transpose ensuite.
/** Genres des accords et mélodies : 1 classique, 2 traditionnel, 3 musiques actuelles. */
export type Genre = 1 | 2 | 3;
/** Note de référence : la tonique du mode majeur, ou celle du relatif majeur en mineur. */
export const refOf = (key: number) => (key < 0 ? 0 : key < 12 ? key : (key - 12 + 3) % 12);
export const isMin = (key: number) => key > 11;
/** Suite d'accords : un code par demi-mesure (fondamentale + 12 × qualité : 0 majeur, 1 mineur, 2 diminué), relatif à `refOf`. */
export function genChords(N: Net, o: { bars: number; key: number; genre: Genre; temp: number; rnd: Rnd; slow: boolean }): number[] {
  const cond = (isMin(o.key) ? 4 : 0) + o.genre, T = isMin(o.key) ? 21 : 0, C: number[] = [], n = o.bars * 2; let h: Float32Array = new Float32Array(size(N)); const at = (i: number) => (i < 0 ? 36 : C[i]);
  // La mise en route sur une mesure de tonique donne le mode au réseau ; elle n'est pas gardée.
  for (let i = 0; i < 8; i++) { const w = [T, T, T, T, T, T, T, T], g = (k: number) => (k < 0 ? 36 : w[k]); [, h] = stepCho(N, h, { p: g(i - 1), p2: g(i - 2), p8: 36, pos: i % 8, cond }); }
  for (let i = 0; i < n; i++) { let l: Float32Array; [l, h] = stepCho(N, h, { p: i ? C[i - 1] : T, p2: i > 1 ? C[i - 2] : T, p8: i > 7 ? at(i - 8) : T, pos: i % 8, cond }); let k: number;
    if (i === 0) k = T; else if (o.slow && i % 2) k = C[i - 1]; else { if (o.slow) { l = l.slice(); l[C[i - 1]] -= 2.2; if (i > 3) l[C[i - 4]] -= 0.4; } k = pick(l, o.temp, o.rnd); } C.push(k); }
  return C;
}
export type Voice = 'mel' | 'bas'; type Ev = { s: number; d: number; n: number; v: number };
/** Mélodie ou basse sur la grille d'accords. `start` : notes déjà écrites que le réseau prolonge (en temps, transposées). */
export function genMelody(N: Net, C: number[], o: { voice: Voice; key: number; genre: Genre; temp: number; dens: number; lock: boolean; rnd: Rnd; start?: Ev[] }): Ev[] {
  const lo = o.voice === 'bas' ? 24 : 48, ref = refOf(o.key), up = ref > 6 ? ref - 12 : ref, cond = (o.voice === 'bas' ? 8 : 0) + (isMin(o.key) ? 4 : 0) + o.genre, S = C.length * 8, X: number[] = []; let h: Float32Array = new Float32Array(size(N));
  const S0 = [0, 2, 4, 5, 7, 9, 11], pre: number[] = []; if (o.start?.length) { const e = Math.max(...o.start.map(n => n.s + n.d)), L = Math.ceil(e / 4 - 1e-6) * 16; for (let i = 0; i < L; i++) pre.push(1); let sh = 0; const med = [...o.start].map(n => n.n).sort((a, b) => a - b)[o.start.length >> 1] - up; while (med + sh < lo + 12) sh += 12; while (med + sh >= lo + 24) sh -= 12; for (const n of [...o.start].sort((a, b) => a.s - b.s || a.n - b.n)) { const i = Math.round(n.s * 4), q = n.n - up + sh - lo; if (i >= L || q < 0 || q > 36) continue; pre[i] = 2 + q; for (let j = i + 1; j < Math.min(L, i + Math.round(n.d * 4)); j++) pre[j] = 0; } }
  const all = pre, at = (i: number) => (i < 0 ? 1 : all[i]), ch = (i: number) => C[Math.min(C.length - 1, Math.max(0, (i < pre0 ? i : i - pre0) >> 3)) % C.length], pre0 = pre.length;
  for (let i = 0; i < pre0 + S; i++) { let l: Float32Array; [l, h] = stepMel(N, h, { p: at(i - 1), p16: at(i - 16), p32: at(i - 32), c: ch(i), cn: ch(Math.min(pre0 + S - 1, i + 8)), pos: i % 16, bar: (i >> 4) % 4, cond }); if (i < pre0) continue;
    l = l.slice(); const d = o.dens; l[0] -= d * 1.6; l[1] -= d * 1.1; let r0 = 0; while (r0 < 24 && i - 1 - r0 >= pre0 && at(i - 1 - r0) === 1) r0++; if (r0 > 6 || (i > pre0 + 3 && !X.some(x => x > 1))) l[1] -= Math.max(1, r0 - 6) * 0.5; if (i === pre0) l[0] = -1e9; if (at(i - 1) === 1) l[0] = -1e9; for (let q = 2; q < 39; q++) if (o.lock && !S0.includes((q - 2 + lo) % 12)) l[q] = -1e9; all.push(pick(l, o.temp, o.rnd)); X.push(all[i]); }
  const E: Ev[] = []; X.forEach((k, i) => { if (k > 1) E.push({ s: i / 4, d: 0.25, n: k - 2 + lo + up, v: Math.min(1, 0.68 + (i % 4 ? 0 : 0.1) + (i % 16 ? 0 : 0.08) + o.rnd() * 0.08) }); else if (k === 0 && E.length) E[E.length - 1].d += 0.25; }); return E;
}
/** Styles appris par le réseau de batterie, dans son ordre. */
export const DSTYLE: [string, string][] = [['Rock', 'Rock'], ['Funk', 'Funk'], ['Jazz', 'Jazz'], ['Hip-hop', 'Hip-hop'], ['Latin', 'Latin'], ['Soul', 'Soul'], ['Afro-cubain', 'Afro-Cuban'], ['Punk', 'Punk'], ['Nouvelle-Orléans', 'New Orleans'], ['Country', 'Country'], ['Pop', 'Pop'], ['Reggae', 'Reggae'], ['Gospel', 'Gospel'], ['Dance', 'Dance'], ['Afrobeat', 'Afrobeat'], ['Blues', 'Blues']];
/** Du réseau aux pads du studio : grosse caisse, caisse claire, charlestons, toms, crash, ride. */
const DPAD = [36, 38, 43, 44, 40, 41, 42, 45, 46];
export function genDrums(N: Net, o: { bars: number; style: number; temp: number; dens: number; fill: boolean; rnd: Rnd; human: number }): Ev[] {
  const L = N['L'].d, S = (o.bars + 1) * 16, H: Float32Array[] = [], V: Float32Array[] = [], z = new Float32Array(9), E: Ev[] = []; let h: Float32Array = new Float32Array(size(N));
  for (let i = 0; i < S; i++) { const end = o.fill && i >= S - 8, g = (A: Float32Array[], k: number) => A[i - k] ?? z; let l: Float32Array; [l, h] = stepDru(N, h, cat([g(H, 1), g(V, 1), g(H, 16), g(H, 32)]), i % 16, (i >> 4) % 4, o.style + (end ? 17 : 0)); const x = new Float32Array(9), v = new Float32Array(9);
    for (let k = 0; k < 9; k++) { let s = l[k]; for (let j = 0; j < k; j++) s += L[k * 9 + j] * x[j]; const p = sig((s + o.dens * 0.8) / Math.max(0.05, o.temp)); if (p > 0.04 && o.rnd() < p) { x[k] = 1; v[k] = sig(l[9 + k]); } } H.push(x); V.push(v);
    // La première mesure met le réseau dans le rythme : elle n'est pas gardée.
    if (i >= 16) for (let k = 0; k < 9; k++) if (x[k] && !(k === 2 && x[3])) E.push({ s: Math.max(0, (i - 16 + Math.tanh(l[18 + k]) * 0.5 * o.human) / 4), d: 0.25, n: DPAD[k], v: Math.max(0.12, Math.min(1, v[k] * (1 + (o.rnd() - 0.5) * 0.16 * o.human))) }); }
  return E;
}
// ── Choix ── le réseau écrit plusieurs essais ; on garde celui qui respecte le mieux quelques repères d'écriture (temps forts, densité, notes de l'accord).
export function best<X>(n: number, make: () => X, score: (x: X) => number): X { let b = make(), s = score(b); for (let i = 1; i < n; i++) { const x = make(), v = score(x); if (v > s) { b = x; s = v; } } return b; }
export function scoreDrums(E: Ev[], bars: number, style: number): number {
  const at = (n: number[], bar: number, st: number) => E.some(e => n.includes(e.n) && Math.round(e.s * 4) === bar * 16 + st), per = (n: number[]) => E.filter(e => n.includes(e.n)).length / bars, back = ![2, 4, 6, 8, 11, 14].includes(style); let s = 0; for (let b = 0; b < bars; b++) { if (at([36], b, 0)) s += 1; if (back) s += (at([38, 39], b, 4) ? 1 : -0.5) + (at([38, 39], b, 12) ? 1 : -0.5); }
  s = (s / bars) * 2; const k = per([36]), c = per([38]), h = per([43, 44, 46]); s -= Math.max(0, 1.2 - k) * 2 + Math.max(0, k - 5) + Math.max(0, 1 - c) * 2 + Math.max(0, c - 5) * 0.7 + Math.max(0, 5 - h) * 0.6 + Math.max(0, h - 14) * 0.5; return s;
}
export function scoreMelody(E: Ev[], C: number[], key: number, bass: boolean): number {
  const bars = C.length / 2, ref = refOf(key); if (E.length < bars) return -9; const per = E.length / bars, lo = bass ? 1.5 : 2.2, hi = bass ? 8 : 8.5; let s = -Math.max(0, lo - per) * 2 - Math.max(0, per - hi), leap = 0, same = 0, chord = 0, cw = 0; for (let i = 0; i < E.length; i++) { const e = E[i], P = chordPcs(C[Math.min(C.length - 1, Math.floor(e.s / 2))], ref, false), w = e.s % 1 < 0.05 ? e.d + 0.5 : e.d * 0.4; cw += w; if (P.includes(e.n % 12)) chord += w * (bass && e.n % 12 === P[0] ? 1.3 : 1); if (i) { const d = Math.abs(e.n - E[i - 1].n); if (d > 7) leap += d > 12 ? 2 : 1; if (!d) same++; } }
  s += (chord / Math.max(0.1, cw)) * 3 - (leap / E.length) * 3 - Math.max(0, same / E.length - (bass ? 0.75 : 0.5)) * 4; if (new Set(E.map(e => e.n)).size < (bass ? 2 : 4)) s -= 1.5; const end = Math.max(...E.map(e => e.s + e.d)); if (end < (bars - 1) * 4 + 1) s -= 2;
  // Un motif rythmique qui revient d'une mesure à l'autre rend la phrase mémorisable.
  const R = Array.from({ length: bars }, (_, b) => new Set(E.filter(e => Math.floor(e.s / 4) === b).map(e => Math.round((e.s % 4) * 4)))); let m = 0; for (let b = 2; b < bars; b++) { const a = R[b - 2], c = R[b], u = new Set([...a, ...c]).size; if (u) m += [...a].filter(x => c.has(x)).length / u; } if (bars > 2) s += (m / (bars - 2)) * 1.5; return s;
}
export function scoreChords(C: number[]): number { const D = new Set(C).size, want = Math.min(4, Math.max(2, C.length / 2)); let run = 0, r = 0; for (let i = 1; i < C.length; i++) { r = C[i] === C[i - 1] ? r + 1 : 0; if (r > 3) run++; } return -Math.abs(D - want) - run * 0.8 + (C[C.length - 1] !== C[0] ? 0.7 : 0) - C.filter(c => c >= 24).length * 0.4 - C.filter(c => ![0, 14, 16, 5, 7, 21, 35, 4].includes(c)).length * 0.25; }
// ── Écriture des accords ── renversements choisis pour que les voix bougent peu ; les couleurs sont ajoutées par règle, pas par le réseau.
const TRI = [[0, 4, 7], [0, 3, 7], [0, 3, 6]];
export const chordPcs = (c: number, ref: number, rich: boolean) => { const r = c % 12, q = (c / 12) | 0, iv = [...TRI[q]]; if (rich) { const S = [0, 2, 4, 5, 7, 9, 11], sev = [10, 11].find(i => S.includes((r + i) % 12)); if (sev !== undefined && q < 2) iv.push(sev); } return iv.map(i => (r + i + ref) % 12); };
export function voice(C: number[], key: number, rich: boolean, len = 2): Ev[] {
  const ref = refOf(key), E: Ev[] = []; let prev: number[] = [], last = -1; C.forEach((c, i) => { if (c === last && i % 8) { for (const e of E) if (e.s + e.d > i * len - 1e-6 && e.s + e.d < i * len + 1e-6) e.d += len; return; } last = c; const pcs = chordPcs(c, ref, rich); let best: number[] = [], bs = 1e9;
    for (let base = 52; base < 64; base++) { const v = pcs.map(p => base + ((((p - base) % 12) + 12) % 12)).sort((a, b) => a - b); if (v[v.length - 1] - v[0] > 11) continue; const s = prev.length ? v.reduce((q, n) => q + Math.min(...prev.map(m => Math.abs(m - n))), 0) + prev.reduce((q, n) => q + Math.min(...v.map(m => Math.abs(m - n))), 0) + Math.abs(v[0] - 57) * 0.15 : Math.abs(v[0] - 57); if (s < bs) { bs = s; best = v; } } prev = best; best.forEach((n, k) => E.push({ s: i * len, d: len, n, v: 0.62 + (k ? 0 : 0.06) })); }); return E.map(e => ({ ...e, d: e.d - 0.06 }));
}
/** Nom court d'un accord de la suite. */
export const chordName = (c: number, key: number, N12: string[]) => N12[(c + refOf(key)) % 12] + ['', 'm', 'dim'][(c / 12) | 0];
let nets: Promise<Nets> | null = null;
export const loadNets = () => (nets ??= fetch(new URL('compo.bin', document.baseURI)).then(r => { if (!r.ok) throw new Error('HTTP ' + r.status); return r.arrayBuffer(); }).then(readNets).catch(e => { nets = null; throw e; }));
