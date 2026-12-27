# Serveur NewLabs

Comptes, publications, messages, communautés, défis, projets à plusieurs, offres et modération. Un seul programme Node, une base SQLite, un dossier de fichiers. Il sert aussi le site.

Sans lui, le studio marche quand même et la communauté n'apparaît pas. S'il tombe en panne, elle affiche « momentanément indisponible » et revient toute seule.

## Lancer

```sh
# avec Docker, depuis la racine du dépôt
docker compose -f apps/server/compose.yml up -d --build

# ou directement (Node 22.13 ou plus)
npm install && npm run build
NEWLABS_ADMIN=ton_pseudo npm start -w @newlabs/server     # http://localhost:8787
```

Inscris-toi en premier avec le pseudo donné dans `NEWLABS_ADMIN` : ce compte peut modérer et nommer des modérateurs.

Le micro et l'installation sur téléphone exigent le HTTPS. Avec Caddy :

```
studio.exemple.fr {
  reverse_proxy localhost:8787
}
```

Écris ensuite cette adresse dans `newlabs.config.json`, à la racine du dépôt, puis publie une version : le site et les applications s'y relient tout seuls. Personne n'a d'adresse à saisir.

## Réglages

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

## Données

- `donnees/newlabs.db` : la base. `donnees/fichiers` : sons, images, vidéos. `donnees/sauvegardes` : une copie de la base par jour, sept jours gardés. Copie aussi `fichiers` ailleurs, il n'est pas dans ces copies.
- `donnees/secret` signe les liens privés. Ne le partage pas.
- Pas d'e-mail demandé : un compte perdu se récupère avec un des six codes de secours donnés à l'inscription.

## Sécurité

- Mots de passe hachés avec scrypt, jetons de session hachés dans la base, sessions révocables.
- Le type d'un fichier est lu dans son contenu. Un fichier non public n'est servi qu'avec un lien signé, valable quelques heures.
- Limites de débit par adresse et par compte, quota par compte, origines vérifiées, tailles bornées.
- Signalements, contenu caché ou supprimé, comptes suspendus, journal des décisions. Export et suppression du compte depuis les réglages.

## Ce qu'il ne fait pas

- **Aucun paiement.** Les offres sont gratuites ou « sur demande ». Vendre exige un statut légal, des conditions de vente et un prestataire de paiement.
- Pas de conversion audio ni vidéo : le fichier envoyé est servi tel quel.
- Avant d'ouvrir à tout le monde, ajoute tes mentions légales et l'adresse de contact de la modération.

## Tester

`npm test -w @newlabs/server`
