// Ce que l'application, le site et le plugin FL Studio ont en commun : presets, réglages prêts et effets des pistes.
// Un seul document, gardé dans un fichier de l'ordinateur et dans le compte. Chaque élément porte sa date : deux copies se réunissent sans rien perdre, la plus récente gagne.
import type { FxInst } from '@newlabs/project-format'; import type { FxSet } from './presets.ts'; import { lisProfil, type Profil } from './sibil.ts';
export type MienT = { name: string; fx: FxInst[]; t: number }; export type SetT = FxSet & { t: number };
/** Les effets d'une piste d'un projet récent, à reprendre dans le plugin. */
export type Piste = { id: string; projet: string; nom: string; kind: string; fx: FxInst[]; t: number };
export type Pref = { lang: 'fr' | 'en'; theme: 'dark' | 'light'; accent: string; t: number };
export type Commun = { v: 1; mine: MienT[]; sets: Record<string, SetT[]>; pistes: Piste[]; /** profils de voix du DeEsser sur mesure */ voix: Profil[]; /** ce qui a été supprimé, et quand */ ote: Record<string, number>; pref?: Pref };
export const vide = (): Commun => ({ v: 1, mine: [], sets: {}, pistes: [], voix: [], ote: {} });
const MAX = { mine: 500, sets: 200, pistes: 60, voix: 24, ote: 2000, fx: 40 };

