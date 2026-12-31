// Lien entre la page du plugin et le plugin lui-même (packages/plugin/src/pont.rs) : du texte JSON dans les deux sens.
import { FX, fxDef, host } from '@newlabs/audio-engine'; import { newProject, newTrack, type FxInst, type Project } from '@newlabs/project-format'; import { produce } from 'immer'; import * as A from '../store.ts'; import { get, put, T } from '../store.ts';
/** Deux pistes suffisent aux cartes d'effets : la nôtre, et l'entrée sidechain du logiciel, proposée comme source. */
export const MOI = 2, COTE = 1, PLACES = 12;
export type Plug = { dosage: number; entree: number; sortie: number }; type Effet = { uid: string; id: string; on: boolean; mix: number; sc: number; p: Record<string, number> }; export type Etat = { fx: Effet[]; pre: string | null; passe: boolean } & Plug;
export const P0: Plug = { dosage: 100, entree: 0, sortie: 0 }; export const plug = (p: Project | null): Plug => (p as any)?.plug ?? P0;
export const dis = (m: object) => window.ipc?.postMessage(JSON.stringify(m));

const etat = (p: Project): Etat => { const t = A.tr(p, MOI)!; return { fx: t.fx.map(f => ({ uid: f.uid, id: f.id, on: f.on, mix: f.mix, sc: f.sc === COTE ? 1 : -1, p: f.p })), pre: t.pre ?? null, passe: t.ab, ...plug(p) }; };
const projet = (e: Etat): Project => { const p = newProject('NewLabs'), t = newTrack(MOI, 'voice', 'NewLabs'); p.id = 'plugin'; t.fx = e.fx.map(f => ({ ...f, sc: f.sc === 1 ? COTE : -1 }) as FxInst); if (e.pre) t.pre = e.pre; t.ab = e.passe; p.tracks = [newTrack(COTE, 'audio', T('Entrée sidechain', 'Sidechain input')), t]; p.nextId = 3; (p as any).plug = { dosage: e.dosage, entree: e.entree, sortie: e.sortie }; return p; };
/** Numéro public d'un réglage, le même que dans `rack.rs` : les 4 du plugin, puis 40 par place dans la chaîne. */
const num = (i: number, q: number) => 100 + i * 40 + q;
const valeurs = (e: Etat): Map<number, number> => { const m = new Map<number, number>([[0, +e.passe], [1, e.dosage], [2, e.entree], [3, e.sortie]]); e.fx.forEach((f, i) => { m.set(num(i, 0), +f.on); m.set(num(i, 1), f.mix); fxDef(f.id)!.ps.forEach((d, k) => m.set(num(i, k + 2), f.p[d.k] ?? d.def)); }); return m; };
const forme = (e: Etat) => e.fx.map(f => f.uid + f.id).join();

let vu: Etat | null = null, recu = false; const bouge = new Map<number, number>();
/** Chaque changement du projet virtuel arrive ici. On n'envoie que ce qui a bougé, pour ne pas gêner une automation qui joue à côté. */
export function envoie(p: Project) {
  if (recu || !vu) return; const e = etat(p);
  if (e.fx.length > PLACES) { setTimeout(() => { A.undo(); put({ future: [] }); A.toast(T(`Le plugin prend ${PLACES} effets au plus. Ajoute un deuxième NewLabs à la suite pour en mettre d’autres.`, `The plugin holds up to ${PLACES} effects. Add a second NewLabs after this one for more.`), true); }); return; }
  if (forme(e) !== forme(vu)) dis({ o: 'etat', e }); else { const a = valeurs(vu), r = [...valeurs(e)].filter(([n, v]) => a.get(n) !== v), sc = e.fx.map(f => f.sc); r.forEach(([n]) => bouge.set(n, performance.now())); if (r.length || e.pre !== vu.pre || sc.join() !== vu.fx.map(f => f.sc).join()) dis({ o: 'regle', r, pre: e.pre, sc }); } vu = e;
}
const montre = (p: Project, neuf: boolean) => { recu = true; put(neuf ? { project: p, past: [], future: [], track: MOI, focusFx: p.tracks[1].fx[0]?.uid ?? null } : { project: p }); host.apply(p); recu = false; vu = etat(p); };
/** Des réglages bougés par le logiciel. Celui que la souris tient garde la main. */
function automate(L: [number, number][]) { const p = get().project, n = performance.now(); if (!p) return; L = L.filter(([k]) => n - (bouge.get(k) ?? -1e9) > 500); if (!L.length) return;
  montre(produce(p, d => { const t = d.tracks[1], g = ((d as any).plug ??= { ...P0 }); for (const [k, v] of L) { if (k < 4) { if (k) g[['', 'dosage', 'entree', 'sortie'][k]] = v; else t.ab = v > 0.5; continue; } const f = t.fx[Math.floor((k - 100) / 40)], q = (k - 100) % 40; if (!f) continue; if (q === 0) f.on = v > 0.5; else if (q === 1) f.mix = v; else { const x = fxDef(f.id)?.ps[q - 2]; if (x) f.p[x.k] = v; } } }), false); }

