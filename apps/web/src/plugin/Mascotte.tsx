// La mascotte dans la fenêtre du plugin : en petit sous les boutons, en grand devant la chaîne, ou dans la galerie où l'on choisit la sienne.
import { useEffect, useRef, useState, useSyncExternalStore, type KeyboardEvent as Touche } from 'react'; import { createPortal } from 'react-dom'; import { EyeOff, Maximize2, Minimize2, PawPrint } from 'lucide-react'; import type { Track } from '@newlabs/project-format'; import { fxDef } from '@newlabs/audio-engine';
import { catCol } from '../icons.tsx'; import { useT } from '../store.ts'; import { veut } from './pont.ts'; import { MASCOTTES, mascotte, type Mascotte as M } from './animaux.ts'; import { anime, portrait, type Compagnon } from './moteur.ts';
const CLE = 'nl-vega', CHOIX = 'nl-mascotte', lis = (k: string) => { try { return localStorage.getItem(k); } catch { return null; } }, note = (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { /* le choix ne vaudra que pour cette fois */ } };

// ── Celle qu'on a choisie ── gardée sur l'ordinateur, la même dans toutes les fenêtres du plugin
let choisie = mascotte(lis(CHOIX)); const suivent = new Set<() => void>(), change = (m: M) => { choisie = m; suivent.forEach(f => f()); }, choisis = (m: M) => { note(CHOIX, m.id); change(m); }; addEventListener('storage', e => { if (e.key === CHOIX) change(mascotte(e.newValue)); });
const useChoisie = () => useSyncExternalStore(f => { suivent.add(f); return () => { suivent.delete(f); }; }, () => choisie);

const REGLAGE = '[role=slider],input[type=range]';
function Ecran({ tk, m, scene, salue }: { tk: Track; m: M; scene: boolean; /** Elle se présente : sa réaction, une fois. */ salue?: boolean }) {
  const t = useT(), box = useRef<HTMLButtonElement>(null), chat = useRef<Compagnon | null>(null), avant = useRef<{ n: number; pre: string | null } | null>(null);
  useEffect(() => { veut.ba = true; const c = chat.current = anime(box.current!, scene, m), s = salue ? setTimeout(() => c.caresse(), 850) : 0; return () => { clearTimeout(s); veut.ba = false; c.fin(); chat.current = null; }; }, [scene, m]);
  // un effet ajouté la fait réagir dans la couleur de l'effet, un preset entier encore plus
  useEffect(() => { const a = avant.current, n = tk.fx.length, pre = tk.pre ?? null; avant.current = { n, pre }; if (!a || !n) return; const d = fxDef(tk.fx[n - 1].id); if (pre !== a.pre && pre && !pre.startsWith('*')) chat.current?.coup(undefined, 1); else if (n > a.n) chat.current?.coup(d && catCol(d.cat), .7); }, [tk.fx.length, tk.pre]);
  // un réglage qu'on tourne : elle regarde, et se concentre
  useEffect(() => { let tient = false; const sur = (e: Event) => !!(e.target as Element | null)?.closest?.(REGLAGE), bas = (e: Event) => { tient = sur(e); if (tient) chat.current?.touche(); }, va = (e: PointerEvent) => { if (tient && e.buttons) chat.current?.touche(); else tient = false; }, autre = (e: Event) => { if (sur(e)) chat.current?.touche(); }; const O = { capture: true, passive: true } as const, L: [string, (e: any) => void][] = [['pointerdown', bas], ['pointermove', va], ['wheel', autre], ['keydown', autre]]; L.forEach(([n, f]) => addEventListener(n, f, O)); return () => L.forEach(([n, f]) => removeEventListener(n, f, O)); }, []);
  useEffect(() => { chat.current?.coupe(tk.ab); }, [tk.ab, scene, m]);
  return <button ref={box} className="vgc" data-mascotte={m.id} aria-label={t(`${m.nom}, ${m.art[0]} de NewLabs. Clique pour ${m.elle ? 'la' : 'le'} faire réagir`, `${m.nom}, ${m.art[1]} of NewLabs. Click for a reaction`)} onClick={() => chat.current?.caresse()} />;
}

