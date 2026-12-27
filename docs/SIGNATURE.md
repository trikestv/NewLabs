# Signer l'application Windows

Sans signature, Windows affiche « Windows a protégé votre ordinateur » au premier lancement. Un certificat est toujours délivré à une personne ou à une organisation : personne ne peut le demander à la place du propriétaire du projet. Vérifié en décembre 2026.

## Le chemin gratuit : SignPath Foundation

[SignPath Foundation](https://signpath.org/) signe gratuitement les logiciels libres. NewLabs s'y prête : licence MIT, code public, versions fabriquées par GitHub, désinstallateur, aucune mesure d'audience. L'éditeur affiché par Windows sera « SignPath Foundation ».

Leurs [conditions](https://signpath.org/terms), et où on en est :

| Condition | État |
| --- | --- |
| Licence libre reconnue, sans double licence commerciale | oui, MIT. Premium vend un service en ligne, pas une licence du code |
| Aucun composant propriétaire (bibliothèques du système acceptées) | oui, voir [LICENSES.md](../LICENSES.md) |
| Déjà publié sous la forme à signer, fonctions décrites | oui, dans les releases |
| Compilé depuis le code public | oui, `.github/workflows/windows.yml` |
| Nom du produit et version dans le fichier | oui |
| Double authentification sur GitHub et SignPath, pour chaque membre | **à faire par toi** |
| Page « Code signing policy » avec les rôles | texte prêt ci-dessous, à publier avec la demande |
| Chaque version approuvée à la main | un clic par version, dans SignPath |

1. Active la double authentification sur GitHub (Settings, Password and authentication).
2. Remplis la [demande](https://signpath.org/apply.html) avec l'adresse du dépôt.
3. Une fois acceptée, SignPath donne un identifiant d'organisation, un projet et un jeton. Mets le jeton dans les secrets du dépôt, jamais dans un fichier ni une conversation. L'étape de signature s'ajoute alors entre l'essai de l'exe et la release, avec leur action GitHub.

Texte à ajouter au README et à la page de téléchargement **après acceptation** :

> **Code signing policy.** Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/). Committers, reviewers and approvers: trikestv. This program does not send any information to other networked systems unless the user asks for it (community, AI model download, sound download).

## Les autres chemins

- **Artifact Signing de Microsoft** (l'ancien Trusted Signing) : réservé aux organisations dans l'Union européenne. Un particulier ou un auto-entrepreneur n'y a droit qu'aux États-Unis et au Canada. À revoir si une société porte le projet.
- **Certificat acheté chez une autorité** : payant chaque année, avec vérification d'identité, et une clé rangée dans un boîtier ou chez l'autorité.
