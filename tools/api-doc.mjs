// Écrit docs/API.md à partir des routes réelles du serveur : node tools/api-doc.mjs [--verifie]
import fs from 'node:fs'; import os from 'node:os'; import path from 'node:path'; import { start } from '../apps/server/src/main.mjs'; import { DOC } from '../apps/server/src/doc.mjs';
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'nl-')), S = await start({ dir, port: 0, host: '127.0.0.1', quiet: true }), R = S.api.routes; await S.close(); fs.rmSync(dir, { recursive: true, force: true });
const oubli = R.filter(r => !DOC[r]), trop = Object.keys(DOC).filter(k => !R.includes(k)); if (oubli.length || trop.length) { console.error('Sans description :', oubli, 'En trop :', trop); process.exit(1); }
const G = {}; for (const r of R) (G[DOC[r][0]] ??= []).push(r); const O = ['Service', 'Comptes', 'Mon compte', 'Fichiers', 'Profils', 'Publications', 'Playlists', 'Messages', 'Notifications', 'Groupes', 'Défis', 'Projets en ligne', 'Partage', 'Premium', 'Modération', 'Administration'];
const T = `# API NewLabs, version 1

Fichier écrit par \`node tools/api-doc.mjs\` à partir des routes du serveur. La même description existe au format OpenAPI : \`GET /api/v1/openapi.json\`.

- **Adresse :** \`https://ton-domaine/api/v1\`. Le site, l'application Windows et l'application Android passent tous par là, vers une seule base.
- **Format :** JSON dans les deux sens, sauf l'envoi d'un fichier (corps brut). Dates en millisecondes, prix en centimes.
- **Compte :** \`Authorization: Bearer <jeton>\`. Le jeton vient de l'inscription ou de la connexion. Il expire après 60 jours sans usage et se révoque appareil par appareil. Seule son empreinte est gardée.
- **Erreurs :** \`{ "erreur": "message lisible" }\` avec le code HTTP. 400 demande refusée, 401 connexion nécessaire, 402 droit absent de la formule (\`droit\`, \`premium\`), 403 interdit, 404 introuvable, 413 trop lourd, 426 connexion non sécurisée, 429 trop de demandes.
- **Versions :** un changement incompatible sortirait sous \`/api/v2\`, à côté. Les ajouts restent dans \`v1\`. L'ancienne adresse sans numéro, \`/api\`, répond comme \`v1\`.
- **Direct :** WebSocket sur \`/ws\`. Premier message : \`{ "t": "auth", "token": "…" }\`. Le serveur envoie ensuite \`notif\`, \`message\`, et pour un projet ouvert \`ops\`, \`la\`, \`ici\`, \`dit\`, \`son\`.

${O.map(g => `## ${g}\n\n| Route | Compte | Rôle | Corps ou paramètres |\n| --- | --- | --- | --- |\n` + (G[g] ?? []).map(r => { const [, d, b] = DOC[r], a = S.api.auths.has(r); return `| \`${r}\` | ${a ? 'oui' : 'non'} | ${d} | ${b ?? ''} |`; }).join('\n')).join('\n\n')}
`;
if (process.argv.includes('--verifie')) { if (fs.readFileSync('docs/API.md', 'utf8') !== T) { console.error('docs/API.md n’est plus à jour : lance node tools/api-doc.mjs'); process.exit(1); } } else { fs.mkdirSync('docs', { recursive: true }); fs.writeFileSync('docs/API.md', T); } console.log(R.length, 'routes'); process.exit(0);