/** Une vignette : un portrait fixe, qui s'anime tant que la souris ou le clavier est dessus. */
function Vignette({ m, on, prends, focus }: { m: M; on: boolean; prends: () => void; focus: boolean }) {
  const t = useT(), c = useRef<HTMLCanvasElement>(null), v = useRef<HTMLSpanElement>(null), [vit, setVit] = useState(false); useEffect(() => { const e = c.current!, p = () => portrait(e, m), o = new ResizeObserver(p); o.observe(e); return () => o.disconnect(); }, [m]);
  useEffect(() => { if (!vit || on) return; const x = anime(v.current!, false, m, true), s = setTimeout(() => x.caresse(), 700); return () => { clearTimeout(s); x.fin(); }; }, [vit, on, m]);
  return <button role="radio" aria-checked={on} tabIndex={focus ? 0 : -1} data-m={m.id} className={'galt' + (on ? ' on' : '')} aria-label={`${m.nom}, ${t(...m.art)}`} onClick={prends} onPointerEnter={() => setVit(true)} onPointerLeave={() => setVit(false)} onFocus={e => { if (e.target.matches(':focus-visible')) setVit(true); }} onBlur={() => setVit(false)}><span><canvas ref={c} aria-hidden /><span ref={v} /></span><strong>{m.nom}</strong><em>{t(...m.art)}</em></button>;
}
function Galerie({ tk, m, ferme }: { tk: Track; m: M; ferme: () => void }) {
  const t = useT(), g = useRef<HTMLDivElement>(null), bouge = useRef(false), prends = (x: M) => { bouge.current = true; choisis(x); }, fleches = (e: Touche) => { const col = getComputedStyle(g.current!).gridTemplateColumns.split(' ').length, d = { ArrowRight: 1, ArrowLeft: -1, ArrowDown: col, ArrowUp: -col }[e.key]; if (!d) return; e.preventDefault(); const i = MASCOTTES.indexOf(m), n = i + d; if (n < 0 || n >= MASCOTTES.length) return; prends(MASCOTTES[n]); (g.current!.children[n] as HTMLElement).focus(); };
  useEffect(() => { g.current?.querySelector('.on')?.scrollIntoView({ block: 'nearest' }); }, []);
  return <><div className="galp"><div className="vg"><Ecran key={m.id} tk={tk} m={m} scene={false} salue={bouge.current} /></div><div aria-live="polite"><h2>{m.nom}</h2><p>{t(m.art[0][0].toUpperCase() + m.art[0].slice(1), m.art[1][0].toUpperCase() + m.art[1].slice(1))}. {t(...m.trait)}.</p></div></div>
    <div className="galg"><header><h2 id="galh">{t('Choisis ta mascotte', 'Pick your mascot')}</h2><button className="btn sm gh" onClick={ferme}><Minimize2 size={15} />{t('Revenir aux effets', 'Back to the effects')}</button></header><div ref={g} role="radiogroup" aria-labelledby="galh" onKeyDown={fleches}>{MASCOTTES.map(x => <Vignette key={x.id} m={x} on={x === m} focus={x === m} prends={() => prends(x)} />)}</div></div></>;
}

export function Mascotte({ tk }: { tk: Track }) {
  const t = useT(), m = useChoisie(), [la, setLa] = useState(() => lis(CLE) !== 'non'), [vue, setVue] = useState<'petit' | 'grand' | 'galerie'>('petit'), petit = () => setVue('petit'); useEffect(() => { if (vue === 'petit') return; const k = (e: KeyboardEvent) => { if (e.key === 'Escape') petit(); }; addEventListener('keydown', k); return () => removeEventListener('keydown', k); }, [vue]);
  if (!la) return <button className="btn sm gh vgm" onClick={() => { note(CLE, 'oui'); setLa(true); }}>{t('Afficher ', 'Show ') + m.nom}</button>;
  const G = t(`Voir ${m.nom} en grand`, `Show ${m.nom} full size`), H = t('Masquer ', 'Hide ') + m.nom, C = t('Changer de mascotte', 'Change mascot');
  if (vue !== 'petit') return createPortal(<section className={'vgs' + (vue === 'galerie' ? ' gal' : '')} aria-label={vue === 'galerie' ? C : m.nom}>{vue === 'galerie' ? <Galerie tk={tk} m={m} ferme={petit} /> : <><Ecran tk={tk} m={m} scene /><div className="vgb"><button className="btn sm gh" onClick={() => setVue('galerie')}><PawPrint size={15} />{C}</button><button className="btn sm gh" onClick={petit}><Minimize2 size={15} />{t('Revenir aux effets', 'Back to the effects')}</button></div></>}</section>, document.querySelector('.pl .db') ?? document.body);
  return <div className="vg"><Ecran tk={tk} m={m} scene={false} /><span><button className="ib xs pat" aria-label={C} title={C} onClick={() => setVue('galerie')}><PawPrint size={14} /></button><button className="ib xs" aria-label={G} title={G} onClick={() => setVue('grand')}><Maximize2 size={14} /></button><button className="ib xs" aria-label={H} title={H} onClick={() => { note(CLE, 'non'); setLa(false); }}><EyeOff size={14} /></button></span></div>;
}
