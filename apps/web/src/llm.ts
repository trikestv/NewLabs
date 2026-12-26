// Modèle de langage facultatif, choisi par l'utilisateur : Ollama ou LM Studio sur son ordinateur, ou tout service au format « chat/completions ».
// Il ne reçoit que la demande et la liste des pistes (jamais le son), et répond par des phrases que ordres.ts sait exécuter. L'utilisateur valide avant l'action.
import { create } from 'zustand'; import { keyName, type Project } from '@newlabs/project-format'; import { db } from './db.ts'; import { get, T } from './store.ts'; import { parse, type Act } from './ordres.ts';
export type Cfg = { url: string; model: string; key: string }; export const useLlm = create<{ cfg: Cfg | null }>(() => ({ cfg: null })); void db.get('llm').then((c: Cfg | undefined) => { if (c?.url && c.model) useLlm.setState({ cfg: c }); }).catch(() => {});
export const saveLlm = (c: Cfg | null) => { useLlm.setState({ cfg: c }); void db.set('llm', c).catch(() => {}); };
const base = (u: string) => u.trim().replace(/\/+$/, '').replace(/\/chat\/completions$/, ''), head = (c: Cfg) => ({ 'Content-Type': 'application/json', ...(c.key && { Authorization: 'Bearer ' + c.key }) });
/** Modèles proposés par le service, pour remplir la liste. */
export async function models(c: Cfg): Promise<string[]> { const r = await fetch(base(c.url) + '/models', { headers: head(c), signal: AbortSignal.timeout(8000) }); if (!r.ok) throw new Error('HTTP ' + r.status); const j = await r.json(); return (Array.isArray(j.data) ? j.data : []).map((m: any) => String(m.id)).slice(0, 200); }
export const sheet = (p: Project, cur: number) => p.tracks.map((t, i) => `${i + 1}. ${t.name} (${{ voice: 'voix', guitar: 'guitare', bass: 'basse', audio: 'audio', synth: 'instrument', drums: 'batterie', sampler: 'sampler', bus: 'bus' }[t.kind]}, ${t.vol.toFixed(1)} dB${t.mute ? ', muette' : ''}${t.id === cur ? ', choisie' : ''}${t.fx.length ? ', effets : ' + t.fx.map(f => f.id).join(' ') : ''})`).join('\n');
export const SYS = `Tu es l'assistant d'un studio de musique. Tu traduis la demande de l'utilisateur en commandes, une par ligne, sans rien d'autre : ni explication, ni numéro, ni guillemets.
Commandes permises (remplace PISTE par le nom exact d'une piste, ou « master ») :
baisse PISTE de N dB
monte PISTE de N dB
mute PISTE
solo PISTE
mets PISTE à gauche | à droite | au centre
rends PISTE plus claire | plus chaude | plus large | moins agressive | moins boueuse
plus d'aigus sur PISTE
moins de graves sur PISTE
ajoute de la réverbe sur PISTE
ajoute de l'écho sur PISTE
ajoute de l'autotune sur PISTE
ajoute des harmonies sur PISTE
compresse PISTE
sature PISTE
enlève le bruit de PISTE
enlève la réverbe de PISTE
mets un son de téléphone sur PISTE
mets le tempo à N
mets la tonalité en NOTE mineur | majeur
compose une prod | des accords | une mélodie | une basse | une batterie STYLE (styles : trap, drill, boom bap, rnb, lofi, pop, rock, funk, soul, jazz, house, techno, afrobeat, reggae)
masterise en équilibré | chaud | brillant | puissant
analyse le mix
analyse la voix
Au plus 6 lignes. N'utilise que des pistes qui existent. Si la demande ne concerne pas le studio, réponds exactement : HORS SUJET`;
export type Plan = { acts: Act[]; lines: string[]; off: boolean };
export async function askLlm(text: string, p: Project, cur: number, signal?: AbortSignal): Promise<Plan> {
  const c = useLlm.getState().cfg!; const user = `Projet : ${p.bpm} BPM, ${keyName(p.key)}.\nPistes :\n${sheet(p, cur) || '(aucune)'}\n\nDemande : ${text}`; const r = await fetch(base(c.url) + '/chat/completions', { method: 'POST', headers: head(c), signal, body: JSON.stringify({ model: c.model, temperature: 0.2, max_tokens: 1200, stream: false, messages: [{ role: 'system', content: SYS }, { role: 'user', content: user }] }) });
  if (!r.ok) throw new Error(r.status === 401 || r.status === 403 ? T('clé refusée', 'key refused') : r.status === 404 ? T('modèle ou adresse introuvable', 'model or address not found') : 'HTTP ' + r.status); const j = await r.json(), out = String(j.choices?.[0]?.message?.content ?? '').replace(/<think>[\s\S]*?(<\/think>|$)/g, '').trim(); return readPlan(out, p, cur);
}
/** Relit la réponse : chaque ligne passe par le même analyseur que les phrases de l'utilisateur ; le reste est ignoré. */
export function readPlan(out: string, p: Project, cur: number): Plan { if (/hors sujet/i.test(out) || !out) return { acts: [], lines: [], off: true }; const acts: Act[] = [], lines: string[] = [], seen = new Set<string>(); for (const l of out.split('\n').map(x => x.replace(/^\s*(?:[-*•]|\d+[.)])\s*/, '').replace(/^["«\s]+|["»\s]+$/g, '').trim()).filter(Boolean).slice(0, 10)) { const r = parse(l, p, cur); for (const a of r.acts) if (!seen.has(a.n) && !a.ask) { seen.add(a.n); acts.push(a); lines.push(l); } } return { acts: acts.slice(0, 8), lines, off: false }; }
void get;
