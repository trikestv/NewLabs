// Sélection de plusieurs pistes ou de plusieurs clips, et actions faites d'un coup sur tout ce qui est choisi (une seule étape d'annulation).
import { autoCross, clipLen, isAudio, uid, type Clip, type Project, type Track } from '@newlabs/project-format'; import * as A from './store.ts'; import { get, put, T, type State } from './store.ts';

// ── Pistes ── `track` reste la piste active (celle du panneau) ; `picks` contient toutes les pistes choisies quand il y en a plusieurs.
const many = (s: State) => s.picks.length > 1 && s.picks.includes(s.track);
export const isPicked = (s: State, id: number) => s.track === id || (id !== 0 && many(s) && s.picks.includes(id));
/** Pistes choisies, dans l'ordre de l'écran. */
export const picked = (s = get()): number[] => (many(s) ? s.project!.tracks.filter(t => s.picks.includes(t.id)).map(t => t.id) : s.track && A.tr(s.project!, s.track) ? [s.track] : []);
export const nPicked = (s: State) => (s.project && many(s) ? s.project.tracks.filter(t => s.picks.includes(t.id)).length : 1);
/** `ids` si la piste touchée fait partie d'une sélection multiple, sinon elle seule. */
export const withPicked = (id: number) => { const s = get(); return many(s) && s.picks.includes(id) ? picked(s) : [id]; };
export type How = 'only' | 'toggle' | 'range';
export const howOf = (e: { ctrlKey: boolean; metaKey: boolean; shiftKey: boolean }): How => (e.shiftKey ? 'range' : e.ctrlKey || e.metaKey || get().multi ? 'toggle' : 'only');
export function pickTrack(id: number, how: How) {
  const s = get(), base = { clip: null, clips: [], focusFx: null }; if (how === 'only' || !s.project) return put({ track: id, picks: [], ...base });
  let a = picked(s); if (how === 'range') { const L = s.project.tracks.map(t => t.id), i = L.indexOf(s.track), j = L.indexOf(id); return put({ picks: i < 0 ? [id] : L.slice(Math.min(i, j), Math.max(i, j) + 1), track: i < 0 ? id : s.track, ...base }); }
  if (a.includes(id)) { if (a.length < 2) return put({ multi: !s.multi }); a = a.filter(x => x !== id); put({ picks: a, track: s.track === id ? a.at(-1)! : s.track, ...base }); } else put({ picks: [...a, id], track: id, ...base });
}
export const pickAllTracks = () => { const L = get().project!.tracks.map(t => t.id); if (L.length) put({ picks: L, track: L.includes(get().track) ? get().track : L[0], clip: null, clips: [] }); };
/** Revient à une seule piste, sans clip choisi. */
export const unpick = () => put({ picks: [], clips: [], clip: null, multi: false });
export const hasMany = (s: State) => s.multi || many(s) || manyC(s);

const all = (ids: number[], f: (t: Track, p: Project) => void) => (p: Project) => { for (const id of ids) { const t = A.tr(p, id); if (t) f(t, p); } };
export const setMute = (ids: number[], v: boolean) => A.tweak(all(ids, t => { t.mute = v; })), setSolo = (ids: number[], v: boolean) => A.tweak(all(ids, t => { if (t.kind !== 'bus') t.solo = v; })), setColor = (ids: number[], c: string) => A.edit(all(ids, t => { t.color = c; }));
/** Volume ou panoramique : les autres pistes choisies bougent d'autant, les écarts entre elles sont gardés même après être passées par une butée. */
let grp: { k: string; t: number; v: Map<number, number> } | null = null; const LIM = { vol: [-60, 6], pan: [-100, 100] };
export function level(id: number, k: 'vol' | 'pan', v: number) {
  if (k === 'pan' && Math.abs(v) < 3) v = 0; const ids = withPicked(id), key = k + id + ids.join(), now = performance.now(), p = get().project!; if (ids.length < 2) return A.editT(id, t => { t[k] = v; }, k);
  if (!grp || grp.k !== key || now - grp.t > 900) grp = { k: key, t: now, v: new Map(ids.map(i => [i, A.tr(p, i)![k]])) }; grp.t = now; const d = v - grp.v.get(id)!, [lo, hi] = LIM[k];
  A.edit(all(ids, t => { t[k] = Math.max(lo, Math.min(hi, grp!.v.get(t.id)! + d)); }), 'grp' + key);
}
/** Monte (-1) ou descend (1) le bloc choisi d'une place. */
export const moveTracks = (ids: number[], d: -1 | 1) => A.edit(p => { const L = p.tracks, S = new Set(ids), go = (i: number) => { if (S.has(L[i].id) && L[i + d] && !S.has(L[i + d].id)) [L[i], L[i + d]] = [L[i + d], L[i]]; }; if (d < 0) for (let i = 1; i < L.length; i++) go(i); else for (let i = L.length - 2; i >= 0; i--) go(i); });
export const canMove = (p: Project, ids: number[], d: -1 | 1) => { const i = p.tracks.map((t, k) => (ids.includes(t.id) ? k : -1)).filter(k => k >= 0); return i.length > 0 && !(d < 0 ? i.every((k, n) => k === n) : i.every((k, n) => k === p.tracks.length - i.length + n)); };

