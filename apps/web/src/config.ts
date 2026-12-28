// Adresse du serveur NewLabs : comptes, communauté, Premium. Elle vient d'un seul endroit, `newlabs.config.json` à la racine, ou de la variable NEWLABS_SERVER à la compilation. Rien dans l'interface ne la montre ni ne la demande.
/** Une adresse en « http:// » convient aussi : tout y passe alors par le canal chiffré de NewLabs (lien.ts). */
export function usable(u: string): string { try { const x = new URL(u); return x.protocol === 'https:' || x.protocol === 'http:' ? x.origin : ''; } catch { return ''; } }
const app = typeof window !== 'undefined' && !!((window as any).__TAURI__ || (window as any).NewLabsAndroid), ou = typeof location === 'undefined' ? null : location;
/** Une page web en HTTPS n'a pas le droit d'appeler du « http:// » ; et le site ouvert sur sa propre machine, pour développer, ne parle pas au vrai serveur. */
const permise = (u: string) => (!ou ? u : /^(localhost|127\.0\.0\.1)$/.test(ou.hostname) && !/^https?:\/\/(localhost|127\.)/.test(u) ? '' : ou.protocol === 'https:' && !app && u.startsWith('http:') ? '' : u);
/** Version d'essai d'Android seulement : l'essai automatique y met son propre serveur. La version publiée répond toujours vide. */
const essai = usable((typeof window !== 'undefined' && (window as any).NewLabsAndroid?.serveurEssai?.()) || '');
export const SERVER = essai || (typeof __SERVER__ === 'string' ? permise(usable(__SERVER__)) : '');
/** Clé du serveur, facultative (`cle` dans newlabs.config.json). Avec elle, personne ne peut se faire passer pour lui, même à la toute première connexion. */
export const CLE = typeof __CLE__ === 'string' ? __CLE__ : '';
