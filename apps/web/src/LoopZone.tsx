// Zone de boucle : clic droit glissé sur une règle pour la tracer, clic droit simple pour l'enlever.
import { useRef, type PointerEvent as PE } from 'react'; import { Pop } from '@newlabs/ui'; import { host } from '@newlabs/audio-engine'; import { clipLen, projectEnd } from '@newlabs/project-format';
import * as A from './store.ts'; import { get, useS, useT } from './store.ts'; import { pasAuto } from './zoom.ts';
/** Pas de la zone : selon le zoom, ou la grille choisie, puis le temps et la mesure quand elle devient trop fine à l'écran. */
const stepAt = (ppb: number) => { const m = get().set.aimant, sig = get().project!.sig; return [m < 0 ? pasAuto(ppb, sig, 16) : m || 0.25, 1, sig, sig * 4].find(v => v * ppb >= 9) ?? sig * 4; };
/** Les prises en boucle sont découpées selon la zone : elle ne bouge pas pendant l'enregistrement. */
const busy = () => { if (!get().recording) return false; A.toast(A.T('Arrête l’enregistrement pour changer la boucle.', 'Stop recording to change the loop.')); return true; };
export const setLoop = (a: number, b: number, on = true) => A.tweak(p => { p.loop = { on, a: Math.max(0, a), b: Math.max(a + 0.0625, b) }; });
/** Pendant la lecture, la tête rejoint la zone si elle est dehors. */
const join = () => { const s = get(), l = s.project!.loop; if (s.playing && !s.recording && l.on && (host.meter.b < l.a - 1e-3 || host.meter.b >= l.b - 1e-3)) A.saute(l.a); };
export const loopOff = () => { if (get().project?.loop.on) A.tweak(p => { p.loop.on = false; }); };
export const loopToggle = () => { if (busy()) return; A.tweak(p => { p.loop.on = !p.loop.on; }); join(); };
export const loopClip = () => { const f = A.curClip(); if (!f || busy()) return; setLoop(f[1].start, f[1].start + clipLen(f[1], get().project!.bpm)); join(); };
const loopBar = () => { if (busy()) return; const g = get().project!.sig, a = Math.floor(host.meter.b / g + 1e-6) * g; setLoop(a, a + g); join(); }, loopAll = () => { if (busy()) return; const p = get().project!, e = Math.ceil(projectEnd(p) / p.sig) * p.sig; if (e) { setLoop(0, e); join(); } };
/** Longueur lisible : « 2 mesures », « 1 temps ». */
export const useLen = () => { const t = useT(), g = useS(s => s.project!.sig); return (n: number) => { const k = n % g ? n : n / g, x = String(+k.toFixed(2)); return n % g ? x.replace('.', t(',', '.')) + t(' temps', k > 1 ? ' beats' : ' beat') : x + t(k > 1 ? ' mesures' : ' mesure', k > 1 ? ' bars' : ' bar'); }; };

