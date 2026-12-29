// La place de Vega dans la fenêtre du plugin : en petit sous les boutons, ou en grand devant la chaîne.
import { useEffect, useRef, useState } from 'react'; import { createPortal } from 'react-dom'; import { EyeOff, Maximize2, Minimize2 } from 'lucide-react'; import type { Track } from '@newlabs/project-format'; import { fxDef } from '@newlabs/audio-engine';
import { catCol } from '../icons.tsx'; import { useT } from '../store.ts'; import { veut } from './pont.ts'; import { vega, type Vega as Chat } from './chat.ts';
const CLE = 'nl-vega', vu = () => { try { return localStorage.getItem(CLE) !== 'non'; } catch { return true; } }, note = (v: boolean) => { try { localStorage.setItem(CLE, v ? 'oui' : 'non'); } catch { /* le choix ne vaudra que pour cette fois */ } };

function Ecran({ tk, scene }: { tk: Track; scene: boolean }) {
  const t = useT(), box = useRef<HTMLButtonElement>(null), chat = useRef<Chat | null>(null), avant = useRef<{ n: number; pre: string | null } | null>(null);
  useEffect(() => { veut.ba = true; chat.current = vega(box.current!, scene); return () => { veut.ba = false; chat.current?.fin(); chat.current = null; }; }, [scene]);
  // un effet ajouté le fait réagir dans la couleur de l'effet, un preset entier encore plus
  useEffect(() => { const a = avant.current, n = tk.fx.length, pre = tk.pre ?? null; avant.current = { n, pre }; if (!a || !n) return; const d = fxDef(tk.fx[n - 1].id); if (pre !== a.pre && pre && !pre.startsWith('*')) chat.current?.coup(undefined, 1); else if (n > a.n) chat.current?.coup(d && catCol(d.cat), .7); }, [tk.fx.length, tk.pre]);
  useEffect(() => { chat.current?.coupe(tk.ab); }, [tk.ab, scene]);
  return <button ref={box} className="vgc" aria-label={t('Vega, le chat de NewLabs. Clique pour le faire réagir', 'Vega, the NewLabs cat. Click to make him react')} onClick={() => chat.current?.caresse()} />;
}
export function Vega({ tk }: { tk: Track }) {
  const t = useT(), [la, setLa] = useState(vu), [grand, setGrand] = useState(false); useEffect(() => { if (!grand) return; const k = (e: KeyboardEvent) => { if (e.key === 'Escape') setGrand(false); }; addEventListener('keydown', k); return () => removeEventListener('keydown', k); }, [grand]);
  if (!la) return <button className="btn sm gh vgm" onClick={() => { note(true); setLa(true); }}>{t('Afficher Vega', 'Show Vega')}</button>;
  const G = t('Voir Vega en grand', 'Show Vega full size'), M = t('Masquer Vega', 'Hide Vega'), R = t('Revenir aux effets', 'Back to the effects');
  if (grand) return createPortal(<section className="vgs" aria-label="Vega"><Ecran tk={tk} scene /><button className="btn sm gh" onClick={() => setGrand(false)}><Minimize2 size={15} />{R}</button></section>, document.querySelector('.pl .db') ?? document.body);
  return <div className="vg"><Ecran tk={tk} scene={false} /><span><button className="ib xs" aria-label={G} title={G} onClick={() => setGrand(true)}><Maximize2 size={14} /></button><button className="ib xs" aria-label={M} title={M} onClick={() => { note(false); setLa(false); }}><EyeOff size={14} /></button></span></div>;
}
