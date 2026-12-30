// Mes projets suivent mon compte : le site, l'application Windows et Android montrent les mêmes. Le serveur garde la dernière version (apps/server/src/miens.js), tout se décide ici.
// Règles : rien ne part sans compte ; rien n'est jamais écrasé (deux appareils ont modifié le même projet ? les deux versions restent) ; un projet n'est effacé ailleurs que s'il l'a été ici, exprès.
import { create } from 'zustand'; import { analyze, host } from '@newlabs/audio-engine'; import { encodeWav, sanitize, uid, usedSamples, type Pcm, type Project } from '@newlabs/project-format';
import * as A from './store.ts'; import { get, put, T, useS } from './store.ts'; import { db, etatStockage, suivi, type Jete } from './db.ts'; import { api, charge, connect, onLive, upload, useN, type NetErr } from './net.ts'; import { keepVersion } from './garde.ts';
type Etat = 'non' | 'cours' | 'ok' | 'plein' | 'lourd' | 'coupe';
/** `nom` : le projet en cours, ou celui qui ne passe pas. `sons` : ce qu'il reste à télécharger. `n` monte quand la liste des projets a changé. */
export const useY = create<{ st: Etat; nom: string; sons: number; n: number }>(() => ({ st: 'non', nom: '', sons: 0, n: 0 })); const y = useY.setState;
type Ligne = { rev: number; h: string };
/** Ce que cet appareil sait du compte. `P` : dernière version commune de chaque projet. `efface` : supprimés ici pour de bon. Les projets à plusieurs n'y sont pas : ils vivent déjà en ligne (duo.ts). */
type Carnet = { P: Record<string, Ligne>; efface: string[] };
const moi = () => useN.getState().me?.id ?? 0, cle = () => `synchro:${moi()}`, lisC = async (): Promise<Carnet> => ({ P: {}, efface: [], ...(await db.get(cle()).catch(() => null)) });
/** Sons des projets reçus qui ne sont pas encore sur cet appareil. */
let sons = new Set<string>(); const note = async (C: Carnet) => { y({ sons: sons.size }); await db.set(cle(), C); await db.set('synchro.sons', [...sons]); };
const noteSons = async (q: Project) => { const ici = new Set(await db.sampleKeys()); for (const s of usedSamples(q)) if (!ici.has(s)) sons.add(s); };
export const actif = () => !host.dehors && !!moi() && useN.getState().st === 'ok' && get().set.synchro && etatStockage();
/** Empreinte d'un projet : deux copies qui ont la même disent la même chose. L'armement, le solo et les dates n'y comptent pas. */
export function empreinte(p: Jete): string { const { updated: _u, jete, nextId: _n, tracks, ...r } = p, s = JSON.stringify([r, tracks.map(({ arm: _a, solo: _s, ...t }) => t)]); let a = 0xdeadbeef, b = 0x41c6ce57; for (let i = 0; i < s.length; i++) { const c = s.charCodeAt(i); a = Math.imul(a ^ c, 2654435761); b = Math.imul(b ^ c, 1597334677); } a = Math.imul(a ^ (a >>> 16), 2246822507) ^ Math.imul(b ^ (b >>> 13), 3266489909); b = Math.imul(b ^ (b >>> 16), 2246822507) ^ Math.imul(a ^ (a >>> 13), 3266489909); return (b >>> 0).toString(36) + (a >>> 0).toString(36) + s.length.toString(36) + (jete ? '!' : ''); }

