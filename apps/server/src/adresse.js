// L'adresse sécurisée, activée depuis l'administration : un nom gratuit DuckDNS et son jeton suffisent. Sans elle, aucun navigateur ne laisse le site utiliser le micro.
// Ici, on vérifie la demande et on la passe au programme principal (lance.js), qui obtient le certificat puis redémarre le serveur. Le jeton ne revient jamais dans une réponse.
const MIN = 60e3;
/** Une adresse IPv4 que tout Internet peut joindre. */
export const publique = ip => /^\d{1,3}(\.\d{1,3}){3}$/.test(ip ?? '') && ip.split('.').every(n => +n < 256) && !/^(0|10|127|169\.254|192\.168|172\.(1[6-9]|2\d|3[01])|100\.(6[4-9]|[7-9]\d|1[01]\d|12[0-7]))\./.test(ip);
export function makeAdresse({ on, A, base, active, passe, prouve, tools }) {
  const { admin, limit, bad, log, str } = tools; let x = { st: 'non', pas: '', msg: '' };
  on('GET', '/admin/adresse', ({ u }) => { admin(u); return { base: active ? base : '', active, possible: !!passe, ...x }; }, A);
  on('POST', '/admin/adresse', async ({ u, b, token }) => {
    admin(u); limit('p:' + u.id, 6, 60 * MIN); await prouve(u, b.pass, token); if (!passe) bad('Ce serveur n’a pas été lancé avec server.js : règle son adresse dans config.json.'); if (x.st === 'cours') bad('C’est déjà en cours.');
    const nom = str(b.nom, 100).trim().toLowerCase().replace(/^https?:\/\//, '').replace(/[/:].*$/, '').replace(/\.duckdns\.org$/, ''), jeton = str(b.jeton, 100).trim(), ip = str(b.ip, 40); if (!/^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$/.test(nom)) bad('Ce nom n’est pas celui de DuckDNS : des lettres, des chiffres et des tirets.'); if (!/^[a-z0-9-]{8,80}$/i.test(jeton)) bad('Le jeton est la longue suite de lettres et de chiffres en haut de duckdns.org (« token »).');
    x = { st: 'cours', pas: 'nom', msg: '' }; log(u.id, 'adresse sécurisée', nom + '.duckdns.org'); passe({ https: { domaine: nom + '.duckdns.org', jeton, ip: publique(ip) ? ip : '' } }); return { ok: true };
  }, A);
  /** Ce que dit le programme principal pendant qu'il travaille. */ return m => { x = { st: 'non', pas: '', msg: '', ...m }; };
}
