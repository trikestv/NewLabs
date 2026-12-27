// Modèle de projet NewLabs, format de fichier .newlabs et conversion MIDI.
import { strFromU8, strToU8, unzipSync, zipSync } from 'fflate';
/** Plugin de l'ordinateur : ce qu'il faut pour le retrouver, et son état complet en base64. */
export type VstRef = { cid: string; chemin: string; nom: string; editeur: string; etat?: string };
export type FxInst = { uid: string; id: string; on: boolean; mix: number; sc: number; p: Record<string, number>; /** avec l'identifiant « vst3 » */ vst?: VstRef };
/** `h` : note de batterie dont la longueur compte. Sans lui, le coup sonne en entier. */
export type Note = { s: number; d: number; n: number; v: number; h?: 1 };
export type Take = { sample: string; off: number; dur: number };
export type CompSeg = { from: number; to: number; take: number };
export type Clip = { id: string; kind: 'audio' | 'midi'; name: string; start: number;
  sample?: string; off: number; dur: number; gain: number; fin: number; fout: number; rate: number; rev: boolean; takes?: Take[]; comp?: CompSeg[]; src?: { sample: string; ratio: number; semi: number; off: number; dur: number };
  /** Tension des fondus, de -1 (départ lent) à 1 (départ rapide) ; clip muet ; fondus posés par un chevauchement (1 : entrée, 2 : sortie). */
  cin?: number; cout?: number; mute?: boolean; ax?: number;
  len: number; loop: number; notes: Note[] };
export type Kind = 'voice' | 'guitar' | 'bass' | 'audio' | 'synth' | 'drums' | 'sampler' | 'bus';
export type Auto = { id: string; fx: string | null; p: string; on: boolean; pts: { b: number; v: number }[] };
/** Arpégiateur de piste : les accords tenus deviennent des notes jouées tour à tour. `mode` : 0 monter, 1 descendre, 2 aller-retour, 3 ordre joué, 4 hasard, 5 accord répété. `rate` en temps, `gate` et `swing` de 0 à 1. */
export type Arp = { on: boolean; mode: number; rate: number; oct: number; gate: number; swing: number };
export const ARP0: Arp = { on: true, mode: 0, rate: 0.25, oct: 1, gate: 0.8, swing: 0 };
export type Inst = { patch: number; p: number[] } ;
export type Track = { id: number; name: string; kind: Kind; color: string; vol: number; pan: number; mute: boolean; solo: boolean; arm: boolean; mon: 'off' | 'direct' | 'fx'; ab: boolean; fx: FxInst[]; pre?: string; sends: { bus: number; db: number }[]; clips: Clip[]; autos: Auto[]; arp?: Arp; /** plugin joué à la place du synthé, dans l'application Windows ; ailleurs, le synthé prend le relais */ vsti?: VstRef;
  synth?: Inst; drums?: { kit: number; pp: number[]; /** Sons personnels posés sur les pads, à la place de ceux du kit. */ own?: ({ id: string; name: string } | null)[] }; sampler?: { sample: string | null; name: string; slices: [number, number][]; p: number[] }; frozen?: { sample: string; start: number; dur: number } | null };
export type SampleInfo = { name: string; sr: number; ch: number; len: number };
export type Project = { v: 1; id: string; name: string; created: number; updated: number; bpm: number; sig: number; key: number; loop: { on: boolean; a: number; b: number }; punch: boolean; metro: boolean; countin: number; tracks: Track[]; master: Track; markers: { id: string; b: number; name: string }[]; samples: Record<string, SampleInfo>; nextId: number; /** Paroles, une ligne par phrase. */ lyrics?: string };
export type Pcm = { sr: number; ch: Float32Array[] };