// ── Sons ──
/** Un son qui dépasse 0 dB serait écrêté en FLAC : il part en WAV 32 bits. */
const paquet = async (p: Pcm) => { let m = 0; for (const c of p.ch) for (let i = 0; i < c.length; i++) { const v = Math.abs(c[i]); if (v > m) m = v; } return m > 1 ? new Blob([encodeWav(p, 32) as BlobPart], { type: 'audio/wav' }) : new Blob([await analyze.flac(p, 24) as BlobPart], { type: 'audio/flac' }); };
/** Fréquence écrite dans l'en-tête : décodé à celle-là, le son revient échantillon pour échantillon. */
const frequence = (b: Uint8Array) => (b[0] === 0x66 ? (b[18] << 12) | (b[19] << 4) | (b[20] >> 4) : new DataView(b.buffer, b.byteOffset).getUint32(24, true));
async function decode(b: ArrayBuffer): Promise<Pcm> { const f = frequence(new Uint8Array(b, 0, 40)); try { const a = await new OfflineAudioContext(1, 1, f).decodeAudioData(b.slice(0)); return { sr: a.sampleRate, ch: Array.from({ length: Math.min(2, a.numberOfChannels) }, (_, i) => a.getChannelData(i).slice()) }; } catch { return A.decode(b); } }
let liens = new Map<string, string>(), tLiens = 0; const enRoute = new Map<string, Promise<Pcm | undefined>>();
async function telecharge(s: string): Promise<Pcm | undefined> {
  if (!liens.has(s) || Date.now() - tLiens > 4 * 3600e3) { liens = new Map(Object.entries(await api<Record<string, string>>('POST', '/me/sons/liens', { ids: [s, ...[...sons].filter(x => x !== s).slice(0, 800)] }))); tLiens = Date.now(); }
  const u = liens.get(s); if (!u) { /* pas encore envoyé par l'autre appareil : il viendra */ return undefined; } const r = await charge(u); if (!r.ok) { liens.delete(s); throw new Error('HTTP ' + r.status); } const p = await decode(await r.arrayBuffer()); await db.putSample(s, p); sons.delete(s); y({ sons: sons.size });
  const o = get().project; if (o && !host.pcm.has(s) && usedSamples(o).has(s)) { host.addPcm(s, p); put({ rev: get().rev + 1 }); host.apply({ ...o }); } return p;
}
const apporte = (s: string) => { let p = enRoute.get(s); if (!p) { p = telecharge(s).finally(() => enRoute.delete(s)); enRoute.set(s, p); } return p; };
let dit = 0;
/** Un son manque ici : s'il est dans le compte, il arrive tout de suite. Tout ce qui lit un son passe par là, l'ouverture comme l'export. */
suivi.son = async s => {
  if (!sons.has(s)) return undefined; const vu = get().opening; if (vu) put({ busy: { label: T('Sons du projet', 'Project sounds'), p: 0.5 } });
  try { /* juste après l'ouverture de NewLabs, la connexion se fait encore */ if (!actif() && get().set.synchro) { await connect(); for (let i = 0; i < 30 && !actif() && useN.getState().token; i++) await new Promise(r => setTimeout(r, 100)); } const p = actif() ? await apporte(s) : undefined; if (!p) throw 0; return p; } catch { if (Date.now() - dit > 8000) { dit = Date.now(); A.toast(T('Des sons de ce projet sont encore sur ton autre appareil ou dans ton compte. Connecte-toi pour les récupérer.', 'Some sounds of this project are still on your other device or in your account. Sign in to get them.'), true); } return undefined; } finally { if (vu) put({ busy: null }); }
};
/** Sur un ordinateur, les sons descendent d'avance : les projets s'ouvrent ensuite sans connexion. Sur un téléphone ou un petit disque, seulement à l'ouverture. */
let remplit = false; async function remplis() {
  if (remplit || !sons.size) return; const c = (navigator as any).connection, e = await navigator.storage?.estimate?.().catch(() => null); if (c?.saveData || c?.type === 'cellular' || matchMedia('(pointer:coarse)').matches || (e?.quota && e.quota - (e.usage ?? 0) < 2e9)) return; remplit = true; const qui = moi();
  try { const L = (await db.projects()).sort((a, b) => b.updated - a.updated); for (const p of L) for (const s of usedSamples(p)) { if (!sons.has(s)) continue; while (get().recording || get().playing) await new Promise(r => setTimeout(r, 1500)); if (!actif() || moi() !== qui) return; await apporte(s).catch(() => {}); } await db.set('synchro.sons', [...sons]); } finally { remplit = false; }
}

