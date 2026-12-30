# API NewLabs, version 1

Fichier écrit par `node tools/api-doc.mjs` à partir des routes du serveur. La même description existe au format OpenAPI : `GET /api/v1/openapi.json`.

- **Adresse :** `https://ton-domaine/api/v1`, ou `http://adresse:port/api/v1` par le canal chiffré. Le site, l'application Windows et l'application Android passent tous par là, vers une seule base.
- **Format :** JSON dans les deux sens, sauf l'envoi d'un fichier (corps brut). Dates en millisecondes, prix en centimes.
- **Compte :** `Authorization: Bearer <jeton>`. Le jeton vient de l'inscription ou de la connexion. Il expire après 60 jours sans usage et se révoque appareil par appareil. Seule son empreinte est gardée.
- **Erreurs :** `{ "erreur": "message lisible" }` avec le code HTTP. 400 demande refusée, 401 connexion nécessaire, 402 droit absent de la formule (`droit`, `premium`), 403 interdit, 404 introuvable, 413 trop lourd, 426 demande hors du canal chiffré, 429 trop de demandes.
- **Versions :** un changement incompatible sortirait sous `/api/v2`, à côté. Les ajouts restent dans `v1`. L'ancienne adresse sans numéro, `/api`, répond comme `v1`.
- **Sans HTTPS :** les mêmes routes passent par un canal chiffré, `POST /api/v1/canal` (`apps/server/src/canal.js`, `apps/web/src/enveloppe.ts`). Ouverture : l'appareil envoie `{ "e": "clé publique X25519 jetable" }` et reçoit `{ id, s, e, ok }` : numéro de session, clé fixe du serveur, clé jetable du serveur, et le sceau qui prouve que le serveur possède bien sa clé fixe. Les deux clés de session sortent de HKDF-SHA256. Chaque demande va à `/api/v1/canal/<id>`, scellée par ChaCha20-Poly1305 avec un numéro qui ne sert qu'une fois ; la réponse est scellée de la même façon. En clair, seuls `/health` et les fichiers à lien signé répondent, le reste donne 426. Le direct y passe par `/direct`, une demande qui attend 25 secondes au plus.
- **Direct :** WebSocket sur `/ws`. Premier message : `{ "t": "auth", "token": "…" }`. Le serveur envoie ensuite `notif`, `message`, et pour un projet ouvert `ops`, `la`, `ici`, `dit`, `son`.

