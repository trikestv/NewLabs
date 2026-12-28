# Installer et entretenir le serveur NewLabs

Un seul serveur gère les comptes, la communauté, les projets à plusieurs et Premium. Le site, l'application Windows et l'application Android parlent tous à lui. Tout est en JavaScript et tout part d'un fichier : `server.js`. Il faut seulement [Node](https://nodejs.org) 22.13 ou plus récent. Pas de Docker, pas de script à lancer à côté, pas de base de données à installer.

## 1. Installer

1. Prends `server.js` dans la [dernière version](https://github.com/trikestv/NewLabs/releases/latest) et mets-le seul dans un dossier vide du serveur.
2. Lance-le :

   ```sh
   node server.js
   ```

Il télécharge le reste (environ 230 Mo), contrôle son empreinte, pose quatre questions et démarre. Si la machine ne peut pas télécharger, déballe `NewLabs-Serveur.zip` à la main dans ce dossier : c'est la même chose.

### Chez un hébergeur avec un panneau (Pterodactyl et cousins)

Aucun accès à la machine n'est nécessaire, tout se fait dans le panneau.

1. **Démarrage** : image Node 22 ou 24, fichier principal `server.js`. Laisse vides les variables des paquets npm.
2. **Fichiers** (ou WinSCP) : envoie seulement `server.js`, pas le code du dépôt. Il faut environ 800 Mo libres le temps de l'installation, 300 ensuite.
3. **Démarrer**. Le reste se télécharge tout seul. Le port du panneau (`SERVER_PORT`) est pris tout seul aussi.
4. Ouvre `config.json`, apparu dans les fichiers : domaine, pseudo d'administrateur, HTTPS (chapitre 2). Enregistre, puis redémarre.

S'il manque des fichiers, après un transfert coupé par exemple, `server.js` reprend le paquet complet au démarrage, sans toucher à `config.json` ni à `donnees`. Les commandes se tapent dans l'onglet **Console** du panneau : `etat`, `sauvegarde`, `verifie`, `restaure`, `maj`, `stop`.

## 2. Le domaine et le HTTPS

Les comptes exigent le HTTPS : sans lui, le serveur ferme son API et les applications masquent la communauté. Un certificat demande un nom de domaine, pas seulement une adresse IP. Crée un enregistrement DNS `A` qui pointe vers le serveur (ici `193.160.130.52`), puis choisis le `mode` dans `config.json` :

| Mode | Quand | Ce qu'il faut |
| --- | --- | --- |
| `auto` | ta machine à toi, ports 80 et 443 libres | rien d'autre : le certificat [Let's Encrypt](https://letsencrypt.org) est demandé et renouvelé tout seul |
| `duckdns` | **un seul port**, comme `1506`, et pas de nom de domaine à toi | un nom gratuit en `.duckdns.org` et le jeton de ton compte [DuckDNS](https://www.duckdns.org). Le serveur fait pointer le nom vers lui tout seul |
| `cloudflare` | **un seul port** et un nom de domaine à toi, ou port 80 fermé | le domaine géré par Cloudflare (gratuit) et un jeton avec le droit « Zone, DNS, Modifier » sur ce domaine |
| `fichiers` | tu as déjà un certificat | les chemins `certificat` et `cle`. S'ils changent, ils sont relus dans l'heure |
| `proxy` | un proxy HTTPS ou un tunnel est déjà devant | qu'il transmette `X-Forwarded-For`, `X-Forwarded-Proto` et les WebSockets, et accepte des envois de 210 Mo |
| `non` | essai chez soi | la communauté ne marche que sur la machine et son réseau |

Pour `193.160.130.52:1506`, le plus simple est `duckdns`, gratuit :

1. Sur [duckdns.org](https://www.duckdns.org), connecte-toi, choisis un nom (par exemple `newlabs-studio`) et copie le jeton affiché en haut (« token »).
2. Dans `config.json` :

```json
{
  "domaine": "newlabs-studio.duckdns.org",
  "port": 1506,
  "admin": "ton_pseudo",
  "https": { "mode": "duckdns", "jetonDuckdns": "le jeton" }
}
```

3. Redémarre. L'adresse devient `https://newlabs-studio.duckdns.org:1506`.

Si le serveur ne trouve pas sa propre adresse publique, mets-la dans la variable `SERVER_IP`. Avec un nom de domaine à toi, géré par Cloudflare :

```json
{
  "domaine": "studio.exemple.fr",
  "port": 1506,
  "admin": "ton_pseudo",
  "https": { "mode": "cloudflare", "jetonCloudflare": "le jeton" }
}
```

L'adresse devient `https://studio.exemple.fr:1506`. Dans Cloudflare, laisse l'enregistrement `A` en « DNS seulement » (nuage gris) : leur proxy ne laisse pas passer ce port. Ne mets jamais le jeton dans une conversation ni dans le dépôt ; `config.json` n'est lisible que par ton compte, et les variables `DUCKDNS_TOKEN` et `CLOUDFLARE_TOKEN` marchent aussi. Les modes `auto`, `duckdns` et `cloudflare` valent accord avec les [conditions de Let's Encrypt](https://letsencrypt.org/repository/).

## 3. Juste après

1. Ouvre ton adresse et crée tout de suite le compte donné dans `admin` : il devient administrateur.
2. Sur ta propre machine Linux : `sudo node server.js service`. NewLabs démarre avec la machine, sous ton compte et sans droits d'administrateur.
3. Pare-feu, avec `ufw` : `ufw allow OpenSSH`, puis les ports utiles (`80` et `443`, ou le tien), puis `ufw enable`. Autorise SSH **avant** d'activer, sinon tu perds l'accès.
4. Donne l'adresse aux applications : écris-la dans `newlabs.config.json` et pousse, ou crée la variable `NEWLABS_SERVER` du dépôt (GitHub, Settings, Secrets and variables, Actions, Variables). La version suivante de l'exe et de l'APK s'y relie. Personne n'a d'adresse à saisir.

## 4. « Continuer avec Google » et Discord

Facultatif et gratuit. Sans ces clés, les comptes se créent avec un identifiant et un mot de passe. Il faut d'abord le HTTPS du chapitre 2 : Google n'accepte ni adresse IP, ni adresse sans HTTPS.

**Google**

1. Ouvre la [page des identifiants de Google Cloud](https://console.cloud.google.com/apis/credentials) et crée un projet.
2. Écran de consentement : type « Externe », nom « NewLabs », ton adresse e-mail. N'ajoute aucune autorisation : NewLabs ne demande que le nom et la photo.
3. « Créer des identifiants », « ID client OAuth », type « Application Web ». Dans « URI de redirection autorisés », colle l'adresse de retour affichée par NewLabs dans **Administration, Réglages**. Elle doit être identique, port compris.
4. Dans « Audience », passe l'application « En production ».

**Discord**

1. Ouvre les [applications Discord](https://discord.com/developers/applications), « New Application », nom « NewLabs ».
2. Onglet « OAuth2 » : ajoute l'adresse de retour affichée par NewLabs dans « Redirects », puis copie « Client ID » et « Client Secret ».

Colle ensuite les deux clés de chaque service dans **Administration, Réglages, Connexion par Google et Discord**. Le bouton apparaît tout de suite. Ces clés restent sur ton serveur : ne les mets jamais dans le dépôt ni dans une conversation.

NewLabs ne reçoit ni mot de passe ni adresse e-mail. La connexion s'ouvre dans le vrai navigateur, jamais dans une fenêtre de l'application.

## Tous les jours

`server.js` surveille le serveur : s'il s'arrête, il repart ; s'il ne répond plus, il est relancé. Chaque nuit à 4 h, il fait une sauvegarde complète.

| Commande | Effet |
| --- | --- |
| `node server.js etat` | serveur, HTTPS, disque, dernière sauvegarde |
| `node server.js sauvegarde` | sauvegarde maintenant, sans arrêt |
| `node server.js verifie` | relit la dernière sauvegarde et contrôle qu'il ne manque aucun fichier |
| `node server.js restaure [dossier]` | remet une sauvegarde ; les données présentes sont mises de côté dans `avant-restauration-…` |
| `node server.js maj` | sauvegarde, prend la dernière version, redémarre. Si elle ne démarre pas, l'ancienne revient avec ses données |
| `node server.js config` | repose les questions |

Dans la console d'un hébergeur, tape simplement `etat`, `sauvegarde`, `verifie`, `restaure`, `maj` ou `stop`. Le journal est dans `journal/`, un fichier par jour, quatorze jours gardés. L'onglet **Administration** de la communauté montre aussi l'état, les erreurs, le stockage, les membres, les signalements, les virements et le journal des décisions.

## `config.json`

| Réglage | Rôle | Défaut |
| --- | --- | --- |
| `domaine`, `port`, `admin`, `https` | voir plus haut | port `443` en HTTPS, `8787` sinon |
| `donnees` | base, fichiers envoyés, certificat | `donnees` |
| `sauvegarde.dossier`, `sauvegarde.heure` | où et quand | `sauvegardes`, `4` |
| `espaceParCompteMo` | espace en ligne d'un compte gratuit | `2000` |
| `miseAJourAuto` | prend la nouvelle version une minute après le démarrage et après la sauvegarde de nuit | `true` |

Une variable d'environnement passe avant le fichier : `NEWLABS_DOMAINE`, `PORT` ou `SERVER_PORT`, `NEWLABS_ADMIN`, `NEWLABS_HTTPS`, `NEWLABS_DATA`, `CLOUDFLARE_TOKEN`.

## Sauvegardes et restauration

- Une sauvegarde contient la base, tous les fichiers envoyés et le secret des liens privés. Les 14 dernières bases sont gardées ; un fichier déjà copié n'est pas recopié.
- **Copie le dossier `sauvegardes` sur une autre machine** : sur le même disque, il ne protège pas d'une panne de disque. Il contient des données personnelles, garde-le privé.
- Nouvelle machine : installe comme au début, copie le dossier et `config.json`, puis `node server.js restaure /chemin/du/dossier`.

Les migrations de la base se font seules au démarrage, chacune en une transaction (`apps/server/src/db.js`). Une base plus récente que le programme est refusée au lieu d'être abîmée.

## Premium : payé par virement, sans frais

Aucun prestataire de paiement et aucune commission : l'acheteur fait un virement sur ton compte, avec un QR code ou en recopiant l'IBAN. La contrepartie : rien n'est prélevé tout seul, et c'est toi qui confirmes l'arrivée de l'argent.

1. **Statut.** Vendre demande un statut (micro-entreprise ou société), un médiateur de la consommation et des conditions de vente relues. Vérifie aussi que ta banque accepte des encaissements professionnels sur ce compte.
2. Administration, **Réglages** : titulaire, IBAN, puis ton mot de passe NewLabs pour confirmer. Remplis le vendeur, et ouvre les ventes.
3. À chaque commande, l'acheteur reçoit une référence unique (`NL` suivi de huit caractères). Quand il annonce son virement, tu es prévenu.
4. Administration, **Ventes, Virements** : touche « Reçu » quand l'argent est là, ou « Vérifier avec un relevé » et donne l'export de ta banque (CSV, OFX ou CAMT.053). Le relevé est lu dans ton navigateur et n'est envoyé nulle part.

Une commande sans nouvelles s'efface après 7 jours, un virement annoncé après 30. L'acheteur est prévenu 7 jours avant la fin de sa période, puis la veille, et garde 3 jours de battement. Il a 14 jours pour renoncer : la période est retirée et l'achat passe dans « À rembourser ». Les droits sont vérifiés par le serveur, jamais par l'application.

## Quand ça ne marche pas

| Symptôme | Cause probable |
| --- | --- |
| « Pas de certificat : Let's Encrypt n'a pas pu joindre… » | le domaine ne pointe pas ici, ou le port 80 est fermé par l'hébergeur : prends le mode `duckdns` ou `cloudflare` |
| « DuckDNS refuse ce nom ou ce jeton » | le jeton n'est pas celui du compte qui possède ce nom |
| « redirect_uri_mismatch » chez Google | l'adresse de retour n'est pas exactement celle d'Administration, Réglages : `https`, nom, port et fin compris |
| « Cloudflare refuse ce jeton » | il lui manque « Zone, DNS, Modifier », ou il vise un autre domaine |
| « Le port 80 ne s'ouvre pas » | un autre site l'occupe : mode `proxy`, `duckdns` ou `cloudflare` ; droits manquants : `sudo node server.js service` |
| « Il manque des fichiers du programme » | un `server.js` d'avant la 3.7 : remplace-le par celui de la dernière version, il reprend le reste |
| « Plus de place sur le disque » | agrandis le disque du serveur, ou efface `.ancien` (la version d'avant) |
| La communauté n'apparaît pas dans l'application | `NEWLABS_SERVER` absent à la compilation, ou adresse sans HTTPS |
| « momentanément indisponible » | serveur arrêté : `node server.js etat`, puis `journal/` |
| Virement reçu mais Premium absent | il attend ta confirmation dans Administration, Ventes |

Chaque version est installée sur une machine neuve avant d'être publiée, avec Pebble, l'autorité d'essai de Let's Encrypt (`.github/workflows/serveur.yml`).