// ── Envoyer ──
class Refus extends Error { constructor(public st: Etat) { super(st); } }
/** Projets que le compte n'a pas pu prendre : réessayés quand ils changent, ou à la prochaine ouverture. */ const refuses = new Map<string, { h: string; st: Etat; nom: string }>();
const fini = () => { const f = [...refuses.values()].at(-1); y(f ? { st: f.st, nom: f.nom } : { st: 'ok', nom: '' }); };
async function envoieSons(p: Project, L: string[]) { for (const s of L) { const d = host.pcm.get(s) ?? await db.getSampleIci(s).catch(() => undefined); if (!d) continue; while (get().recording) await new Promise(r => setTimeout(r, 800)); y({ st: 'cours', nom: p.name }); try { const f = await upload(await paquet(d), 'audio', undefined, 'projets'); await api('PUT', '/me/sons/' + s, { file: f.id }); } catch (e) { const c = (e as NetErr).code; if (c === 413 || (c === 402 && (e as NetErr).droit === 'envoi')) throw new Refus('lourd'); throw e; } } }
/** Les sons d'abord : un autre appareil ne voit jamais un projet dont les sons ne sont pas là. Faux si quelqu'un a écrit avant. */
async function envoie(p: Jete, C: Carnet): Promise<boolean> {
  const h = empreinte(p); if (refuses.get(p.id)?.h === h) return true; const { jete, ...q } = p, doc = { ...q, tracks: p.tracks.map(({ arm: _a, solo: _s, ...t }) => t) }; y({ st: 'cours', nom: p.name });
  try { const ids = [...usedSamples(p)]; if (ids.length) await envoieSons(p, (await api<{ L: string[] }>('POST', '/me/sons/manque', { ids })).L); const r = await api<{ ok: boolean; rev: number; manque?: string[] }>('PUT', '/me/projets/' + p.id, { rev: C.P[p.id]?.rev ?? 0, doc, jete: jete ?? null }); if (!r.ok) return false; if (r.manque?.length) await envoieSons(p, r.manque); C.P[p.id] = { rev: r.rev, h }; refuses.delete(p.id); await marque(p.id); await note(C); return true; }
  catch (e) { const c = (e as NetErr).code, st = e instanceof Refus ? e.st : c === 402 ? 'plein' : c === 400 ? 'lourd' : null; if (!st) throw e; refuses.set(p.id, { h, st, nom: p.name }); return true; }
}
/** À qui est un projet : sur un ordinateur partagé, les projets du premier compte ne partent pas dans le deuxième. */
let proprio: Record<string, number> = {}; const marque = async (id: string) => { if (proprio[id] === moi()) return; proprio = { ...await db.get('synchro.proprio').catch(() => null), [id]: moi() }; await db.set('synchro.proprio', proprio); };

// ── Recevoir ──
type Loin = { id: string; name: string; rev: number; maj: number; jete: number | null; fin?: boolean };
const ouvert = (id: string) => get().project?.id === id, prises = () => get().playing || get().recording || get().ecoute;
let plusTard = false, tDit = 0;
const nomAutre = (n: string) => A.nomLibre(n.replace(/ \((autre version|other version)\)( \d+)?$/, '') + T(' (autre version)', ' (other version)'));
async function garde(p: Jete, nom: string) { const { jete: _, ...q } = p; await noteSons(p); await db.putProject({ ...q, id: uid(), name: await nomAutre(nom) } as Project); y({ n: useY.getState().n + 1 }); A.toast(T(`« ${nom} » avait changé sur deux appareils : les deux versions sont gardées.`, `“${nom}” had changed on two devices: both versions are kept.`), false, { label: T('Voir', 'See'), fn: () => A.go('projets') }); }
async function range(q: Jete) { await noteSons(q); await db.rangeProjet(q); await marque(q.id); y({ n: useY.getState().n + 1 }); }
/** Le projet ouvert a changé sur un autre appareil : le studio montre la nouvelle version, sans quitter la page. */
async function montre(q: Project) { for (const s of usedSamples(q)) if (!host.pcm.has(s)) { const d = await db.getSample(s).catch(() => undefined); if (d) host.addPcm(s, d); } const s = get(); if (s.project?.id !== q.id) return; put({ project: q, past: [], future: [], saved: 'saved', rev: s.rev + 1, clip: null, clips: [], picks: [], focusFx: null, ...(!q.tracks.some(t => t.id === s.track) && { track: q.tracks[0]?.id ?? 0 }) }); host.apply(q); if (Date.now() - tDit > 60e3) { tDit = Date.now(); A.toast(T('Mis à jour depuis ton autre appareil.', 'Updated from your other device.')); } }
async function recoit(r: Loin, p: Jete | undefined, C: Carnet) {
  const e = C.P[r.id], ici = p && empreinte(p), pareil = !!e && ici === e.h, pousse = () => { C.P[r.id] = { rev: r.rev, h: '?' }; };
  if (r.fin) { if (!p) C.P[r.id] = { rev: r.rev, h: '' }; else if (pareil && !ouvert(r.id)) { await db.oteProjet(r.id); C.P[r.id] = { rev: r.rev, h: '' }; y({ n: useY.getState().n + 1 }); } else pousse(); return; }
  /* supprimé ailleurs pendant qu'il est ouvert ici : il sert, il reste */ if (p && r.jete && ouvert(r.id)) { pousse(); return; }
  if (p && pareil && ouvert(r.id) && prises()) { plusTard = true; return; }
  let x: { rev: number; jete: number | null; doc: any }; try { x = await api('GET', '/me/projets/' + r.id); } catch (e) { if ((e as NetErr).code === 404) return; throw e; }
  const q: Jete = { ...sanitize(x.doc), id: r.id, ...(x.jete && { jete: x.jete }) }, h = empreinte(q); r = { ...r, rev: x.rev };
  if (!p || ici === h) { if (!p) await range(q); C.P[r.id] = { rev: r.rev, h }; return; }
  /* le projet ouvert a pu changer pendant le téléchargement */ const o = ouvert(r.id) ? get().project! : null, bouge = !pareil || (!!o && empreinte(o) !== ici);
  if (bouge && (o || p.updated >= q.updated)) { await garde(q, q.name); C.P[r.id] = { rev: r.rev, h: '?' }; return; }
  if (bouge) await garde(p, p.name); else await keepVersion('', p).catch(() => {}); await range(q); C.P[r.id] = { rev: r.rev, h }; if (o) await montre(q);
}