// ── Clips ── même principe : `clip` est le clip de l'éditeur, `clips` toute la sélection.
const manyC = (s: State) => s.clips.length > 1 && !!s.clip && s.clips.includes(s.clip);
export const isClip = (s: State, id: string) => s.clip === id || (manyC(s) && s.clips.includes(id));
export const clipsOf = (s = get()): string[] => (manyC(s) ? s.project!.tracks.flatMap(t => t.clips).filter(c => s.clips.includes(c.id)).map(c => c.id) : s.clip ? [s.clip] : []);
export const nClips = (s: State) => (s.project && manyC(s) ? s.project.tracks.reduce((n, t) => n + t.clips.filter(c => s.clips.includes(c.id)).length, 0) : 1);
export const home = (id: string) => get().project!.tracks.find(t => t.clips.some(c => c.id === id))?.id ?? 0;
export function pickClip(id: string, tid: number, toggle: boolean) {
  const s = get(); if (!toggle) return put({ clip: id, clips: [], track: tid, picks: [] }); const a = clipsOf(s); if (!a.includes(id)) return put({ clips: [...a, id], clip: id, track: tid, picks: [] });
  const r = a.filter(x => x !== id), n = r.at(-1); put({ clips: r, clip: n ?? null, track: n ? home(n) : tid, picks: [] });
}
export const pickClips = (ids: string[]) => { const c = ids[0]; put(c ? { clips: ids, clip: c, track: home(c), picks: [] } : { clips: [], clip: null }); };
export const pickAllClips = () => { const L = get().project!.tracks.flatMap(t => t.clips.map(c => c.id)); if (L.length) pickClips(L); else pickAllTracks(); };

