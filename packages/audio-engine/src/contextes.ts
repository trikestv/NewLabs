// Toutes les sorties audio de la page passent par ici : même haut-parleur, même réveil, même repos quand plus rien ne joue.
type Source = { c: AudioContext; actif: () => boolean; t: number; dort: boolean };
const tous = new Set<Source>(), medias = new Set<HTMLMediaElement>(); let voulue = '', posee = '', h: ReturnType<typeof setInterval> | null = null;
/** Après ce temps sans rien jouer, une sortie se repose : le processeur souffle et l'ordinateur peut se mettre en veille. */
export const REPOS = 60000;
/** `coupe` : le système a coupé un contexte sans qu'on le demande. `sortie` : la sortie choisie n'a pas pu être prise. */
export const avis: { coupe: ((c: AudioContext) => void) | null; sortie: (() => void) | null } = { coupe: null, sortie: null };
/** Passe un tour toutes les 5 s sur ce qui ne joue plus. Sert aussi au moteur natif, qui a son propre repos. */
const tours = new Set<(n: number) => void>(); export const chaqueTour = (f: (n: number) => void) => { tours.add(f); veille(); }; const veille = () => { h ??= setInterval(() => { const n = Date.now(); for (const s of tous) if (s.actif()) s.t = n; else if (s.c.state === 'running' && n - s.t >= REPOS) { s.dort = true; void s.c.suspend().catch(() => {}); } tours.forEach(f => f(n)); }, 5000); };
/** Ouvre un contexte sur la bonne sortie. `actif` dit s'il joue encore quelque chose. */
export function contexte(o: AudioContextOptions, actif: () => boolean): AudioContext {
  const c = new AudioContext(o), s: Source = { c, actif, t: Date.now(), dort: false }; tous.add(s); veille(); let marchait = c.state === 'running'; if (voulue) void pose(c, voulue).then(ok => { if (ok) posee = voulue; else { voulue = ''; avis.sortie?.(); } });
  c.addEventListener('statechange', () => { const e = c.state as string; if (e === 'running') { marchait = true; s.dort = false; } else if (e === 'closed') tous.delete(s); else if (marchait && !s.dort) { marchait = false; avis.coupe?.(c); } }); /* la sortie a lâché : celle du système prend la suite */ c.addEventListener('error', () => { if (posee) { voulue = posee = ''; void pose(c, '').then(() => reveille(c)); avis.sortie?.(); } else avis.coupe?.(c); }); return c;
}
/** Remet un contexte en marche. Certains navigateurs ne répondent jamais quand aucune sortie n'existe : au bout de `ms`, on rend la main. */
export async function reveille(c: AudioContext, ms = 4000): Promise<boolean> { for (const s of tous) if (s.c === c) { s.t = Date.now(); s.dort = false; } if (c.state === 'running') return true; await Promise.race([c.resume().catch(() => {}), new Promise(r => setTimeout(r, ms))]); return (c.state as string) === 'running'; }
/** Au repos parce que rien ne jouait, et non parce que le système l'a coupé. */
export const dort = (c: AudioContext) => [...tous].some(s => s.c === c && s.dort);
const sait = (x: any): x is { setSinkId: (id: string) => Promise<void> } => typeof x?.setSinkId === 'function', pose = async (x: any, id: string) => { if (!sait(x)) return !id; try { await x.setSinkId(id); return true; } catch { return false; } };
/** Envoie tout le son de NewLabs vers cette sortie (vide : celle du système). Faux si elle n'est pas là. */
export async function sortie(id: string): Promise<boolean> { voulue = id; const L: any[] = [...[...tous].map(s => s.c), ...medias], ok = (await Promise.all(L.map(x => pose(x, id)))).every(Boolean); if (id && !ok) { voulue = posee = ''; await Promise.all(L.map(x => pose(x, ''))); return false; } posee = L.length ? id : ''; return true; }
export const sortieVoulue = () => voulue;
/** Un lecteur `<audio>` suit la même sortie que le reste. */
export function media<E extends HTMLMediaElement>(e: E): E { if (medias.has(e)) return e; medias.add(e); if (voulue) void pose(e, voulue); return e; }
/** iPhone et iPad : `playback` s'entend même avec le bouton silencieux, mais coupe la musique des autres. On ne le demande donc que pendant qu'on joue. */
export const session = (t: 'auto' | 'playback' | 'play-and-record') => { const a = (navigator as any).audioSession; if (a) try { a.type = t; } catch { /* refusé ici */ } };
/** Un seul lecteur à la fois dans NewLabs : celui qui démarre fait taire les autres. */
const joueurs = new Map<string, () => void>(); export const joueur = (k: string, tais: () => void) => { joueurs.set(k, tais); }; let tient = ''; export const prendLaMain = (k: string) => { tient = k; session('playback'); joueurs.forEach((f, n) => { if (n !== k) f(); }); }; export const rendLaMain = (k: string) => { if (tient === k) { tient = ''; session('auto'); } };