/** Ces effets dessinent le spectre : il n'est demandé que pour eux. */
const SPECTRE = new Set(['eq_visual', ...FX.filter(d => ['eq', 'filter', 'dyn', 'comp', 'clean', 'dist'].includes(d.cat)).map(d => d.id)]); let calme = 0, presets: ((x: string | null) => void) | null = null, vuP = 0, ok: (() => void) | null = null, souci: ((m: string) => void) | null = null;
export let retard = 0;
window.nlRecoit = L => { for (const m of L) {
  if (m.t === 'etat') { host.srDehors = m.sr || 48000; montre(projet(m.e), true); }
  else if (m.t === 'presets') { vuP = m.d; presets?.(m.x ?? null); presets = null; } else if (m.t === 'presets_ok') { vuP = m.d; ok?.(); ok = souci = null; } else if (m.t === 'souci') { souci?.(m.m); ok = souci = null; }
  else if (m.t === 'm') { if (m.ca) oreille?.(seize(m.ca)); if (m.p) automate(m.p); const [a, b, c, d] = m.c, nv = Math.max(a, b, c, d); calme = nv > 1e-4 ? 0 : calme + 1; const live = m.j || calme < 12; retard = m.r; if (get().playing !== live) put({ playing: live }); if (get().project && Math.abs(get().project!.bpm - m.b) > 0.01) put({ project: { ...get().project!, bpm: m.b } });
    son.pk = Math.max(c, d); son.beat = m.k; son.bpm = m.b; son.joue = m.j; son.q = performance.now(); if (m.ba) for (let i = 0; i < 24; i++) son.ba[i] = m.ba[i] / 99;
    host.mesure({ b: m.k, roll: m.j ? 1 : 0, tracks: new Map([[MOI, [c, d]], [COTE, [a, b]]]), pa: m.s[0], pb: m.s[1], ...(m.sp && { sp: Float32Array.from(m.sp) }) }); }
} };
/** Le son vu par la mascotte : crête de sortie, 24 bandes de 0 à 1, position dans le morceau. `q` : heure de la mesure. */
export const son = { pk: 0, ba: new Float32Array(24), beat: 0, bpm: 120, joue: false, q: 0 }, veut = { ba: false };
/** Calibration : le son qui entre sur la piste, tel quel. Il arrive avec les mesures, trente fois par seconde. */
let oreille: ((x: Float32Array) => void) | null = null; export const capte = (cb: (x: Float32Array) => void) => { oreille = cb; return () => { if (oreille === cb) oreille = null; }; };
const seize = (s: string) => { const b = atob(s), o = new Float32Array(b.length >> 1); for (let i = 0; i < o.length; i++) { const v = b.charCodeAt(2 * i) | (b.charCodeAt(2 * i + 1) << 8); o[i] = (v > 32767 ? v - 65536 : v) / 32767; } return o; };
let tour = 0; export const tic = () => { if (document.hidden) return; const u = get().focusFx, f = get().project?.tracks[1]?.fx.find(x => x.uid === u); dis({ o: 'tic', uid: u, sp: !!f && SPECTRE.has(f.id), ...(veut.ba && { ba: true }), ...(oreille && { ca: true }) }); if (++tour % 90 === 0) void relisSiChange?.(); };
let relisSiChange: (() => void) | null = null; export const surveille = (f: () => void) => { relisSiChange = f; };
/** Le fichier des presets, partagé avec l'application. */
export const lit = () => new Promise<string | null>(r => { const t = setTimeout(() => { presets = null; r(null); }, 1200); presets = x => { clearTimeout(t); r(x); }; dis({ o: 'presets', d: vuP }); });
export const ecrit = (x: string) => new Promise<void>((r, j) => { ok = r; souci = m => { A.toast(T('Tes presets n’ont pas pu être enregistrés : ', 'Your presets could not be saved: ') + m, true); j(new Error(m)); }; dis({ o: 'presets_ecris', x }); });
declare global { interface Window { ipc?: { postMessage: (x: string) => void }; nlRecoit: (L: any[]) => void } }