export const uid = () => Math.random().toString(36).slice(2, 10) + Date.now().toString(36).slice(-4);
export const COLORS = ['#F9A03F', '#22D3EE', '#FF8A5C', '#3DDC97', '#F472B6', '#FACC15', '#60A5FA', '#FB7185', '#A3E635', '#C084FC'];
export const NOTE_FR = ['Do', 'Do♯', 'Ré', 'Mi♭', 'Mi', 'Fa', 'Fa♯', 'Sol', 'La♭', 'La', 'Si♭', 'Si'];
export const NOTE_EN = ['C', 'C♯', 'D', 'E♭', 'E', 'F', 'F♯', 'G', 'A♭', 'A', 'B♭', 'B'];
export const keyName = (k: number, en = false) => k < 0 ? (en ? 'No key' : 'Sans tonalité') : (en ? NOTE_EN : NOTE_FR)[k % 12] + (k > 11 ? (en ? ' minor' : ' mineur') : en ? ' major' : ' majeur');
export const isAudio = (k: Kind) => k === 'voice' || k === 'guitar' || k === 'bass' || k === 'audio';
export const isInst = (k: Kind) => k === 'synth' || k === 'drums' || k === 'sampler';
/** Exposant de la courbe pour une tension donnée, identique dans le moteur et à l'écran. */
export const fadeExp = (c = 0) => 2 ** (-2.5 * c);
export const fadeShape = (x: number, c = 0) => Math.sin(Math.max(0, Math.min(1, x)) * (Math.PI / 2)) ** fadeExp(c);
/** Volume du clip dû aux fondus, `x` de 0 à 1 sur sa durée. */
export const fadeEnv = (c: Clip) => (x: number) => { const t = x * c.dur; return (t < c.fin ? fadeShape(t / c.fin, c.cin) : 1) * (c.dur - t < c.fout ? fadeShape((c.dur - t) / c.fout, c.cout) : 1); };
/** Deux clips audio qui se chevauchent sur une piste se croisent tout seuls ; un fondu réglé à la main n'est jamais touché. */
export function autoCross(t: { clips: Clip[] }, bpm: number) { const a = t.clips.filter(c => c.kind === 'audio').sort((x, y) => x.start - y.start), k = 60 / bpm; a.forEach((c, i) => { const p = a[i - 1], n = a[i + 1], e = c.start * k + c.dur, ov = (q: Clip | undefined, d: number) => (q && d > 0.004 && d < Math.min(c.dur, q.dur) ? d : 0), i1 = ov(p, p ? p.start * k + p.dur - c.start * k : 0), o1 = ov(n, n ? e - n.start * k : 0); let f = c.ax ?? 0; if (i1 && (c.fin <= 0.0031 || f & 1)) { c.fin = i1; f |= 1; } else if (!i1 && f & 1) { c.fin = 0.003; f &= ~1; } if (o1 && (c.fout <= 0.0031 || f & 2)) { c.fout = o1; f |= 2; } else if (!o1 && f & 2) { c.fout = 0.003; f &= ~2; } if (f !== (c.ax ?? 0)) c.ax = f; }); }
export const blankClip = (o: Partial<Clip>): Clip => ({ id: uid(), kind: 'audio', name: 'Clip', start: 0, off: 0, dur: 0, gain: 0, fin: 0.003, fout: 0.003, rate: 1, rev: false, len: 4, loop: 0, notes: [], ...o });
export function newTrack(id: number, kind: Kind, name: string, color?: string): Track {
  const t: Track = { id, name, kind, color: color ?? COLORS[id % COLORS.length], vol: kind === 'drums' ? -3 : -6, pan: 0, mute: false, solo: false, arm: false, mon: 'off', ab: false, fx: [], sends: [], clips: [], autos: [] };
  if (kind === 'bus') t.vol = 0;
  if (kind === 'synth') t.synth = { patch: 0, p: [] };
  if (kind === 'drums') t.drums = { kit: 0, pp: Array.from({ length: 48 }, (_, i) => (i % 4 === 3 ? 100 : 0)) };
  if (kind === 'sampler') t.sampler = { sample: null, name: '', slices: [], p: [0, 60, 1, 40, 0, 0] };
  return t;
}
export function newProject(name: string): Project {
  const now = Date.now(), master = newTrack(0, 'bus', 'Master', '#22D3EE');
  return { v: 1, id: uid(), name, created: now, updated: now, bpm: 120, sig: 4, key: -1, loop: { on: false, a: 0, b: 16 }, punch: false, metro: false, countin: 4, tracks: [], master, markers: [], samples: {}, nextId: 1 };
}
export const clipLen = (c: Clip, bpm: number) => (c.kind === 'midi' ? c.len : (c.dur * bpm) / 60);
export const projectEnd = (p: Project) => Math.max(0, ...p.tracks.flatMap(t => t.clips.map(c => c.start + clipLen(c, p.bpm))));
/** Déroule les boucles d'un clip MIDI en notes absolues (en temps). */
export function flatNotes(c: Clip): { s: number; e: number; n: number; v: number; h?: 1 }[] {
  const out: { s: number; e: number; n: number; v: number; h?: 1 }[] = [], L = c.loop > 0 ? c.loop : c.len, off = c.off;
  for (let r = 0; r * L < c.len + off; r++) for (const n of c.notes) { if (c.loop > 0 && n.s >= L) continue; const s = r * L + n.s - off; if (s < -1e-6 || s >= c.len - 1e-6) continue; out.push({ s: c.start + s, e: c.start + Math.min(c.len, s + n.d), n: n.n, v: n.v, ...(n.h && { h: 1 as const }) }); if (c.loop <= 0 && r > 0) break; }
  return out;
}
type Abs = { s: number; e: number; n: number; v: number; h?: 1 };
/** Notes tenues au même moment, dans l'ordre où l'arpégiateur les joue sur `oct` octaves. */
export function arpOrder(ns: { n: number; v: number }[], a: Arp): { n: number; v: number }[] { const up = [...ns].sort((x, y) => x.n - y.n), L = (a.mode === 3 ? ns : up).flatMap(x => [x]), all = Array.from({ length: Math.max(1, a.oct) }, (_, o) => L.map(x => ({ ...x, n: x.n + 12 * o }))).flat().filter(x => x.n < 128); return a.mode === 1 ? all.reverse() : a.mode === 2 && all.length > 2 ? [...all, ...all.slice(1, -1).reverse()] : all; }
const rnd = (i: number) => { let x = Math.imul(i + 1, 0x9e3779b1) >>> 0; x = Math.imul(x ^ (x >>> 15), 0x85ebca6b) >>> 0; return ((x ^ (x >>> 13)) >>> 0) / 4294967296; };
/** Applique l'arpégiateur : la grille part du début de chaque groupe de notes tenues, le hasard est toujours le même d'une écoute à l'autre. */
export function arpeggiate(L: Abs[], a?: Arp): Abs[] {
  if (!a?.on || !L.length) return L; const E = [...L].sort((x, y) => x.s - y.s || x.n - y.n), out: Abs[] = [], R = Math.max(1 / 16, a.rate); let i = 0;
  while (i < E.length) { let end = E[i].e, j = i + 1; while (j < E.length && E[j].s < end - 1e-6) { end = Math.max(end, E[j].e); j++; } const G = E.slice(i, j), t0 = G[0].s, n = Math.ceil((end - t0) / R - 1e-6);
    for (let k = 0; k < n; k++) { const on = t0 + k * R, H = G.filter(x => x.s <= on + 1e-6 && x.e > on + 1e-6); if (!H.length) continue; const s = on + (k % 2 ? a.swing * R * 0.5 : 0), e = Math.min(end, s + Math.max(1 / 32, R * a.gate)); if (e <= s) continue; if (a.mode === 5) { for (const x of arpOrder(H, { ...a, mode: 0 })) out.push({ s, e, n: x.n, v: x.v }); continue; } const O = arpOrder(H, a), x = O[a.mode === 4 ? Math.floor(rnd(k + Math.round(t0 * 16)) * O.length) : k % O.length]; out.push({ s, e, n: x.n, v: x.v }); } i = j; }
  return out;
}
/** Toutes les notes d'une piste, en temps absolus, telles qu'elles sonnent. */
export const trackNotes = (t: Track): Abs[] => arpeggiate(t.clips.filter(c => c.kind === 'midi' && !c.mute).flatMap(flatNotes), t.kind === 'synth' || t.kind === 'sampler' ? t.arp : undefined);
export const usedSamples = (p: Project) => { const s = new Set<string>(); for (const t of p.tracks) { for (const c of t.clips) { if (c.sample) s.add(c.sample); if (c.src) s.add(c.src.sample); c.takes?.forEach(k => s.add(k.sample)); } if (t.sampler?.sample) s.add(t.sampler.sample); t.drums?.own?.forEach(o => o && s.add(o.id)); if (t.frozen) s.add(t.frozen.sample); } return s; };

