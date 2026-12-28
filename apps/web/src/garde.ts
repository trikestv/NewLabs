// Garde des versions d'un projet, sans interface : `store.ts` s'en sert après chaque sauvegarde. Aucun import d'écran ici, sinon le démarrage tourne en rond.
import { uid, type Project } from '@newlabs/project-format'; import { db } from './db.ts';
export type Ver = { id: string; pid: string; t: number; name: string; p: Project };
const KEEP = 24, GAP = 600e3; let last: { pid: string; t: number; p: Project } | null = null;
export const versions = async (pid: string) => (await db.all<Ver>('ver')).filter(v => v.pid === pid).sort((a, b) => b.t - a.t);
/** Garde une version. Les automatiques s'éclaircissent d'elles-mêmes : les plus vieilles partent, sauf la première. */
export async function keepVersion(name: string, p: Project | null) { if (!p) return; await db.keep('ver', { id: uid(), pid: p.id, t: Date.now(), name, p } satisfies Ver); last = { pid: p.id, t: Date.now(), p }; const auto = (await versions(p.id)).filter(v => !v.name); for (const v of auto.slice(KEEP - 1, -1)) await db.drop('ver', v.id); }
/** Appelé après chaque sauvegarde. */
export async function autoVersion(p: Project) { if (last?.pid !== p.id) { const L = await versions(p.id).catch(() => []); last = { pid: p.id, t: L[0]?.t ?? 0, p: L[0]?.p ?? p }; } if (Date.now() - last.t < GAP || last.p.tracks === p.tracks && last.t) return; await keepVersion('', p).catch(() => {}); }