const each = (p: Project, ids: string[], f: (c: Clip, t: Track) => void) => { for (const t of p.tracks) for (const c of [...t.clips]) if (ids.includes(c.id)) f(c, t); };
export const editClips = (ids: string[], f: (c: Clip, t: Track, p: Project) => void, merge = '') => A.edit(p => each(p, ids, (c, t) => f(c, t, p)), merge);
export const removeClips = (ids: string[]) => { A.edit(p => { for (const t of p.tracks) if (t.clips.some(c => ids.includes(c.id))) t.clips = t.clips.filter(c => !ids.includes(c.id)); }); put({ clip: null, clips: [] }); };
export function duplicateClips(ids: string[]) {
  if (ids.length < 2) return ids[0] && A.duplicateClip(ids[0]); const n: string[] = [];
  A.edit(p => { let a = Infinity, b = 0; each(p, ids, c => { a = Math.min(a, c.start); b = Math.max(b, c.start + clipLen(c, p.bpm)); }); const L = Math.ceil((b - a) / p.sig - 1e-6) * p.sig; each(p, ids, (c, t) => { const k = { ...JSON.parse(JSON.stringify(c)), id: uid(), start: c.start + L }; n.push(k.id); t.clips.push(k); }); }); pickClips(n);
}
/** Coupe là où est la tête de lecture : les clips choisis, sinon ceux des pistes choisies ou de la piste courante, sinon le seul clip qui passe dessous. */
export function splitAt(at: number) {
  const s = get(), p = s.project!, sous = (L: Clip[]) => L.filter(c => at > c.start + 0.01 && at < c.start + clipLen(c, p.bpm) - 0.01), I = clipsOf(s), P = picked(s), tous = sous(p.tracks.flatMap(t => t.clips));
  let L = tous.filter(c => I.includes(c.id)); if (!L.length) L = sous(p.tracks.filter(t => P.includes(t.id)).flatMap(t => t.clips)); if (!L.length && tous.length === 1) L = tous;
  if (!L.length) return A.toast(tous.length ? T('Plusieurs pistes ont un clip sous la barre. Clique sur celle à couper, puis appuie sur S.', 'Several tracks have a clip under the playhead. Click the one to split, then press S.') : T('Aucun clip sous la barre de lecture.', 'No clip under the playhead.'));
  const k = '!sp' + Date.now(); for (const c of L) A.splitClip(c.id, at, k);
}
/** Décale tous les clips choisis de `d` temps par rapport à leur position de départ. */
export function shiftClips(from: Map<string, number>, d: number, merge: string) { d = Math.max(d, -Math.min(...from.values())); A.edit(p => { const hit = new Set<Track>(); each(p, [...from.keys()], (c, t) => { c.start = from.get(c.id)! + d; if (c.kind === 'audio') hit.add(t); }); for (const t of hit) if (isAudio(t.kind)) autoCross(t, p.bpm); }, merge); }
/** Passe les clips choisis sur la piste d'au-dessus (-1) ou d'en dessous (1). Une piste où ils n'iraient pas (des notes pour une voix, un bus) est sautée ; à plusieurs, tous bougent ou aucun. */
export function clipsPiste(ids: string[], d: -1 | 1) {
  const s = get(), p = s.project!, but = new Map<string, number>(); if (!ids.length || s.recording) return;
  p.tracks.forEach((t, i) => { for (const c of t.clips) if (ids.includes(c.id)) { let j = i + d; while (p.tracks[j] && (p.tracks[j].kind === 'bus' || isAudio(p.tracks[j].kind) !== (c.kind === 'audio'))) j += d; if (p.tracks[j]) but.set(c.id, p.tracks[j].id); } });
  if (but.size < ids.length) return A.toast(d < 0 ? T('Aucune piste au-dessus ne peut recevoir ce clip.', 'No track above can take this clip.') : T('Aucune piste en dessous ne peut recevoir ce clip.', 'No track below can take this clip.'));
  A.edit(q => { const vus = new Set<Track>(), L = q.tracks.flatMap(t => t.clips.filter(c => but.has(c.id)).map(c => ({ c, t }))); for (const { c, t } of L) { t.clips = t.clips.filter(x => x.id !== c.id); A.tr(q, but.get(c.id)!)!.clips.push(c); vus.add(t); vus.add(A.tr(q, but.get(c.id)!)!); } for (const t of vus) if (isAudio(t.kind)) autoCross(t, q.bpm); });
  const to = but.get(s.clip!); if (to) { put({ track: to }); requestAnimationFrame(() => document.querySelector(`.clip[data-cid="${CSS.escape(s.clip!)}"]`)?.scrollIntoView({ block: 'nearest', inline: 'nearest' })); }
}
let board: { c: Clip; tid: number; d: number }[] = [];
export const hasCopy = () => board.length > 0;
export function copyClips() { const s = get(), ids = clipsOf(s), L = s.project!.tracks.flatMap(t => t.clips.filter(c => ids.includes(c.id)).map(c => ({ c, tid: t.id, d: c.start }))); if (!L.length) return; const a = Math.min(...L.map(x => x.d)); board = L.map(x => ({ ...x, d: x.d - a })); A.toast(L.length > 1 ? T(`${L.length} clips copiés.`, `${L.length} clips copied.`) : T('Clip copié.', 'Clip copied.')); }
export function cutClips() { const n = clipsOf(); copyClips(); if (n.length) removeClips(n); }
/** Un seul clip va sur la piste active ; plusieurs retournent chacun sur leur piste, avec les mêmes écarts. */
export function pasteClips(at: number) {
  if (!board.length) return; const s = get(), p = s.project!, fits = (c: Clip, t?: Track) => !!t && (!c.sample || !!p.samples[c.sample]) && t.id !== 0 && t.kind !== 'bus' && (c.kind === 'midi') !== isAudio(t.kind), t0 = A.curT(), one = board.length === 1, b0 = s.playing ? A.snapB(at) : Math.max(0, at), n: string[] = [];
  const go = board.map(b => ({ ...b, to: one ? t0 : A.tr(p, b.tid) })).filter(b => fits(b.c, b.to)); if (!go.length) return A.toast(T('Ce clip ne va pas sur ce type de piste.', 'This clip does not fit this kind of track.'), true);
  A.edit(q => { for (const b of go) { const k = { ...JSON.parse(JSON.stringify(b.c)), id: uid(), start: b0 + b.d }; n.push(k.id); A.tr(q, b.to!.id)!.clips.push(k); } }); if (n.length > 1) pickClips(n); else put({ clip: n[0], clips: [] });
}