## Service

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /health` | non | État du service, genres, licences, annonce. `ferme: true` : adresse sans HTTPS, il faut passer par le canal chiffré ; `canal` est la clé publique du serveur. |  |
| `GET /openapi.json` | non | Cette description, au format OpenAPI 3.1. |  |

## Comptes

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `POST /auth/signup` | non | Crée un compte. Renvoie un jeton et six codes de secours, montrés une seule fois. | `handle`, `name`, `pass` (10 caractères au moins), `age: true` (15 ans ou plus) |
| `GET /auth/libre/:h` | non | Cet identifiant est-il libre ? |  |
| `POST /auth/login` | non | Connexion. Renvoie un jeton. | `handle`, `pass` |
| `POST /auth/recover` | non | Nouveau mot de passe avec un code de secours. Déconnecte tous les appareils. | `handle`, `code`, `pass` |
| `POST /auth/logout` | oui | Révoque le jeton utilisé. |  |
| `POST /auth/externe` | non | Commence une connexion par Google ou Discord. Renvoie `id`, `cle` (à garder dans l’application), `code` à montrer et `url` à ouvrir dans le navigateur. Valable dix minutes. | `par` (`google`, `discord`), `mode` (`entrer`, `lier`, `confirme`) |
| `GET /auth/externe/:par/aller` | non | Page du navigateur : mène chez Google ou Discord, après comparaison du code si l’application est sur un autre réseau. | `?d=` |
| `GET /auth/externe/:par/retour` | non | Page où Google ou Discord renvoie la personne. À déclarer chez eux comme adresse de redirection. |  |
| `POST /auth/externe/etat` | non | Où en est la connexion : `attente`, `nouveau` (il reste à choisir son nom), `pret` (avec le jeton), `lie`, `confirme`, `refuse`. | `id`, `cle` |
| `POST /auth/externe/cree` | non | Termine un nouveau compte ouvert par Google ou Discord. Renvoie un jeton. | `id`, `cle`, `handle`, `name`, `photo` (garder celle du service), `age: true` |

## Mon compte

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /me/connexions` | oui | Services reliés à mon compte, et s’il a un mot de passe. |  |
| `DELETE /me/connexions/:par` | oui | Délie Google ou Discord. Refusé si c’est le seul moyen d’entrer. | `pass` |
| `GET /me` | oui | Mon profil, mes compteurs, ma formule et mes droits. |  |
| `PATCH /me` | oui | Modifie mon profil ou mes préférences de visibilité. | `name`, `bio`, `links[]`, `avatar`, `cover` (identifiants de fichiers), `prefs { msg, stats, notifs, recherche, listes }` |
| `POST /me/pass` | oui | Change le mot de passe, ou en choisit un premier, et déconnecte les autres appareils. | `old` (inutile après une confirmation par Google ou Discord), `pass` |
| `POST /me/codes` | oui | Six nouveaux codes de secours. | `pass` |
| `GET /me/presets` | oui | Mes presets, réglages prêts et effets de pistes, partagés entre le site, l’application et le plugin. `x` est nul si `rev` est déjà le bon. | `?rev=` dernier numéro connu |
| `PUT /me/presets` | oui | Remplace le document. Refusé (`ok: false`) si un autre appareil a écrit entre-temps : relire, réunir, renvoyer. | `rev` numéro lu, `x` document JSON, 1,5 Mo au plus |
| `GET /me/sessions` | oui | Appareils connectés. |  |
| `DELETE /me/sessions/:id` | oui | Déconnecte un appareil. |  |
| `GET /me/export` | oui | Toutes mes données, en JSON. |  |
| `GET /me/stats` | oui | Mes statistiques sur 30 jours. |  |
| `GET /me/stats/detail` | oui | Mes statistiques sur un an, morceau par morceau. Droit `stats`. |  |
| `POST /me/epingle` | oui | Épingle un de mes morceaux en haut de mon profil. Droit `epingle`. | `post` (ou `null` pour retirer) |
| `DELETE /me` | oui | Supprime le compte, ses contenus et ses fichiers, et arrête l’abonnement. | `pass` |

## Mes projets

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /me/projets` | oui | Mes projets synchronisés, sans leur contenu : `L[] { id, name, rev, maj, jete, fin }`, place prise et place permise, en octets. `jete` : date de mise à la corbeille. `fin` : effacé pour de bon. |  |
| `GET /me/projets/:id` | oui | Un de mes projets, en entier. |  |
| `PUT /me/projets/:id` | oui | Enregistre un projet. Refusé (`ok: false`) si un autre appareil a écrit entre-temps : relire, décider, renvoyer. `manque` : les sons cités que le compte n’a pas. | `rev` dernier numéro connu (0 : nouveau), `doc` le projet, 12 Mo au plus, `jete` date de mise à la corbeille |
| `DELETE /me/projets/:id` | oui | Efface un projet pour de bon, avec les sons qui ne servent qu’à lui. Les autres appareils l’effacent aussi. | `?rev=` dernier numéro connu |
| `POST /me/sons/manque` | oui | Parmi ces sons, ceux que le compte n’a pas encore. | `ids[]` |
| `POST /me/sons/liens` | oui | Liens de lecture de mes sons, valables au moins six heures. | `ids[]` |
| `PUT /me/sons/:sid` | oui | Range un son déjà envoyé (`POST /files?kind=audio&pour=projets`) sous son nom dans mes projets. | `file` identifiant du fichier |

## Fichiers

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `POST /files` | oui | Envoie un fichier, en corps brut. Le type réel est lu dans son contenu ; une archive est contrôlée. Une image PNG ou JPEG de plus de 1 Mo est convertie en WebP, à 1600 px au plus. | `?kind=audio\|image\|video\|fichier` |
| `GET /files/:id` | non | Lit un fichier. S’il n’est pas public, il faut le lien signé reçu dans une réponse (`e`, `s`). Lecture partielle acceptée. |  |

## Profils

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /users` | non | Cherche des artistes, ou en propose. | `?q=` |
| `GET /users/:h` | non | Profil public. |  |
| `GET /users/:h/:k` | non | Liste `abonnes` ou `suivis`, si la personne la laisse visible. |  |
| `POST /users/:h/follow` | oui | Suit, ou ne suit plus. | `on` |
| `POST /users/:h/block` | oui | Bloque, ou débloque. | `on` |

