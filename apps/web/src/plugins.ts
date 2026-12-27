// Plugins VST3 de l'ordinateur (application Windows). Le projet garde pour chacun de quoi le retrouver et son état ; ce module ouvre, relie et referme les plugins au fil du projet.
import { create } from 'zustand'; import { host, natDispo } from '@newlabs/audio-engine'; import { uid, type Project, type VstRef } from '@newlabs/project-format'; import * as A from './store.ts'; import { get, T, useS } from './store.ts';
export type Fiche = { cid: string; chemin: string; nom: string; editeur: string; version: string; genre: string; instrument: boolean }; export type Reglage = { id: number; nom: string; unite: string; v: number; def: number; pas: number; texte: string };
type Ouvert = { num: number; sr: number; cid: string; charge: boolean; err: string; fenetre: boolean; /** change quand un réglage a bougé dans la fenêtre du plugin */ maj: number };
type Liste = { plugins: Fiche[]; refus: { chemin: string; erreur: string }[]; dossiers: { chemin: string; ajoute: boolean; la: boolean }[] };
export const useV = create<Liste & { lu: boolean; cherche: boolean; av: [number, number]; o: Record<string, Ouvert> }>(() => ({ plugins: [], refus: [], dossiers: [], lu: false, cherche: false, av: [0, 0], o: {} }));
const V = useV.getState, inv = <R,>(c: string, a?: any): Promise<R> => (window as any).__TAURI__.core.invoke(c, a), dit = (e: any) => String(e?.message ?? e), b64 = (b: ArrayBuffer) => { const u = new Uint8Array(b); let s = ''; for (let i = 0; i < u.length; i += 0x8000) s += String.fromCharCode(...u.subarray(i, i + 0x8000)); return btoa(s); };

// ── Liste ──
export async function liste(cherche = false, tout = false) {
  if (!natDispo() || V().cherche) return; if (cherche) useV.setState({ cherche: true, av: [0, 0] }); const t = cherche ? setInterval(() => void inv<[number, number]>('vst_avance').then(av => useV.setState({ av })).catch(() => {}), 250) : 0;
  try { const l = await inv<Liste>('vst_liste', { cherche, tout }); useV.setState({ ...l, plugins: /* notre propre plugin est fait pour les autres logiciels : ici, tout est déjà là */ l.plugins.filter(p => !(p.nom === 'NewLabs' && p.editeur === 'NewLabs')).sort((a, b) => a.nom.localeCompare(b.nom)), lu: true }); } catch (e) { A.toast(dit(e), true); } finally { clearInterval(t); useV.setState({ cherche: false }); }
}
export async function dossier(retire?: string) { try { useV.setState(await inv<Liste>('vst_dossier', { retire: retire ?? null })); if (!retire) await liste(true); } catch (e) { A.toast(dit(e), true); } }

