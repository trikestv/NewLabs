# Lancer le serveur NewLabs, pas à pas

Le serveur garde les comptes, les photos, les projets partagés, Découverte et les projets à plusieurs. Sans lui, le studio marche, mais le bouton **Connexion** répond « Connexion impossible pour l'instant ».

Tu n'as besoin **ni de nom de domaine, ni de HTTPS, ni de certificat, ni de DuckDNS**. L'application appelle `http://193.160.130.52:1506` et chiffre elle-même tout ce qui part. Il n'y a rien à régler. Une seule chose demande un nom gratuit : le micro sur le site ouvert dans un navigateur (étape 7).

Il te faut un seul fichier : **`server.js`**, à prendre dans la [dernière version](https://github.com/trikestv/NewLabs/releases/latest). N'envoie pas le code du dépôt : `server.js` va chercher le reste tout seul.

---

## A. Chez un hébergeur avec un panneau (Pterodactyl)

### 1. Vider le dossier

Onglet **Files** (ou WinSCP). Supprime ce que tu avais envoyé, **sauf** `donnees`, `sauvegardes` et `config.json` s'ils existent : ce sont tes comptes et tes réglages.

### 2. Envoyer `server.js`

Glisse `server.js` dans le dossier de départ, celui qui s'ouvre en premier (`/home/container`). Pas dans un sous-dossier.

### 3. Régler le démarrage

Onglet **Startup** :

| Case | À mettre |
| --- | --- |
| Docker Image | Node 22 ou Node 24 |
| Main file (ou « JS file », « Bot JS file ») | `server.js` |
| Git Repo Address, Additional Node Packages | vide |
| Auto Update | désactivé |

Les noms changent un peu d'un hébergeur à l'autre. Ce qui compte : Node 22 ou plus, et `server.js`.

### 4. Démarrer

Onglet **Console**, bouton **Start**. La première fois, il télécharge environ 230 Mo : compte une à cinq minutes, avec 800 Mo libres sur le disque. Tu dois voir, dans l'ordre :

```
Première installation dans /home/container
Téléchargement de NewLabs 4.1.0 (230 Mo)…
  10 %
  …
Installation…
Réglages créés dans config.json. Tu n’as rien à y changer.

────────────────────────────────────────────────────────────────
  NewLabs 4.1.0 est en marche.

  1. Ouvre http://193.160.130.52:1506 dans ton navigateur : le site doit s’afficher.
  2. Ouvre l’application NewLabs : le bouton « Connexion » est en haut
     à droite de l’accueil. Crée ton compte.
  3. Pour être administrateur, tape ici : admin ton_pseudo

  Laisse cette fenêtre ouverte. Pour arrêter : stop
────────────────────────────────────────────────────────────────
```

**C'est normal que plus rien ne bouge après ce cadre** : le serveur attend que des gens se connectent. Il n'ouvre aucune fenêtre.

### 5. Vérifier

1. Ouvre `http://193.160.130.52:1506` dans ton navigateur. Le site NewLabs doit s'afficher. Le navigateur écrit « Non sécurisé » à côté de l'adresse : c'est attendu, il ne sait pas que NewLabs chiffre ses échanges.
2. Ouvre l'application NewLabs, version 4.1.0 ou plus récente. En haut à droite de l'accueil : **Connexion**, puis **Créer un compte**.
3. Note bien les codes de secours affichés : il n'y a pas d'e-mail, ils sont le seul moyen de récupérer un compte.

### 6. Devenir administrateur

Une fois ton compte créé, tape dans la **Console** du panneau, avec ton identifiant :

```
admin ton_pseudo
```

L'onglet **Administration** apparaît dans Communauté : membres, signalements, Premium, état du serveur.

---

### 7. Le micro sur le site

Les navigateurs bloquent le micro sur une adresse en `http://`. L'application n'a pas ce problème. Pour que le site puisse l'utiliser aussi :

1. Va sur [duckdns.org](https://www.duckdns.org), connecte-toi et ajoute un nom (« add domain »). C'est gratuit. Ne change ni l'adresse IP, ni le port : il n'y a pas de port à choisir là-bas, c'est normal.
2. Dans NewLabs, avec ton compte d'administrateur : **Communauté → Administration → Réglages → Micro sur le site**. Colle le nom, le jeton (« token », en haut de leur page) et ton mot de passe, puis « Activer le micro ».
3. Attends une à trois minutes. Le serveur redémarre et le site te propose d'aller à sa nouvelle adresse, avec tes projets.

Garde le jeton pour toi. L'ancienne adresse marche toujours, et les applications n'ont rien à changer.

## B. Sur ton ordinateur Windows, pour essayer

1. Installe [Node.js](https://nodejs.org), version 22 ou plus (bouton « LTS »).
2. Crée un dossier vide, par exemple `C:\NewLabs-Serveur`, et mets `server.js` dedans.
3. Ouvre ce dossier. Clique dans la barre d'adresse, tape `cmd`, valide : une fenêtre noire s'ouvre **dans ce dossier**.
4. Tape :

   ```
   node server.js
   ```

5. Il pose deux questions. « Ton nom de domaine » : appuie juste sur Entrée. « Ton pseudo d'administrateur » : l'identifiant que tu prendras en créant ton compte.
6. Quand le cadre s'affiche, ouvre l'adresse indiquée.

Un double-clic sur `server.js` ne marche pas : Windows l'ouvre et le referme aussitôt, ou l'affiche dans un éditeur.

Ce serveur-là ne sert qu'à voir comment ça marche : l'application publiée appelle `193.160.130.52`, pas ton ordinateur.

---

## C. Sur un serveur Linux à toi

```sh
mkdir newlabs && cd newlabs
curl -LO https://github.com/trikestv/NewLabs/releases/latest/download/server.js
node server.js                 # la première fois : deux questions (nom de domaine : Entrée), puis il démarre
```

Arrête-le avec `stop`, écris `"port": 1506` dans `config.json` (l'application appelle ce port-là), puis :

```sh
sudo ufw allow 1506/tcp        # si le pare-feu ufw est actif
sudo node server.js service    # démarre tout seul avec la machine
```

---

## Les commandes

À taper dans la console où il tourne :

| Tape | Effet |
| --- | --- |
| `etat` | dit s'il marche, son adresse, la place libre, la dernière sauvegarde |
| `admin ton_pseudo` | ce compte devient administrateur |
| `sauvegarde` | copie tout maintenant (il le fait aussi chaque nuit à 4 h) |
| `maj` | prend la dernière version. Il le fait déjà seul, au démarrage et la nuit |
| `stop` | arrête proprement |

---

## Ça ne marche pas

| Ce que tu vois | Quoi faire |
| --- | --- |
| Rien ne se passe après le cadre | C'est normal, il marche. Ouvre l'adresse dans ton navigateur. |
| Le navigateur dit « Ce site est inaccessible » | Le port n'est pas ouvert. Dans Pterodactyl, onglet **Network** : l'adresse principale doit être `193.160.130.52:1506`. Si le panneau en donne une autre, dis-la : elle est écrite dans l'application. |
| `Cannot find module '/home/container/server.js'` | `server.js` est dans un sous-dossier, ou la case « Main file » est différente. |
| `Il faut Node 22.13 ou plus récent` | Onglet **Startup**, choisis l'image Node 22 ou 24. |
| `Plus de place sur le disque` | Il faut 800 Mo libres pendant l'installation. Supprime `.ancien` ou agrandis le disque. |
| `La liste des versions ne répond pas` | L'hébergeur bloque GitHub ou son quota est dépassé. Réessaie dans une heure, ou déballe `NewLabs-Serveur.zip` dans le dossier. |
| `Le port 1506 est déjà pris par un autre programme` | Un autre serveur tourne encore : **Stop**, attends dix secondes, **Start**. |
| L'application dit « Connexion impossible pour l'instant » | Le site s'ouvre-t-il dans ton navigateur ? Si oui, mets l'application à jour (4.1.0 ou plus). Si non, le serveur est arrêté. |
| L'application dit « Les comptes NewLabs ont été réinstallés » | Le dossier `donnees` a été effacé ou remplacé. Les comptes d'avant y étaient : remets une copie, ou recrée les comptes. |

Le journal complet est dans le dossier `journal`, un fichier par jour.

---

## Ce que ça change de ne pas avoir de HTTPS

- **Dans l'application** (Windows et Android) : rien. Comptes, photos, Découverte, projets à plusieurs, tout marche, et tout ce qui est privé est chiffré avant de partir.
- **Sur le site ouvert dans un navigateur** : les comptes marchent aussi, mais les navigateurs interdisent le micro à une adresse sans HTTPS. Pour enregistrer sa voix, il faut l'application.
- **« Continuer avec Google » et Discord** : Google refuse les adresses sans HTTPS. On se connecte avec un identifiant et un mot de passe.
- **Le site lui-même** arrive sans protection : sur un Wi-Fi public, quelqu'un pourrait modifier la page en route. L'application n'a pas ce défaut, son code est dans l'installateur.

Le jour où tu veux le micro sur le site ou Google, suis l'étape 7 : deux minutes, depuis l'administration. Rien d'autre n'est à refaire.
