# Serveur NewLabs

Comptes, publications, messages, communautés, défis, projets à plusieurs, offres, Premium et modération. Un seul programme Node, une base SQLite, un dossier de fichiers. Il sert aussi le site.

Sans lui, le studio marche quand même et la communauté n'apparaît pas. S'il tombe en panne, l'application le dit et se rebranche toute seule.

## Lancer

**En ligne**, sur un vrai serveur : `node server.js`, à la racine. Pas à pas : [docs/LANCER_LE_SERVEUR.md](../../docs/LANCER_LE_SERVEUR.md). Tous les réglages : [docs/SERVEUR.md](../../docs/SERVEUR.md).

**Sur ta machine**, pour développer (Node 22.13 ou plus) :

```sh
npm install && npm run build
NEWLABS_ADMIN=ton_pseudo npm start -w @newlabs/server     # http://localhost:8787
```

Le compte créé avec le pseudo de `NEWLABS_ADMIN` est administrateur. Hors de la machine et du réseau local, l'API exige le HTTPS ou le canal chiffré (`src/canal.js`).

L'API est décrite dans [docs/API.md](../../docs/API.md), écrite à partir des routes : `node tools/api-doc.mjs` la refait.

## Réglages

`server.js` les remplit à partir de `config.json`. Pour lancer `src/main.js` seul :

| Variable | Rôle | Défaut |
| --- | --- | --- |
| `PORT`, `HOST` | port et adresse d'écoute | `8787`, `0.0.0.0` |
| `NEWLABS_DATA` | base, fichiers, sauvegardes | `./donnees` |
| `NEWLABS_SITE` | site compilé | `apps/web/dist` |
| `NEWLABS_ADMIN` | pseudo administrateur, à l'inscription | vide |
| `NEWLABS_PROXY` | `1` si un proxy ajoute `X-Forwarded-For` | `0` |
| `NEWLABS_QUOTA_MO` | espace par compte, en Mo | `2000` |
| `NEWLABS_ORIGINS` | autres sites autorisés à appeler l'API, séparés par des virgules | vide |
| `NEWLABS_NAME` | nom affiché | `NewLabs` |
| `NEWLABS_URL` | adresse publique | vide |
| `NEWLABS_CERT`, `NEWLABS_CLE` | certificat et clé, pour servir en HTTPS | vide |
| `NEWLABS_HTTP` | `1` pour accepter les comptes sans HTTPS. Les mots de passe passent alors en clair : seulement pour un essai | `0` |

## Données

- `donnees/newlabs.db` : la base. `donnees/fichiers` : sons, images, vidéos. `donnees/sauvegardes` : une copie de la base par jour, sept jours gardés. Pour tout sauver, fichiers compris : `node server.js sauvegarde`.
- `donnees/secret` signe les liens privés, `donnees/canal.json` est la clé du canal chiffré. Ne les partage pas. Ils suivent les sauvegardes.
- Pas d'e-mail demandé : un compte perdu se récupère avec un des six codes de secours donnés à l'inscription.

## Sécurité

- Mots de passe hachés avec scrypt, jetons de session hachés dans la base, sessions révocables.
- Le type d'un fichier est lu dans son contenu. Un fichier non public n'est servi qu'avec un lien signé, valable quelques heures.
- Limites de débit par adresse et par compte, quota par compte, origines vérifiées, tailles bornées.
- Signalements, contenu caché ou supprimé, comptes suspendus, journal des décisions. Export et suppression du compte depuis les réglages.

## Ce qu'il ne fait pas

- Les offres entre membres restent gratuites ou « sur demande » : NewLabs n'encaisse rien pour elles. Seul Premium se paie, par virement, et reste fermé sans IBAN ni vendeur déclaré.
- Pas de conversion audio ni vidéo : le fichier envoyé est servi tel quel.
- Avant d'ouvrir à tout le monde, ajoute tes mentions légales et l'adresse de contact de la modération.

## Tester

`npm test -w @newlabs/server`

| Fichier | Rôle |
| --- | --- |
| `../../server.js` | point d'entrée : va chercher le programme s'il manque, met à jour, revient en arrière |
| `src/lance.js` | surveille le serveur, certificat, sauvegardes de nuit, journal, commandes |
| `src/certificat.js` | certificat Let's Encrypt (ACME), preuve par le port 80, par DuckDNS ou par Cloudflare |
| `src/adresse.js` | adresse sécurisée activée depuis l'administration |
| `src/reglages.js` | `config.json` et questions du premier lancement |
| `src/main.js` | site, API et direct |
| `src/abo.js`, `src/virement.js` | formules, droits, codes, commandes et virements |
| `src/outils.js` | sauvegarde, vérification, restauration |