// ── Plugins du projet ──
/** Clé d'un plugin : l'identifiant de l'effet, ou « i » et le numéro de la piste pour un instrument. */
export const refs = (p: Project | null) => { const m = new Map<string, VstRef>(); if (p) for (const t of [...p.tracks, p.master]) { for (const f of t.fx) if (f.id === 'vst3' && f.vst) m.set(f.uid, f.vst); if (t.vsti && t.synth) m.set('i' + t.id, t.vsti); } return m; };
const pose = (k: string, x: Partial<Ouvert> | null) => { const o = { ...V().o }; if (x) o[k] = { ...(o[k] ?? { num: 0, sr: 0, cid: '', charge: false, err: '', fenetre: false, maj: 0 }), ...x }; else delete o[k]; useV.setState({ o }); }, libere = (n: number) => { if (n) void inv('vst_libere', { num: n }).catch(() => {}); };
let projet = '', file: Promise<void> = Promise.resolve(), prevu = false; const partis = new Map<string, number>();
const accorde = () => { if (prevu) return; prevu = true; queueMicrotask(() => { prevu = false; file = file.then(tour).catch(() => {}); }); };
async function tour() {
  const p = get().project; if ((p?.id ?? '') !== projet) { projet = p?.id ?? ''; for (const [k, o] of Object.entries(V().o)) { pose(k, null); libere(o.num); } partis.clear(); } if (host.mode !== 'natif') return; const R = refs(p), sr = host.sr;
  // Un plugin retiré attend un peu avant d'être fermé : annuler le retrait le retrouve tel quel.
  for (const [k, o] of Object.entries(V().o)) if (!R.has(k)) { const t = partis.get(k); if (!t) { partis.set(k, performance.now()); setTimeout(accorde, 20000); } else if (performance.now() - t > 19000) { partis.delete(k); pose(k, null); libere(o.num); } } else partis.delete(k);
  for (const [k, r] of R) { const o = V().o[k]; if (o && o.cid === r.cid && (o.err || o.sr === sr)) continue; pose(k, { cid: r.cid, charge: true, err: '', sr: 0 }); host.plugins(); if (o) libere(o.num);
    try { const x = await inv<{ num: number; latence: number; fenetre: boolean }>('vst_charge', { cid: r.cid, chemin: r.chemin, sr, horsLigne: false, etat: r.etat ?? null }); if ((get().project?.id ?? '') !== projet || !refs(get().project).has(k)) { pose(k, null); libere(x.num); continue; } pose(k, { num: x.num, sr, charge: false, fenetre: x.fenetre }); } catch (e) { pose(k, { num: 0, sr, charge: false, err: dit(e) }); } host.plugins(); }
}
/** Relit l'état des plugins qui ont bougé et le range dans le projet, sans toucher à l'historique. */
export async function range() {
  const o = V().o; if (!Object.values(o).some(x => x.num)) return; const L = await inv<number[]>('vst_changes'); if (!L.length) return; const E = new Map<string, string>(); for (const n of L) { const k = Object.keys(o).find(k => o[k].num === n); if (k) E.set(k, b64(await inv<ArrayBuffer>('vst_etat', { num: n }))); } if (!E.size) return;
  const R = refs(get().project); if ([...E].some(([k, v]) => R.has(k) && R.get(k)!.etat !== v)) A.tweak(p => { for (const [k, r] of refs(p)) if (E.has(k)) r.etat = E.get(k)!; }); for (const k of E.keys()) if (V().o[k]) pose(k, { maj: V().o[k].maj + 1 });
}
export const reglages = (n: number) => inv<Reglage[]>('vst_reglages', { num: n }), regle = (n: number, id: number, v: number) => inv<string>('vst_regle', { num: n, id, v });
export async function fenetre(k: string, titre: string) { try { await inv('vst_fenetre', { num: V().o[k]?.num ?? 0, titre }); } catch (e) { A.toast(dit(e), true); } }
const ref = (f: Fiche): VstRef => ({ cid: f.cid, chemin: f.chemin, nom: f.nom, editeur: f.editeur });
/** Un plugin ne peut sonner que dans le moteur natif : on y passe au premier ajout. */
async function moteur() { if (get().set.moteur === 'web') { A.toast(T('Moteur audio « Rapide » activé : les plugins en ont besoin.', '“Fast” audio engine enabled: plugins need it.')); await A.changeSon({ moteur: 'partage' }); } }
export async function ajoute(f: Fiche, tid = get().track) { const u = uid(); A.editT(tid, t => { t.fx.push({ uid: u, id: 'vst3', on: true, mix: 100, sc: -1, p: {}, vst: ref(f) }); }); A.put({ focusFx: u }); await moteur(); }
export async function joue(f: Fiche, tid?: number) { if (tid === undefined) A.addTrack('synth', t => { t.name = f.nom; t.vsti = ref(f); }); else A.editT(tid, t => { t.vsti = ref(f); }); await moteur(); }

export function initPlugins() {
  if (!natDispo()) return; void liste();
  host.vst = k => { const o = V().o[k]; return o && !o.charge && !o.err && o.sr === host.sr ? o.num : 0; }; host.onPret = accorde; useS.subscribe((s, w) => { if (s.project !== w.project || s.son !== w.son) accorde(); });
  host.vstCopie = async (p, sr) => { await range().catch(() => {}); const m = new Map<string, number>(), rates: string[] = [], q = get().project, R = refs(p), vifs = q?.id === p.id ? refs(q) : R; for (const [k, r] of R) try { m.set(k, (await inv<{ num: number }>('vst_charge', { cid: r.cid, chemin: r.chemin, sr, horsLigne: true, etat: vifs.get(k)?.etat ?? r.etat ?? null })).num); } catch { rates.push(r.nom); } if (rates.length) A.toast(T('Absent du rendu, faute de plugin sur cet ordinateur : ', 'Missing from the render, plugin not on this computer: ') + rates.join(', '), true); return { num: k => m.get(k) ?? 0, fin: () => { for (const n of m.values()) libere(n); } }; };
  setInterval(() => void range().catch(() => {}), 700);
}