// ── Passage complet ── tout ce qui a changé d'un côté ou de l'autre. Un seul à la fois, tous onglets confondus.
let chaine: Promise<unknown> = Promise.resolve(); const seul = <X,>(f: () => Promise<X>): Promise<X> => { const g = () => (navigator.locks ? navigator.locks.request('nl-synchro', f) as Promise<X> : f()), r = chaine.then(g, g); chaine = r.catch(() => {}); return r; };
let tour = 0, attend: any = 0, recule = 0, vu = 0; const sales = new Set<string>();
const tous = async () => new Map([...await db.projects(), ...await db.jetes()].map(p => [p.id, p as Jete]));
async function passe(): Promise<void> {
  if (!actif()) return; const qui = moi(); if (ouvertSale()) await A.save(); const C = await lisC(), ici = new Set(await db.sampleKeys()); for (const s of sons) if (ici.has(s)) sons.delete(s); proprio = (await db.get('synchro.proprio').catch(() => null)) ?? {}; sales.clear(); plusTard = false; y({ st: 'cours', nom: '' });
  const L = (await api<{ L: Loin[] }>('GET', '/me/projets')).L.sort((a, b) => b.maj - a.maj), R = new Map(L.map(r => [r.id, r])); let M = await tous();
  for (const id of C.efface) { const r = R.get(id); if (M.has(id) || !r || r.fin) continue; /* changé ailleurs depuis : il revient plutôt que de disparaître */ if (C.P[id]?.rev !== r.rev) { delete C.P[id]; continue; } const d = await api<{ ok: boolean; rev: number }>('DELETE', `/me/projets/${id}?rev=${r.rev}`); if (d.ok) { r.rev = d.rev; r.fin = true; C.P[id] = { rev: d.rev, h: '' }; } else delete C.P[id]; } C.efface = []; await note(C);
  for (const r of L) { if (moi() !== qui) return; const p = M.get(r.id); if (C.P[r.id]?.rev === r.rev && (p || r.fin)) continue; await recoit(r, p, C); await note(C); }
  let encore = false; M = await tous(); for (const p of [...M.values()].sort((a, b) => b.updated - a.updated)) { if (moi() !== qui || !actif()) return; if (p.id.startsWith('duo-') || (proprio[p.id] && proprio[p.id] !== qui)) continue; const e = C.P[p.id]; if (e && (e.h === empreinte(p))) continue; if (!e && p.jete) continue; if (!await envoie(p, C)) encore = true; }
  for (const id of refuses.keys()) if (!M.has(id)) refuses.delete(id); vu = Date.now(); recule = 0; if (encore && tour++ < 3) return passe(); tour = 0; fini(); void remplis();
}
const ouvertSale = () => { const s = get(); return !!s.project && (s.saved === 'dirty' || s.saved === 'error') && !s.recording; };
const rate = (e: unknown) => { const c = (e as NetErr)?.code; if (c === 401) return; /* l'application s'est mise à jour avant le serveur : il ne connaît pas encore la synchronisation */ if (c === 404) { y({ st: 'non', nom: '' }); bientot(600e3); return; } y({ st: 'coupe' }); bientot(Math.min(600e3, 30e3 * 2 ** recule++)); };
const bientot = (ms: number) => { clearTimeout(attend); attend = setTimeout(() => void synchronise(), ms); };
export const synchronise = () => seul(passe).catch(rate);
/** Un projet vient d'être enregistré ici : lui seul repart, quelques secondes après le dernier geste. */
async function petit() { if (!actif()) return; const ids = [...sales]; sales.clear(); const C = await lisC(); if (!ids.length && !C.efface.length) return; for (const id of ids) { const p = await db.getProject(id) as Jete | undefined; if (!p || id.startsWith('duo-') || (proprio[id] && proprio[id] !== moi()) || C.P[id]?.h === empreinte(p)) continue; if (C.P[id]?.h === undefined && p.jete) continue; if (!await envoie(p, C)) { tour = 0; return passe(); } } if (C.efface.length) return passe(); fini(); }
let tp: any = 0, t0 = 0; const sale = () => { if (!actif()) return; const n = Date.now(); if (!t0) t0 = n; clearTimeout(tp); tp = setTimeout(() => { t0 = 0; if (get().recording) { sale(); return; } void seul(petit).catch(rate); }, Math.min(4000, Math.max(300, t0 + 20000 - n))); };
suivi.projet = id => { sales.add(id); sale(); };
suivi.efface = id => { if (!moi()) return; void seul(async () => { const C = await lisC(); if (!C.P[id] || (proprio[id] && proprio[id] !== moi())) return; C.efface.push(id); await note(C); }).then(sale, () => {}); };