const txt = (x: any, n = 200): string => (typeof x === 'string' ? x.slice(0, n) : ''), num = (x: any, d = 0) => (typeof x === 'number' && isFinite(x) ? x : d), L = (x: any): any[] => (Array.isArray(x) ? x : []);
const regl = (p: any) => Object.fromEntries(Object.entries(p && typeof p === 'object' ? p : {}).filter(([k, v]) => k.length < 24 && typeof v === 'number' && isFinite(v)).slice(0, 64)) as Record<string, number>;
const effet = (f: any): FxInst | null => (f && txt(f.id) ? ({ uid: txt(f.uid, 60) || 'x', id: txt(f.id, 40), on: f.on !== false, mix: num(f.mix, 100), sc: -1, p: regl(f.p), ...(f.vst && typeof f.vst === 'object' ? { vst: f.vst } : {}) } as FxInst) : null);
const chaine = (x: any) => L(x).slice(0, MAX.fx).map(effet).filter((f): f is FxInst => !!f);
/** Lit un document venu d'ailleurs. Rien d'illisible ne passe ; `null` si ce n'en est pas un. */
export function lis(x: string | null | undefined): Commun | null {
  let d: any; try { d = JSON.parse(x || ''); } catch { return null; } if (!d || d.v !== 1) return null;
  const sets: Record<string, SetT[]> = {}; for (const [k, l] of Object.entries(d.sets ?? {}).slice(0, 400)) { const r = L(l).slice(0, MAX.sets).filter(s => s && txt(s.name)).map(s => ({ name: txt(s.name), en: txt(s.en) || txt(s.name), mix: num(s.mix, 100), p: regl(s.p), t: num(s.t, 1) })); if (r.length && k.length < 40) sets[k] = r; }
  return { v: 1, mine: L(d.mine).slice(0, MAX.mine).filter(m => m && txt(m.name)).map(m => ({ name: txt(m.name), fx: chaine(m.fx), t: num(m.t, 1) })), sets,
    pistes: L(d.pistes).slice(0, MAX.pistes).filter(p => p && txt(p.id)).map(p => ({ id: txt(p.id), projet: txt(p.projet), nom: txt(p.nom), kind: txt(p.kind, 20), fx: chaine(p.fx), t: num(p.t, 1) })), voix: L(d.voix).slice(0, MAX.voix).map(lisProfil).filter((p): p is Profil => !!p),
    ote: Object.fromEntries(Object.entries(d.ote ?? {}).filter(([k, v]) => k.length < 300 && num(v) > 0).slice(0, MAX.ote)) as Record<string, number>, ...(d.pref && num(d.pref.t) ? { pref: { lang: d.pref.lang === 'en' ? 'en' : 'fr', theme: d.pref.theme === 'light' ? 'light' : 'dark', accent: txt(d.pref.accent, 20), t: d.pref.t } } : {}) };
}
const kV = (id: number) => 'v:' + id, kM = (n: string) => 'm:' + n, kS = (id: string, n: string) => `s:${id}/${n}`;
/** Garde le plus récent de chaque nom, sauf s'il a été supprimé après. L'ordre d'ajout reste. */
const joint = <X extends { t: number }>(a: X[], b: X[], cle: (x: X) => string, ote: Record<string, number>) => { const m = new Map<string, X>(); for (const x of [...a, ...b]) { const k = cle(x), o = m.get(k); if (!o || x.t > o.t) m.set(k, x); } return [...m.entries()].filter(([k, x]) => !(ote[k] >= x.t)).map(x => x[1]); };
export function fusion(a: Commun, b: Commun): Commun {
  const ote: Record<string, number> = { ...a.ote }; for (const [k, t] of Object.entries(b.ote)) ote[k] = Math.max(ote[k] ?? 0, t); const o = Object.fromEntries(Object.entries(ote).sort((x, y) => y[1] - x[1]).slice(0, MAX.ote));
  const mine = joint(a.mine, b.mine, x => kM(x.name), o).slice(-MAX.mine), sets: Record<string, SetT[]> = {}; for (const id of new Set([...Object.keys(a.sets), ...Object.keys(b.sets)])) { const l = joint(a.sets[id] ?? [], b.sets[id] ?? [], x => kS(id, x.name), o); if (l.length) sets[id] = l.slice(-MAX.sets); }
  const pref = !a.pref || (b.pref && b.pref.t > a.pref.t) ? b.pref : a.pref; return { v: 1, mine, sets, pistes: joint(a.pistes, b.pistes, x => 'p:' + x.id, o).sort((x, y) => y.t - x.t).slice(0, MAX.pistes), voix: joint(a.voix, b.voix, x => kV(x.id), o).slice(-MAX.voix), ote: o, ...(pref ? { pref } : {}) };
}
const sansT = (x: any) => { const { t: _, ...r } = x; return JSON.stringify(r); };
/** Compare ce que l'utilisateur a maintenant à ce qui était connu : ce qui est neuf ou changé prend la date, ce qui a disparu est noté supprimé. Renvoie le même document si rien n'a bougé. */
export function releve(d: Commun, mine: { name: string; fx: FxInst[]; t?: number }[], sets: Record<string, (FxSet & { t?: number })[]>, t: number, voix: Profil[] = d.voix): Commun {
  const ote = { ...d.ote }; let bouge = false; mine = mine.map(m => ({ name: m.name, fx: chaine(m.fx) })); sets = Object.fromEntries(Object.entries(sets).map(([k, l]) => [k, l.map(s => ({ name: s.name, en: s.en || s.name, mix: s.mix, p: regl(s.p) }))])); const suit = <X extends { name: string }>(avant: (X & { t: number })[], apres: X[], cle: (n: string) => string) => { const m = new Map(avant.map(x => [x.name, x])), r = apres.map(x => { const o = m.get(x.name); m.delete(x.name); if (o && sansT(o) === sansT(x)) return o; bouge = true; delete ote[cle(x.name)]; return { ...x, t }; }); for (const n of m.keys()) { ote[cle(n)] = t; bouge = true; } return r; };
  const m2 = suit(d.mine, mine as any, kM), s2: Record<string, SetT[]> = {}; for (const id of new Set([...Object.keys(d.sets), ...Object.keys(sets)])) { const l = suit(d.sets[id] ?? [], (sets[id] ?? []) as any, n => kS(id, n)) as SetT[]; if (l.length) s2[id] = l; }
  /* un profil porte déjà sa date : celle de sa mesure ou de son dernier nom */ if (voix !== d.voix) { const ici = new Set(voix.map(v => v.id)); for (const v of d.voix) if (!ici.has(v.id)) { ote[kV(v.id)] = t; bouge = true; } for (const v of voix) { const o = d.voix.find(x => x.id === v.id); if (!o || o.t !== v.t) { delete ote[kV(v.id)]; bouge = true; } } } return bouge ? { ...d, mine: m2 as MienT[], sets: s2, voix, ote } : d;
}
/** Note les effets des pistes d'un projet qu'on vient d'enregistrer. */
export function notePistes(d: Commun, p: { id: string; name: string; tracks: { id: number; name: string; kind: string; fx: FxInst[] }[]; master: { fx: FxInst[] } }, master: string, t: number): Commun {
  const la = [...p.tracks, { id: 0, name: master, kind: 'bus', fx: p.master.fx }].map(x => ({ id: `${p.id}/${x.id}`, projet: p.name.slice(0, 200), nom: x.name.slice(0, 200), kind: x.kind, fx: chaine(x.fx.filter(f => f.id !== 'vst3')) })), m = new Map(d.pistes.map(x => [x.id, x])), ote = { ...d.ote }; let bouge = false;
  for (const x of la) { const o = m.get(x.id); if (!x.fx.length) { if (o) { m.delete(x.id); ote['p:' + x.id] = t; bouge = true; } continue; } if (o && sansT(o) === JSON.stringify(x)) continue; m.set(x.id, { ...x, t }); delete ote['p:' + x.id]; bouge = true; } for (const k of [...m.keys()]) if (k.startsWith(p.id + '/') && !la.some(x => x.id === k)) { m.delete(k); ote['p:' + k] = t; bouge = true; }
  return bouge ? { ...d, ote, pistes: [...m.values()].sort((a, b) => b.t - a.t).slice(0, MAX.pistes) } : d;
}
