// Barre de titre de l'application Windows : elle remplace celle du système. Le site n'en a pas besoin.
import { useEffect, useState } from 'react'; import * as A from './store.ts'; import { get, useT } from './store.ts'; import { desktop } from './folders.tsx'; import { Logo } from './icons.tsx';
const win = () => window.__TAURI__?.window?.getCurrentWindow();
/** Ferme après avoir arrêté la prise en cours et enregistré le projet. Au pire, deux secondes d'attente. */
async function quit() { const late = new Promise(r => setTimeout(r, 2000)); try { await Promise.race([late, (async () => { if (get().recording) await A.stopRec(); await A.save(); })()]); } catch { /* on ferme quand même */ } await win().close(); }
const I = ({ d }: { d: string }) => <svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" strokeWidth="1" aria-hidden><path d={d} /></svg>;
export function TitleBar() {
  const t = useT(), [max, setMax] = useState(false), [on, setOn] = useState(true);
  useEffect(() => { const w = win(); if (!w) return; const off: Promise<() => void>[] = [], see = () => void w.isMaximized().then(setMax).catch(() => {}); see(); off.push(w.onResized(see), w.onFocusChanged((e: { payload: boolean }) => setOn(e.payload))); return () => off.forEach(p => void p.then(f => f()).catch(() => {})); }, []);
  if (!desktop() || !win()) return null;
  return <header className={'tbx' + (on ? '' : ' off')} data-tauri-drag-region="deep"><Logo s={18} /><span className="tbn">NewLabs</span>
    <button aria-label={t('Réduire', 'Minimize')} title={t('Réduire', 'Minimize')} onClick={() => void win().minimize()}><I d="M0 5h10" /></button>
    <button aria-label={max ? t('Restaurer', 'Restore') : t('Agrandir', 'Maximize')} title={max ? t('Restaurer', 'Restore') : t('Agrandir', 'Maximize')} onClick={() => void win().toggleMaximize()}><I d={max ? 'M2.5 2.5v-2h7v7h-2M.5 2.5h7v7h-7z' : 'M.5 .5h9v9h-9z'} /></button>
    <button className="x" aria-label={t('Fermer', 'Close')} title={t('Fermer', 'Close')} onClick={() => void quit()}><I d="M.5 .5l9 9M9.5 .5l-9 9" /></button></header>;
}
