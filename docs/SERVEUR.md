# Installer et entretenir le serveur NewLabs

Un seul serveur gère les comptes, la communauté, les projets à plusieurs et Premium. Le site, l'application Windows et l'application Android parlent tous à lui. Les commandes ci-dessous se lancent sur le serveur, dans le dossier `apps/server` du dépôt. L'installation est rejouée en entier sur une machine neuve à chaque modification (`.github/workflows/serveur.yml`).

## 1. Regarder la machine

```sh
git clone https://github.com/trikestv/NewLabs && cd NewLabs/apps/server
./installer.sh verifie
```

Cette commande ne change rien. Elle affiche le système, la mémoire, le disque, Docker et l'état des ports 80, 443 et 1506. Compte 2 Go de mémoire et 10 Go libres pour construire l'image. Il faut [Docker avec compose](https://docs.docker.com/engine/install/).

## 2. Le domaine et le HTTPS

Les comptes exigent le HTTPS : sans lui, le serveur ferme son API et les applications masquent la communauté. Un certificat demande un nom de domaine, pas seulement une adresse IP. Crée un enregistrement DNS `A` qui pointe vers le serveur (ici `193.160.130.52`), puis choisis :

| Situation | Commande |
| --- | --- |
| Ports 80 et 443 libres | `./installer.sh --domaine studio.exemple.fr --admin pseudo` |
| Un serveur web occupe déjà 80 ou 443 | ajoute `--proxy`, puis relie-le à `http://127.0.0.1:1506` |
| Aucun port ne peut être ouvert | ajoute `--tunnel` et donne le jeton d'un tunnel Cloudflare dirigé vers `http://newlabs:8787` |

Avec `--proxy`, transmets `X-Forwarded-For`, `X-Forwarded-Proto` et les WebSockets, et accepte de gros envois. Exemple pour Nginx :

```nginx
location / {
  proxy_pass http://127.0.0.1:1506; proxy_http_version 1.1; client_max_body_size 210m; proxy_read_timeout 1h;
  proxy_set_header Host $host; proxy_set_header Upgrade $http_upgrade; proxy_set_header Connection $http_connection;
  proxy_set_header X-Forwarded-For $remote_addr; proxy_set_header X-Forwarded-Proto $scheme;
}
```

Avec `--tunnel`, Cloudflare refuse les envois de plus de 100 Mo sur son offre gratuite ; le serveur, lui, accepte jusqu'à 200 Mo.

L'installateur s'arrête si un port est pris par autre chose, et ne remplace jamais une donnée déjà là. Le port 1506 n'écoute que sur la machine : dehors, tout passe par le HTTPS.

## 3. Juste après

1. Ouvre `https://ton-domaine` et crée tout de suite le compte donné à `--admin` : il devient administrateur.
2. `./nl automatique` : contrôle toutes les 3 minutes avec redémarrage, sauvegarde complète chaque nuit.
3. Pare-feu, avec `ufw` : `ufw allow OpenSSH && ufw allow 80 && ufw allow 443 && ufw enable`. Autorise SSH **avant** d'activer, sinon tu perds l'accès. Docker ouvre lui-même les ports qu'il publie, sans passer par `ufw` : seuls 80 et 443 le sont ici.
4. Donne l'adresse aux applications : écris `https://ton-domaine` dans `newlabs.config.json` et pousse, ou crée la variable `NEWLABS_SERVER` du dépôt (GitHub, Settings, Secrets and variables, Actions, Variables). La version suivante de l'exe et de l'APK s'y relie. Personne n'a d'adresse à saisir.

## Tous les jours

| Commande | Effet |
| --- | --- |
| `./nl etat` | serveur, HTTPS, disque, dernière sauvegarde |
| `./nl journal` | journal en direct |
| `./nl sauvegarde` | sauvegarde maintenant, sans arrêt |
| `./nl verifie` | relit la dernière sauvegarde et contrôle qu'il ne manque aucun fichier |
| `./nl restaure [dossier]` | remet une sauvegarde ; les données présentes sont mises de côté dans `avant-restauration-…` |
| `./nl maj` | sauvegarde, prend la dernière version, redémarre |

L'onglet **Administration** de la communauté montre aussi l'état, les erreurs, le stockage, les membres, les signalements, les abonnements, les codes promo et le journal des décisions.

## Sauvegardes et restauration

- Une sauvegarde contient la base, tous les fichiers envoyés et le secret des liens privés. Les 14 dernières bases sont gardées ; un fichier déjà copié n'est pas recopié.
- Elles vont dans `apps/server/sauvegardes` (`NEWLABS_SAUVEGARDES` dans `.env`). **Copie ce dossier sur une autre machine**, par exemple avec `rsync` : sur le même disque, il ne protège pas d'une panne de disque. Il contient des données personnelles, garde-le privé.
- Nouvelle machine : installe comme au début, copie le dossier, puis `./nl restaure /chemin/du/dossier`. Reprends aussi `.env`.

## Migrations de la base

Elles se font seules au démarrage, dans l'ordre, chacune en une seule transaction (`src/db.mjs`). Une base plus récente que le programme est refusée au lieu d'être abîmée. Pour revenir à une ancienne version : restaure la sauvegarde faite avant la mise à jour.

## Premium et paiements

Les ventes restent fermées tant qu'il manque un élément. La page Premium et les fonctions offertes marchent déjà.

1. **Statut.** Vendre un abonnement demande un statut (micro-entreprise ou société), un médiateur de la consommation et des conditions de vente relues. L'administration demande ces informations et les affiche aux acheteurs.
2. **Essai.** Sur [Stripe](https://dashboard.stripe.com/test/apikeys), en mode test, prends la clé secrète. Crée un webhook vers `https://ton-domaine/api/v1/stripe` avec ces événements : `checkout.session.completed`, `checkout.session.expired`, `customer.subscription.created`, `customer.subscription.updated`, `customer.subscription.deleted`, `invoice.paid`, `invoice.payment_failed`, `charge.refunded`. Active aussi le portail client (Settings, Billing, Customer portal) : il sert à changer de carte.
3. Écris les deux valeurs dans `apps/server/.env`, **jamais dans le dépôt ni dans une conversation**, puis relance `./installer.sh` :

   ```
   NEWLABS_STRIPE_KEY=sk_test_…
   NEWLABS_STRIPE_WEBHOOK=whsec_…
   ```
4. Administration, Réglages : remplis le vendeur, puis ouvre les ventes. Paie avec la carte d'essai `4242 4242 4242 4242`, change de formule, résilie, rembourse.
5. **En vrai.** Remplace les deux valeurs par celles du mode réel, avec un nouveau webhook.

Les prix se changent dans l'administration ; un abonné garde le sien. Les numéros de carte sont saisis chez Stripe et n'arrivent jamais sur ce serveur. Les droits sont vérifiés par le serveur, jamais par l'application.

## Quand ça ne marche pas

| Symptôme | Cause probable |
| --- | --- |
| `./nl etat` : « sans HTTPS reconnu » | le proxy n'envoie pas `X-Forwarded-Proto: https` |
| Caddy n'obtient pas de certificat | le domaine ne pointe pas ici, ou 80/443 sont fermés par l'hébergeur |
| La communauté n'apparaît pas dans l'application | `NEWLABS_SERVER` absent à la compilation, ou adresse sans HTTPS |
| « momentanément indisponible » | serveur arrêté : `./nl etat`, puis `./nl journal` |
| Paiement reçu mais Premium absent | le webhook échoue : regarde ses envois dans Stripe et l'onglet Erreurs de l'administration |
