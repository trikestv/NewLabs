// Modèle de langage facultatif, choisi par l'utilisateur : Ollama ou LM Studio sur son ordinateur, ou tout service au format « chat/completions ».
// Il ne reçoit que la demande et la liste des pistes (jamais le son), et répond par des phrases que ordres.ts sait exécuter. L'utilisateur valide avant l'action.
import { create } from 'zustand'; import { keyName, type Project } from '@newlabs/project-format'; import { db } from './db.ts'; import { get, T } from './store.ts'; import { parse, type Act } from './ordres.ts'; import { fxDef } from '@newlabs/audio-engine';
export type Cfg = { url: string; model: string; key: string }; export const useLlm = create<{ cfg: Cfg | null }>(() => ({ cfg: null })); void db.get('llm').then((c: Cfg | undefined) => { if (c?.url && c.model) useLlm.setState({ cfg: c }); }).catch(() => {});
export const saveLlm = (c: Cfg | null) => { useLlm.setState({ cfg: c }); void db.set('llm', c).catch(() => {}); };
const base = (u: string) => u.trim().replace(/\/+$/, '').replace(/\/chat\/completions$/, ''), head = (c: Cfg) => ({ 'Content-Type': 'application/json', ...(c.key && { Authorization: 'Bearer ' + c.key }) });
/** Modèles proposés par le service, pour remplir la liste. */
export async function models(c: Cfg): Promise<string[]> { const r = await fetch(base(c.url) + '/models', { headers: head(c), signal: AbortSignal.timeout(8000) }); if (!r.ok) throw new Error('HTTP ' + r.status); const j = await r.json(); return (Array.isArray(j.data) ? j.data : []).map((m: any) => String(m.id)).slice(0, 200); }
export const sheet = (p: Project, cur: number) => p.tracks.map(t => `- ${t.name} : ${{ voice: 'voix', guitar: 'guitare', bass: 'basse', audio: 'prod ou son importé', synth: 'instrument', drums: 'batterie', sampler: 'sampler', bus: 'bus d’effets' }[t.kind]}${t.mute ? ', muette' : ''}${t.id === cur ? ', choisie en ce moment' : ''}${t.fx.length ? ', effets : ' + t.fx.map(f => fxDef(f.id)?.fr ?? f.id).join(', ') : ''}`).join('\n');
export const SYS = `Tu es l'ingénieur du son d'un studio. L'utilisateur décrit un résultat ; tu choisis les réglages et tu réponds par des commandes, une par ligne, et rien d'autre. Aucune explication, aucun numéro.

Tu écris uniquement des lignes de cette liste. PISTE est le nom exact d'une piste du projet, ou master.
baisse PISTE de 2 dB (de 1 à 6)
monte PISTE de 2 dB (de 1 à 6)
rends PISTE plus claire (paroles difficiles à comprendre, son sourd)
rends PISTE plus chaude (son froid, trop numérique)
rends PISTE plus large (son étroit, petit)
rends PISTE moins agressive (fait mal aux oreilles)
plus de graves sur PISTE
moins de graves sur PISTE
plus d'aigus sur PISTE
ajoute de la réverbe sur PISTE (espace, église, rêve, planant)
ajoute de l'écho sur PISTE
ajoute de l'autotune sur PISTE
ajoute des harmonies sur PISTE
compresse PISTE (volume irrégulier)
sature PISTE (son sale, énergique)
plus de punch sur PISTE (énergie, impact)
enlève le bruit de PISTE
enlève la réverbe de PISTE
mets un son de téléphone sur PISTE
mets le tempo à 128
mets la tonalité en la mineur
compose une prod house (ou trap, drill, boom bap, rnb, lofi, pop, rock, funk, soul, jazz, techno, afrobeat, reggae)
compose une mélodie
compose une batterie funk
masterise en équilibré (ou chaud, brillant, puissant)
analyse le mix
analyse la voix

Règles : de 1 à 4 lignes, seulement celles qui répondent à la demande. Ne change ni le tempo ni la tonalité si on ne le demande pas. Si la demande ne parle pas de musique ni de son, réponds : HORS SUJET

Exemple, avec des pistes « Chant » et « Beat ».
Demande : on entend mal les paroles
rends Chant plus claire
monte Chant de 2 dB
baisse Beat de 1 dB
Demande : je veux que ça fasse rêver
ajoute de la réverbe sur Chant
ajoute de l'écho sur Chant
Demande : mon morceau est moins fort que les autres
masterise en puissant`;
export type Plan = { acts: Act[]; lines: string[]; off: boolean };
export async function askLlm(text: string, p: Project, cur: number, signal?: AbortSignal): Promise<Plan> {
  const c = useLlm.getState().cfg!; const user = `Projet : ${p.bpm} BPM, ${keyName(p.key)}.\nPistes :\n${sheet(p, cur) || '(aucune)'}\n\nDemande : ${text}`; const r = await fetch(base(c.url) + '/chat/completions', { method: 'POST', headers: head(c), signal, body: JSON.stringify({ model: c.model, temperature: 0.2, max_tokens: 1200, stream: false, messages: [{ role: 'system', content: SYS }, { role: 'user', content: user }] }) });
  if (!r.ok) throw new Error(r.status === 401 || r.status === 403 ? T('clé refusée', 'key refused') : r.status === 404 ? T('modèle ou adresse introuvable', 'model or address not found') : 'HTTP ' + r.status); const j = await r.json(), out = String(j.choices?.[0]?.message?.content ?? '').replace(/<think>[\s\S]*?(<\/think>|$)/g, '').trim(); return readPlan(out, p, cur);
}
/** Relit la réponse : chaque ligne passe par le même analyseur que les phrases de l'utilisateur ; le reste est ignoré. */
export function readPlan(out: string, p: Project, cur: number): Plan { if (/hors sujet/i.test(out) || !out) return { acts: [], lines: [], off: true }; const acts: Act[] = [], lines: string[] = [], seen = new Set<string>(); for (const l of out.split('\n').map(x => x.replace(/^\s*(?:[-*•]|\d+[.)])\s*/, '').replace(/^["«\s]+|["»\s]+$/g, '').replace(/\s*\([^)]*\)\s*$/, '').trim()).filter(Boolean).slice(0, 10)) { const r = parse(l, p, cur); for (const a of r.acts) if (!seen.has(a.n) && !a.ask && !a.nul) { seen.add(a.n); acts.push(a); lines.push(l); } } return { acts: acts.slice(0, 5), lines, off: false }; }
/** Quatre lignes qui prolongent les paroles, écrites par le modèle branché par l'utilisateur. */
export async function writeLyrics(p: Project, lang: 'fr' | 'en'): Promise<string[]> { const c = useLlm.getState().cfg!, r = await fetch(base(c.url) + '/chat/completions', { method: 'POST', headers: head(c), signal: AbortSignal.timeout(90000), body: JSON.stringify({ model: c.model, temperature: 0.9, max_tokens: 1200, stream: false, messages: [{ role: 'system', content: lang === 'fr' ? 'Tu aides à écrire des paroles originales, en français. Écris exactement 4 nouvelles lignes qui continuent le texte : même thème, même longueur de ligne, des rimes. N’imite ni ne cite aucune chanson existante. Réponds seulement par les 4 lignes.' : 'You help write original lyrics in English. Write exactly 4 new lines that continue the text: same theme, same line length, with rhymes. Do not imitate or quote any existing song. Answer with the 4 lines only.' }, { role: 'user', content: (p.lyrics ?? '').slice(-2500).trim() || (lang === 'fr' ? 'Commence un texte sur : ' : 'Start a text about: ') + p.name }] }) }); if (!r.ok) throw new Error('HTTP ' + r.status); const j = await r.json(); return String(j.choices?.[0]?.message?.content ?? '').replace(/<think>[\s\S]*?(<\/think>|$)/g, '').split('\n').map(x => x.replace(/^\s*(?:[-*•]|\d+[.)])\s*/, '').trim()).filter(Boolean).slice(0, 6); }
void get;
