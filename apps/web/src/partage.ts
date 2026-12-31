// Garde les presets d'accord entre l'application, le site et le plugin : fichier de l'ordinateur (application et plugin) et compte (partout), quand ils existent.
import { host } from '@newlabs/audio-engine'; import { get, put, useS } from './store.ts'; import { db } from './db.ts'; import { api, useN } from './net.ts'; import { fusion, lis, notePistes, releve, vide, type Commun } from './commun.ts';
let doc: Commun = vide(), recu = false, pret = false;
/** Un endroit où le document est gardé : le lire, l'écrire. `lit` renvoie `null` si rien n'a changé depuis la dernière fois. */
type Lieu = { lit: () => Promise<string | null>; ecrit: (x: string) => Promise<void> };
let fichier: Lieu | null = null;
export const surFichier = (l: Lieu) => { fichier = l; };
/** Montre ce que contient le document, sans le prendre pour un geste de l'utilisateur. */
function montre() { recu = true; put({ mine: doc.mine, sets: doc.sets, pistes: doc.pistes, voix: doc.voix }); recu = false; if (!host.dehors) for (const [k, v] of [['commun', doc], ['presets', doc.mine], ['fxsets', doc.sets]] as const) void db.set(k, v).catch(() => {}); }
const range = (n: Commun) => { const a = JSON.stringify(doc), b = JSON.stringify(n); doc = n; if (a !== b) montre(); return a !== b; };
/** Reçoit un document venu d'ailleurs. Vrai si l'autre côté n'a pas tout ce qu'on a ici. */
export function recoit(x: string | null) { const o = lis(x); if (!o) return doc.mine.length + Object.keys(doc.sets).length + doc.pistes.length + doc.voix.length > 0; range(fusion(doc, o)); return JSON.stringify(fusion(o, doc)) !== JSON.stringify(o); }

// Fichier : on relit toujours juste avant d'écrire, l'application et le plugin peuvent être ouverts ensemble.
let tf: any = 0, tc: any = 0; const texte = () => JSON.stringify(doc);
export async function relis() { if (!fichier) return; const x = await fichier.lit().catch(() => null); if (x !== null && recoit(x)) ecrit(); }
function ecrit() { clearTimeout(tf); if (fichier) tf = setTimeout(async () => { try { const x = await fichier!.lit(); if (x !== null) recoit(x); await fichier!.ecrit(texte()); } catch { /* le prochain changement réessaiera ; rien n'est perdu ici */ } }, 400); }

// Compte : le serveur garde le document et son numéro ; s'il a changé entre-temps, on réunit et on recommence.
let rev = -1, occupe = false;
let aEnvoyer = false;
export async function compte() {
  if (occupe || !useN.getState().me) return; occupe = true;
  try { for (let k = 0; k < 4; k++) {
    const r = await api<{ rev: number; x: string | null }>('GET', '/me/presets?rev=' + rev); if (r.rev !== rev) { if (recoit(r.x)) aEnvoyer = true; rev = r.rev; ecrit(); } if (!aEnvoyer) break;
    aEnvoyer = false; try { const n = await api<{ rev: number; ok: boolean }>('PUT', '/me/presets', { rev, x: texte() }); if (n.ok) { rev = n.rev; break; } aEnvoyer = true; } catch (e) { aEnvoyer = true; throw e; }
  } } catch { /* hors ligne : au prochain retour */ } finally { occupe = false; }
}
const envoie = () => { aEnvoyer = true; clearTimeout(tc); tc = setTimeout(() => void compte(), 2500); };
const change = () => { ecrit(); envoie(); };

/** À appeler une fois l'état prêt. Dans le plugin, seul le fichier compte : ce navigateur-là ne garde rien d'autre. */
export async function initPartage() {
  if (!host.dehors) { const [c, mine, sets] = await Promise.all(['commun', 'presets', 'fxsets'].map(x => db.get(x).catch(() => null))); doc = releve(lis(c ? JSON.stringify(c) : '') ?? vide(), mine ?? [], sets ?? {}, Date.now()); montre(); }
  pret = true; await relis();
  useS.subscribe((s, p) => {
    if (recu || !pret) return; if (s.mine !== p.mine || s.sets !== p.sets || s.voix !== p.voix) { const n = releve(doc, s.mine, s.sets, Date.now(), s.voix); if (n !== doc) { doc = n; montre(); change(); } }
    if (!host.dehors && (s.set.lang !== p.set.lang || s.set.theme !== p.set.theme || s.set.accent !== p.set.accent)) { doc = { ...doc, pref: pref(Date.now()) }; montre(); change(); }
    if (!host.dehors && s.saved === 'saved' && p.saved !== 'saved' && s.project) { const n = notePistes(doc, s.project, 'Master', Date.now()); if (n !== doc) { doc = n; montre(); change(); } }
  });
  if (!host.dehors && !doc.pref) { doc = { ...doc, pref: pref(1) }; }
  useN.subscribe((s, p) => { if (s.me?.id !== p.me?.id) { rev = -1; if (s.me) void compte(); } }); if (useN.getState().me) void compte();
  addEventListener('focus', () => { void relis(); void compte(); });
}
const pref = (t: number) => { const s = get().set; return { lang: s.lang, theme: s.theme, accent: s.accent, t }; };
export const prefs = () => doc.pref;
