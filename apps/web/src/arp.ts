// Arpégiateur en direct : les touches tenues sont rejouées une à une, au tempo du projet. À la lecture, le même calcul est fait dans le format de projet.
import { host } from '@newlabs/audio-engine'; import { arpOrder } from '@newlabs/project-format'; import { get, tr } from './store.ts';
const held = new Map<number, { n: number; v: number }[]>(), run = new Map<number, { t: ReturnType<typeof setTimeout>; on: number[]; k: number }>();
const mute = (tid: number) => { const r = run.get(tid); r?.on.splice(0).forEach(n => host.send(['note_off', tid, n])); };
const of = (tid: number) => { const p = get().project, t = p && tr(p, tid); return t && (t.kind === 'synth' || t.kind === 'sampler') && t.arp?.on ? t.arp : null; };
function step(tid: number) {
  const a = of(tid), H = held.get(tid), r = run.get(tid); if (!r) return; mute(tid); if (!a || !H?.length) { run.delete(tid); return; }
  const spb = 60 / get().project!.bpm, k = r.k++, L = a.mode === 5 ? arpOrder(H, { ...a, mode: 0 }) : (O => [O[a.mode === 4 ? Math.floor(Math.random() * O.length) : k % O.length]])(arpOrder(H, a)), go = () => { for (const x of L) { host.send(['note_on', tid, x.n, x.v]); r.on.push(x.n); } setTimeout(() => mute(tid), Math.max(15, a.rate * a.gate * spb * 1000 - 8)); };
  if (k % 2 && a.swing) setTimeout(go, a.swing * a.rate * 0.5 * spb * 1000); else go(); r.t = setTimeout(() => step(tid), a.rate * spb * 1000);
}
/** Vrai si l'arpégiateur prend la note en charge. */
export function arpOn(tid: number, n: number, v: number) { if (!of(tid)) return false; const H = held.get(tid) ?? []; held.set(tid, [...H.filter(x => x.n !== n), { n, v }]); if (!run.has(tid)) { run.set(tid, { t: 0 as any, on: [], k: 0 }); step(tid); } return true; }
export function arpOff(tid: number, n: number) { const H = held.get(tid); if (!H?.some(x => x.n === n)) return false; held.set(tid, H.filter(x => x.n !== n)); return true; }
