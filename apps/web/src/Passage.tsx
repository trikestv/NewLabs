// Le site a une nouvelle adresse, sécurisée : un navigateur range les projets par adresse, il faut donc les emmener. L'ancienne page ouvre une petite fenêtre sur la nouvelle et lui donne tout, morceau par morceau. Rien ne passe par le serveur.
import { useEffect, useRef, useState } from 'react'; import { brut, db, persistent, type Magasin } from './db.ts'; import { Logo } from './icons.tsx'; import { nb, T } from './store.ts';
const meta = (n: string) => document.querySelector(`meta[name=${n}]`)?.getAttribute('content') ?? '';
/** Adresse sécurisée, si cette page est servie par l'ancienne. */ export const VERS = meta('nl-sur'), ARRIVEE = location.pathname === '/passage', ICI = !!VERS || ARRIVEE;
type Mot = { nl: 'pret' | 'ok' | 'non' | 'fini' } | { nl: 'pose'; s: Magasin; k: IDBValidKey; v: any } | { nl: 'fin' };
/** Dans l'ordre : les sons avant les projets qui s'en servent. */ const ORDRE: Magasin[] = ['samples', 'lib', 'titres', 'ver', 'rec', 'kv', 'projects'];
/** Ces notes parlent de l'ancienne adresse. */ const laisse = (s: Magasin, k: IDBValidKey) => s === 'kv' && /^(canal:|serveur$)/.test(String(k)), tampons = (v: any) => (v?.ch && Array.isArray(v.ch) ? [...new Set(v.ch.map((c: Float32Array) => c.buffer))] as ArrayBuffer[] : []);

export function Passage() { useEffect(() => { document.getElementById('spl')?.remove(); document.title = 'NewLabs'; }, []); return <main className="filet passe"><Logo s={48} />{ARRIVEE ? <Arrivee /> : <Depart />}</main>; }