## Publications

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /feed` | non | Fil. | `?mode=nouveautes\|tendances\|populaires\|suivis\|pour-toi\|gardes`, `q`, `genre`, `tag`, `kind`, `groupe`, `par`, `son` (1 : avec du son seulement), `n`, `de` |
| `POST /posts` | oui | Publie un morceau, un extrait, une vidéo, un projet ou un texte. | `kind`, `title`, `body`, `audio`, `video`, `cover`, `file`, `genre`, `tags`, `vis` (`public`, `abonnes`, `lien`, `prive`), `licence`, `credits`, `dl`, `group`, `challenge`, `remix`, `apercu` (`{ d, p: [{ n, c, k: [[début, durée]] }] }`, le dessin des pistes), `rights: true` |
| `GET /posts/:id` | non | Une publication. |  |
| `PATCH /posts/:id` | oui | Modifie ma publication. | `title`, `body`, `genre`, `tags`, `vis`, `licence`, `credits`, `dl` |
| `DELETE /posts/:id` | oui | Supprime ma publication et ses fichiers. |  |
| `POST /posts/:id/like` | oui | Aime, ou retire. | `on` |
| `POST /posts/:id/save` | oui | Garde, ou retire. | `on` |
| `POST /posts/:id/play` | non | Compte une écoute, une fois par personne et par jour. |  |
| `GET /posts/:id/comments` | non | Commentaires. |  |
| `POST /posts/:id/comments` | oui | Commente, ou répond. | `body`, `at` (seconde du morceau), `parent` |
| `DELETE /comments/:id` | oui | Supprime mon commentaire, ou un commentaire sous ma publication. |  |

## Playlists

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /playlists` | non | Playlists publiques, ou d’une personne. | `?par=` |
| `POST /playlists` | oui | Crée une playlist. | `title`, `open` |
| `GET /playlists/:id` | non | Une playlist et ses morceaux. |  |
| `PATCH /playlists/:id` | oui | Modifie ma playlist. | `title`, `open`, `add`, `remove`, `order[]` |
| `DELETE /playlists/:id` | oui | Supprime ma playlist. |  |

## Messages

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /convos` | oui | Mes conversations. |  |
| `POST /convos` | oui | Ouvre une conversation. | `to[]`, `title`, `body`, `post`, `project` |
| `GET /convos/:id` | oui | Messages, 50 par page. | `?avant=` |
| `POST /convos/:id` | oui | Écrit. | `body`, `post`, `project` |
| `POST /convos/:id/read` | oui | Marque comme lu. |  |
| `DELETE /convos/:id` | oui | Quitte la conversation. |  |

## Notifications

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /notifs` | oui | Mes notifications. |  |
| `POST /notifs/read` | oui | Tout marquer comme lu. |  |

## Groupes

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /groups` | non | Communautés. | `?mes=1` |
| `POST /groups` | oui | Crée une communauté. | `name`, `about`, `color` |
| `GET /groups/:id` | non | Une communauté. |  |
| `POST /groups/:id/join` | oui | Rejoint, ou quitte. | `on` |
| `DELETE /groups/:id` | oui | Supprime ma communauté. |  |

## Défis

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /challenges` | non | Défis en cours, puis terminés. |  |
| `POST /challenges` | oui | Crée un défi : l’équipe, ou la personne qui gère une communauté. | `title`, `about`, `rules`, `kind` (`defi`, `concours`), `starts`, `ends`, `file`, `group` |
| `PATCH /challenges/:id` | oui | Modifie un défi. Les dates d’un défi terminé ne bougent plus. | `title`, `about`, `rules`, `starts`, `ends` |
| `DELETE /challenges/:id` | oui | Supprime un défi. Les morceaux restent. |  |
| `GET /challenges/:id` | non | Un défi, ses participations, et ses résultats une fois terminé. |  |
| `POST /challenges/:id/vote` | oui | Vote pour une participation, une voix par personne. | `post` |