let lance = false;
export function initSynchro() {
  if (lance || host.dehors) return; lance = true; void db.get('synchro.sons').then(L => { for (const s of L ?? []) sons.add(s); y({ sons: sons.size }); }, () => {}); let qui = 0, on = get().set.synchro;
  const change = () => { const s = useN.getState(), n = s.st === 'ok' && s.me ? s.me.id : 0; if (n === qui) return; qui = n; refuses.clear(); liens.clear(); clearTimeout(attend); recule = 0; if (!n) { y({ st: 'non', nom: '' }); return; } void premiere(); };
  /** La première fois, on dit ce qui se passe et où l'arrêter. */
  const premiere = async () => { if (!actif()) return; const neuf = !(await db.get(cle()).catch(() => null)), mes = neuf && (await db.projects().catch(() => [])).some(p => !p.id.startsWith('duo-')); await synchronise(); if (neuf && mes && useY.getState().st === 'ok') A.toast(T('Tes projets suivent maintenant ton compte : tu les retrouves sur tous tes appareils.', 'Your projects now follow your account: you will find them on all your devices.'), false, { label: T('Réglage', 'Setting'), fn: () => A.go('parametres') }); };
  useN.subscribe(change); change(); onLive(m => { if (m.t === 'pret' && Date.now() - vu > 5000) bientot(500); if (m.t === 'projets') void lisC().then(C => { if (C.P[m.id]?.rev !== m.rev) bientot(400); }); });
  useS.subscribe((s, p) => { if (s.set.synchro !== on) { on = s.set.synchro; if (on) void synchronise(); else y({ st: 'non', nom: '' }); } if (plusTard && !prises() && (p.playing || p.recording || p.ecoute)) bientot(600); });
  addEventListener('online', () => { recule = 0; bientot(500); }); addEventListener('focus', () => { if (Date.now() - vu > 30e3) bientot(300); }); document.addEventListener('visibilitychange', () => { /* la page s'en va : ce qui attend part tout de suite */ if (document.visibilityState === 'hidden' && sales.size) { clearTimeout(tp); t0 = 0; if (ouvertSale()) void A.save(); void seul(petit).catch(rate); } });
}
