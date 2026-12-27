// Adresse du serveur NewLabs : comptes, communauté, Premium. Elle vient d'un seul endroit, `newlabs.config.json` à la racine, ou de la variable NEWLABS_SERVER à la compilation. Rien dans l'interface ne la montre ni ne la demande.
/** Une adresse publique sans HTTPS est refusée : un mot de passe ou un jeton y passerait en clair. Elle compte alors comme « pas configurée ». */
export function usable(u: string): string { try { const x = new URL(u); if (x.protocol === 'https:') return x.origin; return x.protocol === 'http:' && /^(localhost|127\.|10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.|\[::1\])/.test(x.hostname) ? x.origin : ''; } catch { return ''; } }
export const SERVER = typeof __SERVER__ === 'string' ? usable(__SERVER__) : '';