## Projets en ligne

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /projects` | oui | Mes projets partagés. |  |
| `POST /projects` | oui | Met un projet en ligne. Nombre selon la formule, droit `projets`. | `doc` |
| `GET /projects/:id` | oui | Le projet, ses membres et ses sons. |  |
| `DELETE /projects/:id` | oui | Arrête le partage, ou quitte le projet. |  |
| `POST /projects/:id/members` | oui | Invite quelqu’un par son identifiant : il doit accepter. S’il est déjà dans le projet, change ses droits. | `handle`, `role` (`editeur`, `lecteur`) |
| `GET /invitations` | oui | Invitations reçues, en attente de réponse. |  |
| `POST /invitations/:id` | oui | Accepte ou refuse une invitation. | `ok` |
| `GET /projects/:id/activite` | oui | Qui a fait quoi, et la date de ma dernière visite. |  |
| `DELETE /projects/:id/members/:h` | oui | Retire quelqu’un, ou annule son invitation. |  |
| `POST /projects/:id/ops` | oui | Applique des modifications. En direct, elles passent par le WebSocket. | `ops[]` |
| `PUT /projects/:id/samples/:sid` | oui | Relie un son envoyé au projet. | `file` |
| `GET /projects/:id/versions` | oui | Versions gardées. Nombre selon la formule, droit `versions`. |  |
| `POST /projects/:id/restore` | oui | Revient à une version. | `t` |

## Partage

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /offers` | non | Sons, presets, projets et services proposés. | `?kind=`, `licence`, `par`, `q`, `tri=top`, `n` (200 au plus), `chaine=1` : seulement les presets prêts à essayer, avec leurs effets dans `fx` |
| `POST /offers` | oui | Propose un contenu gratuit ou un service sur demande. | `kind`, `title`, `about`, `licence`, `file`, `demo`, `cover`, `tags`, `rights: true` ; pour un preset d’effets, `fx` (liste de `{ id, on, mix, p }`) remplace `file` |
| `GET /offers/:id` | non | Une offre et ses avis. |  |
| `POST /offers/:id/get` | oui | Lien de téléchargement, ou les effets d’un preset partagé. |  |
| `POST /offers/:id/review` | oui | Donne un avis après téléchargement. | `stars` (1 à 5), `body` |
| `DELETE /offers/:id` | oui | Supprime mon offre. |  |

