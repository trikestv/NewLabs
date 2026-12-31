// Le son du micro, morceau par morceau, pour la calibration. Dans l'application : la prise de son du moteur, avec le micro déjà choisi. Dans le plugin : ce qui entre sur la piste du logiciel.
import { host } from '@newlabs/audio-engine'; import * as A from './store.ts'; import { get } from './store.ts';
export type Oreille = { sr: number; ferme: () => Promise<void> };
/** Rempli par la page du plugin (`plugin/pont.ts`). */
export const capteur: { dehors: ((cb: (x: Float32Array) => void) => () => void) | null } = { dehors: null };
/** Ouvre le micro sans le faire entendre. `null` s'il a été refusé : la raison est dans `micErr`. */
export async function ecoute(cb: (x: Float32Array) => void): Promise<Oreille | null> {
  if (capteur.dehors) { const f = capteur.dehors(cb); return { sr: host.sr, ferme: async () => f() }; }
  if (get().recording) await A.stopRec(); else if (get().playing) A.stopAll(); const avait = get().micOn; if (!avait && !(await A.micOpen(true))) return null;
  /* le moteur ne donne le son du micro que s'il avance : il avance loin du morceau, en silence */ const b = host.meter.b; host.fige = b; host.onRec = c => cb(c.l); host.send(['set_loop', 0, 0, 0]); host.send(['seek', 1e5]); host.send(['set_metro', 0, 0]); host.startRec(false); host.send(['play', 0]); let ouvert = true;
  return { sr: host.sr, ferme: async () => { if (!ouvert) return; ouvert = false; await host.stopRec(); host.send(['stop']); host.onRec = null; host.send(['seek', b]); host.fige = null; const p = get().project; if (p) host.send(['set_loop', +p.loop.on, p.loop.a, p.loop.b]); if (!avait) A.micClose(); } };
}