/** Vérifie et complète un projet lu depuis un fichier : les champs absents ou faux prennent une valeur sûre. */
export function sanitize(x: any): Project {
  if (!x || typeof x !== 'object' || !Array.isArray(x.tracks)) throw new Error('Fichier de projet illisible');
  const num = (v: any, d: number, a = -1e9, b = 1e9) => (typeof v === 'number' && isFinite(v) ? Math.min(b, Math.max(a, v)) : d), str = (v: any, d: string) => (typeof v === 'string' ? v.slice(0, 200) : d);
  const base = newProject(str(x.name, 'Projet')), color = (c: any) => (/^#[0-9a-f]{6}$/i.test(c) ? c : COLORS[0]);
  const vref = (v: any): { v?: VstRef } => (v && /^[0-9A-F]{32}$/.test(v.cid) ? { v: { cid: v.cid, chemin: typeof v.chemin === 'string' ? v.chemin.slice(0, 1000) : '', nom: str(v.nom, 'Plugin'), editeur: str(v.editeur, ''), ...(typeof v.etat === 'string' && v.etat.length < 12e6 && /^[A-Za-z0-9+/]*={0,2}$/.test(v.etat) && { etat: v.etat }) } } : {});
  const fx = (f: any): FxInst => ({ ...(vref(f?.vst).v && { vst: vref(f.vst).v }), uid: str(f?.uid, uid()), id: str(f?.id, ''), on: f?.on !== false, mix: num(f?.mix, 100, 0, 100), sc: num(f?.sc, -1), p: Object.fromEntries(Object.entries(f?.p ?? {}).filter(e => typeof e[1] === 'number' && isFinite(e[1] as number))) as any });
  const clip = (c: any): Clip => ({ ...blankClip({}), ...Object.fromEntries(Object.entries(c ?? {}).filter(([k]) => ['src', 'takes', 'comp'].includes(k))), id: str(c.id, uid()), kind: c.kind === 'midi' ? 'midi' : 'audio', name: str(c.name, 'Clip'), start: num(c.start, 0, 0, 1e5), sample: typeof c.sample === 'string' ? c.sample : undefined, off: num(c.off, 0, 0), dur: num(c.dur, 0, 0, 36000), gain: num(c.gain, 0, -60, 24), fin: num(c.fin, 0.003, 0, 600), fout: num(c.fout, 0.003, 0, 600), rate: num(c.rate, 1, 0.05, 20), rev: !!c.rev, cin: num(c.cin, 0, -1, 1), cout: num(c.cout, 0, -1, 1), mute: !!c.mute, ax: Math.round(num(c.ax, 0, 0, 3)), len: num(c.len, 4, 0.01, 1e5), loop: num(c.loop, 0, 0, 1e5), notes: (Array.isArray(c.notes) ? c.notes : []).slice(0, 50000).map((n: any) => ({ s: num(n.s, 0, 0), d: num(n.d, 0.25, 0.001), n: Math.round(num(n.n, 60, 0, 127)), v: num(n.v, 0.8, 0, 1), ...(n.h && { h: 1 as const }) })) });
  const kinds = ['voice', 'guitar', 'bass', 'audio', 'synth', 'drums', 'sampler', 'bus'];
  const track = (t: any, id: number): Track => { const kind: Kind = kinds.includes(t?.kind) ? t.kind : 'audio', b = newTrack(id, kind, str(t?.name, 'Piste'), color(t?.color));
    return { ...b, vol: num(t?.vol, b.vol, -60, 12), pan: num(t?.pan, 0, -100, 100), mute: !!t?.mute, solo: !!t?.solo, mon: t?.mon === 'direct' || t?.mon === 'fx' ? t.mon : 'off', fx: (Array.isArray(t?.fx) ? t.fx : []).slice(0, 40).map(fx), pre: typeof t?.pre === 'string' ? str(t.pre, '') : undefined, sends: (Array.isArray(t?.sends) ? t.sends : []).map((s: any) => ({ bus: num(s.bus, -1), db: num(s.db, -12, -60, 12) })), clips: (Array.isArray(t?.clips) ? t.clips : []).map(clip),
      autos: (Array.isArray(t?.autos) ? t.autos : []).map((a: any) => ({ id: str(a.id, uid()), fx: typeof a.fx === 'string' ? a.fx : null, p: str(a.p, 'vol'), on: a.on !== false, pts: (Array.isArray(a.pts) ? a.pts : []).map((q: any) => ({ b: num(q.b, 0, 0), v: num(q.v, 0) })).sort((q: any, r: any) => q.b - r.b) })),
      arp: t?.arp && typeof t.arp === 'object' ? { on: !!t.arp.on, mode: Math.round(num(t.arp.mode, 0, 0, 5)), rate: num(t.arp.rate, 0.25, 1 / 16, 4), oct: Math.round(num(t.arp.oct, 1, 1, 4)), gate: num(t.arp.gate, 0.8, 0.05, 1), swing: num(t.arp.swing, 0, 0, 1) } : undefined,
      ...(kind === 'synth' && vref(t?.vsti).v && { vsti: vref(t.vsti).v }), synth: kind === 'synth' ? { patch: num(t.synth?.patch, 0, 0, 200), p: Array.isArray(t.synth?.p) ? t.synth.p.map((v: any) => num(v, 0)) : [] } : undefined, drums: kind === 'drums' ? { kit: num(t.drums?.kit, 0, 0, 50), pp: b.drums!.pp.map((d, i) => num(t.drums?.pp?.[i], d)), ...(Array.isArray(t.drums?.own) && { own: Array.from({ length: 12 }, (_, i) => { const o = t.drums.own[i]; return o && typeof o.id === 'string' ? { id: o.id, name: str(o.name, '') } : null; }) }) } : undefined,
      sampler: kind === 'sampler' ? { sample: typeof t.sampler?.sample === 'string' ? t.sampler.sample : null, name: str(t.sampler?.name, ''), slices: (Array.isArray(t.sampler?.slices) ? t.sampler.slices : []).map((s: any) => [num(s?.[0], 0, 0), num(s?.[1], 0, 0)]), p: b.sampler!.p.map((d, i) => num(t.sampler?.p?.[i], d)) } : undefined, frozen: t?.frozen && typeof t.frozen.sample === 'string' ? { sample: t.frozen.sample, start: num(t.frozen.start, 0, 0), dur: num(t.frozen.dur, 0, 0) } : null }; };
  let max = 0; const tracks = x.tracks.slice(0, 500).map((t: any, i: number) => { const id = Number.isInteger(t?.id) && t.id > 0 ? t.id : i + 1; max = Math.max(max, id); return track(t, id); });
  return { ...base, id: str(x.id, base.id), created: num(x.created, base.created, 0, 1e14), updated: num(x.updated, base.updated, 0, 1e14), bpm: num(x.bpm, 120, 20, 400), sig: num(x.sig, 4, 1, 16), key: num(x.key, -1, -1, 23), loop: { on: !!x.loop?.on, a: num(x.loop?.a, 0, 0), b: num(x.loop?.b, 16, 0) }, punch: !!x.punch, metro: !!x.metro, countin: num(x.countin, 4, 0, 16), tracks, master: { ...track({ ...x.master, kind: 'bus' }, 0), name: 'Master', clips: [] }, markers: (Array.isArray(x.markers) ? x.markers : []).map((m: any) => ({ id: str(m.id, uid()), b: num(m.b, 0, 0), name: str(m.name, '') })), samples: Object.fromEntries(Object.entries(x.samples ?? {}).map(([k, s]: any) => [k, { name: str(s?.name, k), sr: num(s?.sr, 48000), ch: num(s?.ch, 1), len: num(s?.len, 0) }])), nextId: max + 1, ...(typeof x.lyrics === 'string' && x.lyrics && { lyrics: x.lyrics.slice(0, 40000) }) };
}

// ── WAV ──
export function encodeWav(a: Pcm, bits: 16 | 24 | 32 = 24): Uint8Array {
  const n = a.ch[0]?.length ?? 0, c = a.ch.length, B = bits / 8, size = n * c * B, o = new Uint8Array(44 + size), d = new DataView(o.buffer), w = (p: number, s: string) => { for (let i = 0; i < s.length; i++) o[p + i] = s.charCodeAt(i); };
  w(0, 'RIFF'); d.setUint32(4, 36 + size, true); w(8, 'WAVEfmt '); d.setUint32(16, 16, true); d.setUint16(20, bits === 32 ? 3 : 1, true); d.setUint16(22, c, true); d.setUint32(24, a.sr, true); d.setUint32(28, a.sr * c * B, true); d.setUint16(32, c * B, true); d.setUint16(34, bits, true); w(36, 'data'); d.setUint32(40, size, true);
  let p = 44; for (let i = 0; i < n; i++) for (let k = 0; k < c; k++) { const x = a.ch[k][i]; if (bits === 32) d.setFloat32(p, x, true); else { const y = Math.max(-1, Math.min(1, x)); if (bits === 16) d.setInt16(p, Math.round(y * 32767), true); else { const v = Math.round(y * 8388607); o[p] = v & 255; o[p + 1] = (v >> 8) & 255; o[p + 2] = (v >> 16) & 255; } } p += B; }
  return o;
}
/** AIFF et AIFF-C non compressés, que les navigateurs ne savent pas lire. Renvoie null pour tout autre fichier. */
export function decodeAiff(b: Uint8Array): Pcm | null {
  const id = (p: number) => String.fromCharCode(...b.subarray(p, p + 4)); if (b.length < 54 || id(0) !== 'FORM' || !['AIFF', 'AIFC'].includes(id(8))) return null; const d = new DataView(b.buffer, b.byteOffset, b.length); let ch = 0, bits = 0, sr = 0, le = false, fl = false, at = 0, end = 0;
  for (let p = 12; p + 8 <= b.length; ) { const n = d.getUint32(p + 4), q = p + 8; if (id(p) === 'COMM') { ch = d.getInt16(q); bits = d.getInt16(q + 6); sr = d.getUint32(q + 10) * 2 ** ((d.getUint16(q + 8) & 0x7fff) - 16383 - 31); if (id(8) === 'AIFC') { const c = id(q + 18); le = c === 'sowt'; fl = c.toLowerCase() === 'fl32'; if (!le && !fl && !['NONE', 'twos', 'in24', 'in32'].includes(c)) throw new Error('AIFF compressé'); } } if (id(p) === 'SSND') { at = q + 8 + d.getUint32(q); end = Math.min(b.length, q + n); } p = q + n + (n & 1); }
  const B = Math.ceil(bits / 8), N = ch && B ? Math.floor((end - at) / (B * ch)) : 0; if (!at || !N || !(sr > 1000)) throw new Error('AIFF illisible'); const o = Array.from({ length: Math.min(2, ch) }, () => new Float32Array(N));
  for (let i = 0; i < N; i++) for (let c = 0; c < o.length; c++) { const p = at + (i * ch + c) * B; o[c][i] = fl ? d.getFloat32(p) : B === 1 ? d.getInt8(p) / 128 : B === 2 ? d.getInt16(p, le) / 32768 : B === 3 ? (le ? (d.getInt8(p + 2) << 16) | (b[p + 1] << 8) | b[p] : (d.getInt8(p) << 16) | (b[p + 1] << 8) | b[p + 2]) / 8388608 : d.getInt32(p, le) / 2147483648; } return { sr: Math.round(sr), ch: o };
}
export function decodeWav(b: Uint8Array): Pcm {
  const d = new DataView(b.buffer, b.byteOffset, b.byteLength), tag = (p: number) => String.fromCharCode(b[p], b[p + 1], b[p + 2], b[p + 3]); if (tag(0) !== 'RIFF' || tag(8) !== 'WAVE') throw new Error('WAV invalide');
  let p = 12, fmt = 1, c = 1, sr = 48000, bits = 16; while (p + 8 <= b.length) { const id = tag(p), n = d.getUint32(p + 4, true); p += 8; if (id === 'fmt ') { fmt = d.getUint16(p, true); c = d.getUint16(p + 2, true); sr = d.getUint32(p + 4, true); bits = d.getUint16(p + 14, true); if (fmt === 0xfffe) fmt = d.getUint16(p + 24, true); }
    else if (id === 'data') { const B = bits / 8, m = Math.floor(Math.min(n, b.length - p) / (B * c)), ch = Array.from({ length: c }, () => new Float32Array(m)); let q = p; for (let i = 0; i < m; i++) for (let k = 0; k < c; k++) { ch[k][i] = fmt === 3 ? d.getFloat32(q, true) : bits === 16 ? d.getInt16(q, true) / 32767 : bits === 24 ? (((b[q] | (b[q + 1] << 8) | (b[q + 2] << 16)) << 8) >> 8) / 8388607 : d.getInt32(q, true) / 2147483647; q += B; } return { sr, ch }; } p += n + (n & 1); }
  throw new Error('WAV sans données');
}

// ── .newlabs : archive ZIP (project.json + samples/*.wav en 32 bits flottants) ──
export function packProject(p: Project, get: (id: string) => Pcm | undefined): Uint8Array {
  const files: Record<string, [Uint8Array, { level: 0 | 6 }]> = { 'project.json': [strToU8(JSON.stringify(p)), { level: 6 }] };
  for (const id of usedSamples(p)) { const s = get(id); if (s) files[`samples/${id}.wav`] = [encodeWav(s, 32), { level: 0 }]; } return zipSync(files);
}
export function unpackProject(b: Uint8Array): { project: Project; samples: Record<string, Pcm> } {
  const z = unzipSync(b); if (!z['project.json']) throw new Error("Ce fichier n'est pas un projet NewLabs"); const project = sanitize(JSON.parse(strFromU8(z['project.json']))), samples: Record<string, Pcm> = {};
  for (const k in z) { const m = /^samples\/([\w-]+)\.wav$/.exec(k); if (m) samples[m[1]] = decodeWav(z[k]); } return { project, samples };
}

// ── MIDI ──
export function parseMidi(b: Uint8Array): { bpm: number; tracks: { name: string; drums: boolean; notes: Note[] }[] } {
  let p = 0; const u8 = () => b[p++], u16 = () => (u8() << 8) | u8(), u32 = () => u16() * 65536 + u16(), vl = () => { let v = 0, c; do { c = u8(); v = (v << 7) | (c & 127); } while (c & 128 && p < b.length); return v; };
  if (String.fromCharCode(...b.slice(0, 4)) !== 'MThd') throw new Error('Fichier MIDI invalide'); p = 8; const fmt = u16(), nt = u16(), div = u16(); if (div & 0x8000) throw new Error('MIDI SMPTE non pris en charge'); let bpm = 120, got = false; const out: { name: string; drums: boolean; notes: Note[] }[] = []; p = 8 + 6;
  for (let t = 0; t < nt && p + 8 <= b.length; t++) { p += 4; const n = u32(), end = Math.min(b.length, p + n); let tick = 0, st = 0, name = ''; const on = new Map<number, { s: number; v: number }[]>(), by = new Map<number, Note[]>();
    while (p < end) { tick += vl(); let s = b[p]; if (s & 128) { p++; if (s < 0xf0) st = s; } else s = st; if (s === 0xff) { const ty = u8(), l = vl(), q = p; p += l; if (ty === 0x51 && !got) { bpm = 60e6 / ((b[q] << 16) | (b[q + 1] << 8) | b[q + 2]); got = true; } if (ty === 3) name = new TextDecoder().decode(b.slice(q, q + l)); if (ty === 0x2f) break; } else if (s === 0xf0 || s === 0xf7) p += vl(); else { const c = s & 15, k = s & 0xf0, a = u8(), v = k === 0xc0 || k === 0xd0 ? 0 : u8(), key = c * 128 + a; if (k === 0x90 && v > 0) { if (!on.has(key)) on.set(key, []); on.get(key)!.push({ s: tick, v }); } else if (k === 0x80 || k === 0x90) { const o = on.get(key)?.shift(); if (o) { if (!by.has(c)) by.set(c, []); by.get(c)!.push({ s: o.s / div, d: Math.max(1 / 64, (tick - o.s) / div), n: a, v: o.v / 127 }); } } } } p = end;
    for (const [c, notes] of by) out.push({ name: name || `MIDI ${out.length + 1}`, drums: c === 9, notes: notes.sort((x, y) => x.s - y.s) }); } void fmt; return { bpm: Math.round(bpm * 100) / 100, tracks: out };
}
export function writeMidi(bpm: number, tracks: { name: string; drums: boolean; notes: { s: number; e: number; n: number; v: number }[] }[]): Uint8Array {
  const D = 480, o: number[] = [], s = (x: string) => [...new TextEncoder().encode(x)], u32 = (v: number) => [(v >>> 24) & 255, (v >> 16) & 255, (v >> 8) & 255, v & 255], vl = (v: number) => { const r = [v & 127]; while ((v >>= 7)) r.unshift((v & 127) | 128); return r; };
  const chunk = (d: number[]) => { o.push(...s('MTrk'), ...u32(d.length)); for (const x of d) o.push(x); }; o.push(...s('MThd'), 0, 0, 0, 6, 0, 1, 0, tracks.length + 1, D >> 8, D & 255); const us = Math.round(60e6 / bpm); chunk([0, 0xff, 0x51, 3, (us >> 16) & 255, (us >> 8) & 255, us & 255, 0, 0xff, 0x2f, 0]);
  tracks.forEach((t, i) => { const c = t.drums ? 9 : i % 15 >= 9 ? (i % 15) + 1 : i % 15, ev = t.notes.flatMap(n => [{ t: Math.round(n.s * D), on: 1, n }, { t: Math.max(Math.round(n.s * D) + 1, Math.round(n.e * D)), on: 0, n }]).sort((a, b) => a.t - b.t || a.on - b.on), d: number[] = [], nm = s(t.name); d.push(0, 0xff, 3, ...vl(nm.length), ...nm); let last = 0; for (const e of ev) { d.push(...vl(e.t - last), (e.on ? 0x90 : 0x80) | c, e.n.n, e.on ? Math.max(1, Math.round(e.n.v * 127)) : 0); last = e.t; } d.push(0, 0xff, 0x2f, 0); chunk(d); }); return new Uint8Array(o);
}
