// Installation sur téléphone et ordinateur, travail hors connexion, mise à jour du site. Inactif dans l'exe et dans un artifact.
import { create } from 'zustand'; import { isApp, toast, T } from './store.ts';
type Ask = Event & { prompt: () => Promise<void>; userChoice: Promise<{ outcome: string }> }; export const usePwa = create<{ ask: Ask | null; done: boolean; off: boolean }>(() => ({ ask: null, done: matchMedia('(display-mode: standalone)').matches || !!(navigator as any).standalone, off: !navigator.onLine }));
export const ios = () => /iphone|ipad|ipod/i.test(navigator.userAgent) || (/mac/i.test(navigator.platform) && navigator.maxTouchPoints > 1);
export const canPwa = () => !isApp() && !window.claude && 'serviceWorker' in navigator && isSecureContext && location.protocol.startsWith('http');
export async function install() { const a = usePwa.getState().ask; if (!a) return; await a.prompt(); const r = await a.userChoice; usePwa.setState({ ask: null, done: r.outcome === 'accepted' }); }
export function startPwa() {
  addEventListener('online', () => usePwa.setState({ off: false })); addEventListener('offline', () => usePwa.setState({ off: true })); if (!canPwa() || import.meta.env.DEV) return; addEventListener('beforeinstallprompt', e => { e.preventDefault(); usePwa.setState({ ask: e as Ask }); }); addEventListener('appinstalled', () => usePwa.setState({ ask: null, done: true }));
  // Une nouvelle version attend que l'utilisateur accepte : rien ne se recharge en plein travail.
  void navigator.serviceWorker.register(new URL('sw.js', document.baseURI)).then(r => { const tell = (w: ServiceWorker) => toast(T('Une nouvelle version de NewLabs est prête.', 'A new version of NewLabs is ready.'), false, { label: T('Recharger', 'Reload'), fn: () => { navigator.serviceWorker.addEventListener('controllerchange', () => location.reload(), { once: true }); w.postMessage('go'); } }); if (r.waiting && navigator.serviceWorker.controller) tell(r.waiting); r.addEventListener('updatefound', () => { const w = r.installing; w?.addEventListener('statechange', () => { if (w.state === 'installed' && navigator.serviceWorker.controller) tell(w); }); }); }).catch(() => {});
}