type G = { m: 'new' | 'a' | 'b' | 'm' | 'seek'; x: number; b0: number; a: number; b: number; mv: boolean; t?: any };
/** Gestes d'une règle. `at` donne le temps du morceau sous la souris, `seek` y pose la tête de lecture. */
export function useLoopDrag(at: (e: PE<HTMLElement>) => number, ppb: number, seek: (b: number, first: boolean) => void) {
  const g = useRef<G | null>(null), end = (e: PE<HTMLElement>) => { const q = g.current; g.current = null; if (!q) return; clearTimeout(q.t); if (e.type !== 'pointerup') return; if (q.m === 'new' && !q.mv) loopOff(); else if (q.m === 'm' && !q.mv) seek(at(e), true); else if (q.m !== 'seek') join(); };
  return {
    onContextMenu: (e: React.MouseEvent) => e.preventDefault(), onPointerUp: end, onPointerCancel: end,
    onPointerDown: (e: PE<HTMLElement>) => { if (e.button === 1) return; e.preventDefault(); e.currentTarget.setPointerCapture(e.pointerId); const { loop: l, punch } = get().project!, part = (e.target as HTMLElement).dataset.lp as 'a' | 'b' | 'm' | undefined, m = e.button === 2 || e.ctrlKey || e.metaKey ? 'new' : (l.on || punch) && part ? part : 'seek', q: G = { m, x: e.clientX, b0: at(e), a: l.a, b: l.b, mv: false }; if (m !== 'seek' && busy()) return; g.current = q;
      if (m === 'seek') { seek(q.b0, true); if (e.pointerType === 'touch') q.t = setTimeout(() => { if (g.current === q && !q.mv && !get().recording) { q.m = 'new'; navigator.vibrate?.(15); } }, 380); } }, // au doigt : appui long, puis glisser
    onPointerMove: (e: PE<HTMLElement>) => { const q = g.current; if (!q) return; if (!q.mv && Math.abs(e.clientX - q.x) < 4) return; q.mv = true; const b = at(e); if (q.m === 'seek') { clearTimeout(q.t); seek(b, false); return; }
      const st = e.altKey ? 0 : stepAt(ppb), sn = (v: number) => (st ? Math.round(v / st) * st : v), min = Math.max(st, 0.0625), l = get().project!.loop; let a = l.a, z = l.b;
      if (q.m === 'new') { const lo = Math.min(q.b0, b), hi = Math.max(q.b0, b); a = st ? Math.floor(lo / st + 1e-6) * st : lo; z = Math.max(a + min, st ? Math.ceil(hi / st - 1e-6) * st : hi); } else if (q.m === 'a') a = Math.max(0, Math.min(sn(b), q.b - min)); else if (q.m === 'b') z = Math.max(sn(b), q.a + min); else { a = Math.max(0, sn(q.a + b - q.b0)); z = a + q.b - q.a; }
      const on = q.m === 'new' || l.on; if (a !== l.a || z !== l.b || on !== l.on) setLoop(a, z, on); },
  };
}
/** Bandeau de la zone dans une règle, gris quand elle ne sert qu'au punch ; `off` décale le début, `max` coupe à la fin de la règle. */
export function LoopBand({ ppb, off = 0, max = 1e9 }: { ppb: number; off?: number; max?: number }) { const l = useS(s => s.project!.loop), pu = useS(s => s.project!.punch), len = useLen(), a = Math.max(0, l.a - off), b = Math.min(max, l.b - off); if ((!l.on && !pu) || b <= a) return null; const w = (b - a) * ppb; return <div className={'lp' + (l.on ? '' : ' off')} data-lp="m" style={{ left: a * ppb, width: w }}>{w > 64 && <span>{len(l.b - l.a)}</span>}{l.a >= off && <b data-lp="a" />}{l.b - off <= max && <b data-lp="b" />}</div>; }
export function LoopMenu({ x, y, close }: { x: number; y: number; close: () => void }) { const t = useT(), clip = useS(s => s.clip), on = useS(s => s.project!.loop.on), I = (l: string, f: () => void, key = '', dis = false) => <button role="menuitem" disabled={dis} onClick={() => { close(); f(); }}><span>{l}</span>{key && <kbd>{key}</kbd>}</button>; return <Pop x={x} y={y} close={close}>{I(t('Boucler le clip choisi', 'Loop the selected clip'), loopClip, t('Ctrl+Entrée', 'Ctrl+Enter'), !clip)}{I(t('Boucler la mesure en cours', 'Loop the current bar'), loopBar)}{I(t('Boucler tout le morceau', 'Loop the whole song'), loopAll)}{I(on ? t('Retirer la boucle', 'Remove the loop') : t('Remettre la dernière zone', 'Bring back the last region'), loopToggle, 'C')}<p>{t('Clic droit glissé sur la règle : tracer la zone.', 'Right-drag on the ruler: draw the region.')}</p></Pop>; }
