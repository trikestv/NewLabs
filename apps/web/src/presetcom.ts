// Presets d'effets de la communauté : les lire, les partager, les garder. La fenêtre de partage est dans `PresetPart.tsx`.
import { create } from 'zustand'; import type { FxInst } from '@newlabs/project-format';
import * as A from './store.ts'; import { get, put, T } from './store.ts'; import { api, compteRequis, useN, type Pub } from './net.ts'; import { ecrisPresets, lisPresets } from './echange.ts'; import { PRESETS } from './presets.ts';
export type PresetC = { id: number; /** son nom dans une piste : « @12 Ma voix » */ cle: string; title: string; about: string; tag: string; by: Pub; gets: number; stars: number | null; mine: boolean; created: number; fx: FxInst[] };
type S = { L: PresetC[]; st: 'non' | 'cherche' | 'ok' | 'panne' }; export const useCP = create<S>(() => ({ L: [], st: 'non' }));

/** Un preset reçu : seuls les effets connus passent, avec des réglages dans leurs limites. Rien de lisible : il n'est pas montré. */
export const lisC = (o: any): PresetC | null => { if (!Array.isArray(o?.fx)) return null; try { const [m] = lisPresets(JSON.stringify({ newlabs: 'presets', v: 1, presets: [{ name: o.title, fx: o.fx }] }), 'Preset'); if (!m?.fx.length) return null; const cle = `@${o.id} ${m.name}`; A.vusCom.set(cle, m.fx); return { id: o.id, cle, title: m.name, about: o.about ?? '', tag: o.tags?.[0] ?? '', by: o.by, gets: o.gets, stars: o.stars, mine: !!o.mine, created: o.created, fx: m.fx }; } catch { return null; } };
let tour = 0;
/** Les plus récents, ou ceux qui répondent à une recherche : ils s'ajoutent à ceux déjà reçus. */
export async function charge(q = '') { const n = ++tour; if (!q) useCP.setState(s => ({ st: s.L.length ? s.st : 'cherche' })); try { const R = (await api<any[]>('GET', `/offers?kind=preset&chaine=1&n=200&q=${encodeURIComponent(q)}`)).map(lisC).filter(x => x !== null), ids = new Set(R.map(x => x.id)); useCP.setState(s => ({ st: 'ok', L: q ? [...s.L.filter(x => !ids.has(x.id)), ...R].sort((a, b) => b.id - a.id) : n === tour ? R : s.L })); } catch { if (!q) useCP.setState(s => ({ st: s.L.length ? 'ok' : 'panne' })); } }
/** La personne l'a gardé : son auteur le voit dans « pris 12 fois ». Sans compte, le preset se garde quand même. */
export const pris = (id: number) => { const x = useCP.getState().L.find(o => o.id === id); if (!useN.getState().me || x?.mine) return; void api('POST', `/offers/${id}/get`, {}).catch(() => {}); };
export const idDe = (cle: string) => +cle.slice(1).split(' ')[0];
export const retire = async (id: number) => { await api('DELETE', '/offers/' + id); useCP.setState(s => ({ L: s.L.filter(x => x.id !== id) })); };

/** Ce qui part : tous les réglages, sans les plugins VST3 ni l'élargisseur du micro, qui n'ont de sens que chez leur auteur. */
export const aPartager = (fx: FxInst[]): { id: string; on: boolean; mix: number; p: Record<string, number> }[] => JSON.parse(ecrisPresets([{ name: '', fx: fx.filter(f => f.id !== 'mono_st') }])).presets[0].fx;
/** Ouvre la fenêtre de partage. Un preset d'origine non modifié n'apprendrait rien à personne : on le dit au lieu de le publier. */
export async function ouvrePartage(x: { name?: string; fx?: FxInst[]; pre?: string; ed?: boolean } = {}) {
  if (x.pre && !x.ed && x.pre[0] !== '*') { const f = x.pre[0] === '@'; if (f || PRESETS.some(p => p.name === x.pre)) { A.toast(f ? T('Ce preset vient déjà de la communauté. Modifie-le à ta façon, puis partage-le.', 'This preset already comes from the community. Make it your own, then share it.') : T('Ce preset est déjà fourni avec NewLabs. Modifie-le à ta façon, puis partage-le.', 'This preset already comes with NewLabs. Make it your own, then share it.')); return; } }
  if (x.fx && !aPartager(x.fx).length) { A.toast(T('Un plugin VST3 ne peut pas être partagé : il n’existe que sur ton ordinateur. Ajoute au moins un effet NewLabs.', 'A VST3 plugin can’t be shared: it only exists on your computer. Add at least one NewLabs effect.'), true); return; }
  const va = () => { if (!useN.getState().presets) { A.toast(T('Le site NewLabs doit être mis à jour avant de recevoir des presets. Réessaie un peu plus tard.', 'The NewLabs site needs an update before it can receive presets. Try again a little later.'), true); return; } put({ toast: null, modal: { k: 'prepart', ...x } }); }; if (await compteRequis('publier', va)) va();
}
/** Style proposé d'office : celui du preset de départ, sinon ce que dit la piste. */
export const styleDe = (pre?: string) => { const p = PRESETS.find(q => q.name === pre)?.tag ?? (pre?.[0] === '@' ? useCP.getState().L.find(q => q.cle === pre)?.tag : undefined); if (p) return p; const s = get().project, k = s && A.tr(s, get().track)?.kind; return ({ guitar: 'guitar', bass: 'bass', drums: 'drums', synth: 'keys', bus: 'mix' } as Record<string, string>)[k ?? ''] ?? ''; };