## Premium

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /formules` | non | Formules, droits et vendeur. `ouvert: false` : rien à montrer. |  |
| `GET /abo` | oui | Ma formule, mes droits, mon usage, mes paiements et mon historique. |  |
| `POST /abo/devis` | oui | Prix exact avec un code, avant tout paiement. | `formule`, `code` |
| `POST /abo/payer` | oui | Crée une commande à régler par virement (IBAN, montant, référence, contenu du QR code), ou active tout de suite ce qui est gratuit. | `formule`, `code`, `accord: true` |
| `POST /abo/virement` | oui | Annonce que le virement est parti, ou annule la commande en attente. | `annule: true` |
| `POST /abo/retracter` | oui | Dans les 14 jours : la dernière période achetée est retirée, le vendeur la rembourse par virement. | `confirme: true` |
| `GET /abo/recu/:id` | oui | De quoi écrire le reçu d’un paiement. |  |

## Modération

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `POST /reports` | oui | Signale un contenu. | `kind`, `target`, `reason` |
| `GET /mod/reports` | oui | Signalements. Permission `signalements`. | `?etat=ouvert\|traite\|rejete` |
| `POST /mod/reports/:id` | oui | Traite un signalement. | `action` (`cacher`, `montrer`, `supprimer`, `suspendre`, `rejeter`), `note` |

## Administration

| Route | Compte | Rôle | Corps ou paramètres |
| --- | --- | --- | --- |
| `GET /admin/formules` | oui | Formules, avec leurs abonnés. |  |
| `POST /admin/formules` | oui | Crée une formule. | `nom`, `en`, `descr`, `descr_en`, `prix` (centimes), `periode` (`mois`, `an`), `rang`, `actif`, `droits {}` |
| `PATCH /admin/formules/:id` | oui | Modifie une formule. Le nouveau prix vaut pour les prochains achats. |  |
| `DELETE /admin/formules/:id` | oui | Supprime une formule jamais utilisée. |  |
| `GET /admin/promos` | oui | Codes promo. |  |
| `POST /admin/promos` | oui | Crée un code. | `code`, `nom`, `type` (`pct`, `fixe`, `mois`, `essai`), `valeur`, `duree` (mois, 0 : toujours), `formule`, `debut`, `fin`, `max`, `par`, `cond` (`tous`, `nouveaux`, `liste`), `liste[]`, `actif`, `note` |
| `PATCH /admin/promos/:id` | oui | Modifie un code. |  |
| `DELETE /admin/promos/:id` | oui | Supprime un code. |  |
| `GET /admin/paiements` | oui | Paiements reçus et remboursés. | `?de=` |
| `GET /admin/abos` | oui | Abonnements. | `?etat=actifs\|renouvellements\|finis\|tous` |
| `GET /admin/ventes` | oui | Chiffres de vente sur 12 mois. |  |
| `GET /admin/virements` | oui | Virements attendus, et achats à rembourser. |  |
| `POST /admin/virements/:ref` | oui | Virement reçu : active la formule. Ou annule la commande. | `recu: true`, `montant` (centimes), `accepte` (montant trop faible), `annule`, `note` |
| `POST /admin/paiements/:id` | oui | Note qu’un paiement a été remboursé. | `rembourse: true` |
| `POST /admin/users/:h/premium` | oui | Offre, retire, suspend ou réactive Premium. | `formule`, `jours` (0 : sans fin), `retirer`, `coupe`, `note` |
| `GET /admin/vente` | oui | Ce qu’il manque pour ouvrir les ventes. |  |
| `POST /admin/vente` | oui | Vendeur, compte qui reçoit les virements, ouverture et fermeture des ventes. | `vendeur { nom, adresse, contact, siret, mediateur, tva }`, `banque { titulaire, iban, bic }` avec `pass`, `voulue` |
| `GET /admin/etat` | oui | État du service, disque, fichiers, sauvegarde, activité. |  |
| `GET /admin/erreurs` | oui | Erreurs du serveur. Administrateur. |  |
| `DELETE /admin/erreurs` | oui | Vide la liste des erreurs. |  |
| `POST /admin/sauvegarde` | oui | Copie la base tout de suite. |  |
| `GET /admin/reglages` | oui | Réglages de la communauté. |  |
| `POST /admin/reglages` | oui | Ouvre ou ferme inscriptions et publications, écrit une annonce et les mentions légales. | `inscriptions`, `publications`, `annonce`, `annonce_en`, `mentions` (`anonyme`, `nom`, `adresse`, `contact`, `siret`, `directeur`, `hote_nom`, `hote_adresse`, `hote_tel`) |
| `GET /admin/users` | oui | Membres. Permission `comptes`. | `?q=`, `filtre=tous\|equipe\|suspendus\|premium`, `de` |
| `GET /admin/users/:h` | oui | Un compte. Abonnement et paiements visibles par l’administrateur seul. |  |
| `POST /admin/users/:h` | oui | Suspend, réactive, ou change le rôle et les permissions. | `banned`, `note`, `role`, `perms[]` |
| `GET /admin/posts` | oui | Publications. Permission `publications`. | `?q=`, `filtre=cachees`, `de` |
| `POST /admin/posts/:id` | oui | Cache, remontre ou supprime. | `action`, `note` |
| `GET /admin/journal` | oui | Journal des décisions. | `?de=` |
| `GET /admin/connexions` | oui | Connexions par Google et Discord : adresse de redirection à déclarer, clés posées ou non. |  |
| `POST /admin/connexions` | oui | Pose ou retire les deux clés d’un service. Le secret n’est jamais renvoyé. | `par`, `id`, `secret`, `pass` |
| `GET /admin/adresse` | oui | Adresse sécurisée du site : en place ou non, et où en est son activation. |  |
| `POST /admin/adresse` | oui | Active l’adresse sécurisée avec un nom DuckDNS gratuit : demande le certificat, puis redémarre. Le jeton n’est jamais renvoyé. | `nom`, `jeton`, `ip`, `pass` |
