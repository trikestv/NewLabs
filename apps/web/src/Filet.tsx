// Filet de sécurité : si l'affichage plante, la personne garde son projet et sait quoi faire, au lieu d'une page vide.
import { Component, type ReactNode } from 'react'; import * as A from './store.ts'; import { get, T } from './store.ts'; import { Logo } from './icons.tsx';
export class Filet extends Component<{ children: ReactNode }, { e: Error | null }> {
  state = { e: null as Error | null }; static getDerivedStateFromError(e: Error) { return { e }; }
  componentDidCatch(e: Error) { console.error(e); try { A.stopAll(); } catch { /* le son est peut-être déjà arrêté */ } void A.save().catch(() => {}); }
  render() {
    const { e } = this.state, p = get().project; if (!e) return this.props.children;
    return <main className="filet"><Logo s={48} /><h1>{T('L’affichage s’est arrêté', 'The display stopped')}</h1><p>{p ? T(`« ${p.name} » est enregistré. Recharge la page pour le retrouver.`, `“${p.name}” is saved. Reload the page to get it back.`) : T('Recharge la page pour continuer. Tes projets sont enregistrés.', 'Reload the page to continue. Your projects are saved.')}</p><div className="rowb"><button className="btn" onClick={() => location.reload()}>{T('Recharger', 'Reload')}</button>{p && <button className="btn gh" onClick={() => void A.saveFile(p.name + '.newlabs', A.projectFile(), 'application/zip')}>{T('Enregistrer le projet dans un fichier', 'Save the project to a file')}</button>}<button className="btn gh" onClick={() => { location.hash = 'accueil'; location.reload(); }}>{T('Revenir à l’accueil', 'Back to home')}</button></div><details><summary>{T('Détail technique', 'Technical detail')}</summary><pre className="mono">{__VERSION__ + '\n' + (e.stack ?? e.message)}</pre></details></main>;
  }
}