function Depart() {
  const [n, setN] = useState<{ p: number; s: number } | null>(null), [x, setX] = useState(0), [st, setSt] = useState<'attend' | 'bloque' | 'passe' | 'coupe'>('attend'), vit = useRef(false), aller = () => { try { localStorage.setItem('nl-passe', VERS); } catch { /* elle redemandera */ } location.replace(VERS + '/#projets'); };
  useEffect(() => { void (async () => { const p = (await db.projects().catch(() => [])).length, s = (await db.all('lib').catch(() => [])).length + (await db.all('titres').catch(() => [])).length, j = (await brut.cles('kv').catch(() => [])).some(k => String(k).startsWith('jeton:')); if (!persistent || (!p && !s && !j)) { location.replace(VERS + '/' + location.hash); return; } setN({ p, s }); })(); }, []);
  const part = () => {
    if (vit.current) return; const w = window.open(VERS + '/passage', 'nl-passage', 'popup,width=460,height=420'); if (!w) { setSt('bloque'); return; } vit.current = true; setSt('passe'); setX(0); let suite: ((ok: boolean) => void) | null = null, pret: (() => void) | null = null, fini: (() => void) | null = null; const dit = (m: Mot, t: Transferable[] = []) => w.postMessage(m, VERS, t);
    const ecoute = (e: MessageEvent<Mot>) => { if (e.origin !== VERS || e.source !== w) return; const m = e.data?.nl; if (m === 'pret') pret?.(); else if (m === 'ok' || m === 'non') suite?.(m === 'ok'); else if (m === 'fini') fini?.(); }; addEventListener('message', ecoute);
    const ferme = new Promise<never>((_, non) => { const i = setInterval(() => { if (w.closed) { clearInterval(i); setTimeout(() => non(new Error('fermée')), 400); } }, 300); }); ferme.catch(() => {});
    void Promise.race([ferme, (async () => {
      await new Promise<void>(r => { pret = r; }); const L: [Magasin, IDBValidKey][] = []; for (const s of ORDRE) for (const k of await brut.cles(s)) if (!laisse(s, k)) L.push([s, k]);
      for (let i = 0; i < L.length; i++) { const [s, k] = L[i], v = await brut.lit(s, k); if (v !== undefined && v !== null) { const r = new Promise<boolean>(ok => { suite = ok; }); dit({ nl: 'pose', s, k: s === 'kv' && k === 'jeton:' + location.origin ? 'jeton:' + VERS : k, v }, tampons(v)); if (!(await r)) throw new Error('refusé'); } setX((i + 1) / L.length); }
      const f = new Promise<void>(r => { fini = r; }); dit({ nl: 'fin' }); await f;
    })()]).then(aller, () => setSt('coupe')).finally(() => { vit.current = false; removeEventListener('message', ecoute); });
  };
  if (!n) return null; const quoi = [n.p && T(`${nb(n.p)} projet${n.p > 1 ? 's' : ''}`, `${nb(n.p)} project${n.p > 1 ? 's' : ''}`), n.s && T(`${nb(n.s)} son${n.s > 1 ? 's' : ''}`, `${nb(n.s)} sound${n.s > 1 ? 's' : ''}`)].filter(Boolean).join(T(' et ', ' and '));
  return <><h1>{T('Le micro marche maintenant sur le site', 'The microphone now works on the site')}</h1><p>{T('NewLabs a une nouvelle adresse, sécurisée. ', 'NewLabs has a new, secure address. ')}{quoi ? T(`Emmène ce que tu as fait ici : ${quoi}, avec tes réglages.`, `Bring what you made here: ${quoi}, with your settings.`) : T('Ta connexion et tes réglages te suivent.', 'Your sign-in and settings come with you.')}</p>
    {st === 'passe' ? <div className="pasp" role="progressbar" aria-label={T('Passage en cours', 'Moving')} aria-valuenow={Math.round(x * 100)} aria-valuemin={0} aria-valuemax={100}><i style={{ width: x * 100 + '%' }} /></div> : <div className="rowb"><button className="btn" onClick={part}>{st === 'attend' ? T('Continuer', 'Continue') : T('Réessayer', 'Try again')}</button><a className="btn gh" href={VERS + '/'}>{T('Y aller sans mes projets', 'Go without my projects')}</a></div>}
    <p role="status">{st === 'passe' ? T('Garde la petite fenêtre ouverte, elle se ferme toute seule.', 'Keep the small window open, it closes by itself.') : st === 'bloque' ? T('Ton navigateur a bloqué la petite fenêtre. Autorise-la pour ce site, puis réessaie.', 'Your browser blocked the small window. Allow it for this site, then try again.') : st === 'coupe' ? T('Le passage s’est arrêté. Rien n’est perdu : tes projets sont toujours ici.', 'The move stopped. Nothing is lost: your projects are still here.') : T('Tes projets restent aussi sur cette page.', 'Your projects also stay on this page.')}</p></>;
}

function Arrivee() {
  const [n, setN] = useState(0), [e, setE] = useState(false);
  useEffect(() => { const o = window.opener as Window | null, d = meta('nl-depuis').split(' ').filter(Boolean); if (!o || !d.length) { location.replace('/'); return; }
    const ecoute = async (m: MessageEvent<Mot>) => { if (m.source !== o || !d.includes(m.origin)) return; const x = m.data, dit = (nl: 'ok' | 'non' | 'fini') => o.postMessage({ nl }, m.origin); if (x?.nl === 'pose' && ORDRE.includes(x.s)) { try { await brut.pose(x.s, x.k, x.v); if (!persistent) throw 0; setN(v => v + 1); dit('ok'); } catch { setE(true); dit('non'); } } else if (x?.nl === 'fin') { dit('fini'); setTimeout(() => close(), 300); } };
    addEventListener('message', ecoute); void navigator.storage?.persist?.().catch(() => {}); /* « prête » ne dit rien de secret, et l'ancienne page a plusieurs adresses possibles */ o.postMessage({ nl: 'pret' }, '*'); return () => removeEventListener('message', ecoute); }, []);
  return <><h1>{T('NewLabs reçoit tes projets', 'NewLabs is receiving your projects')}</h1><p role="status">{e ? T('Il n’y a plus assez de place sur cet appareil. Fais de la place, puis réessaie.', 'There is not enough space on this device. Free some up, then try again.') : T(`Laisse cette fenêtre ouverte. ${nb(n)} élément${n > 1 ? 's' : ''} reçu${n > 1 ? 's' : ''}.`, `Keep this window open. ${nb(n)} item${n === 1 ? '' : 's'} received.`)}</p></>;
}
