# Le son : 30 pannes possibles, et ce que fait NewLabs

Une règle : le son ne reste jamais muet sans le dire, et NewLabs ne gêne jamais YouTube, Discord ou les autres sans qu'on le lui demande.

La colonne « Essai » dit où la panne est rejouée. « Page » : dans un vrai navigateur, à chaque envoi sur GitHub (`tests/e2e/son.spec.ts` et `tests/e2e/natif.spec.ts`). « Windows » : sur un vrai Windows avec un câble audio virtuel (`packages/natif/examples/voisin.rs` et `carte.rs`). « Calcul » : la règle seule est vérifiée, pas le matériel. « Relu » : pas d'essai automatique.

## Les autres programmes coupés ou abîmés

| | Ce qui arrivait | Maintenant | Essai |
|---|---|---|---|
| 1 | Le mode exclusif se rouvrait à chaque lancement : YouTube et Discord coupés | Il ne vaut que pour l'ouverture en cours, et se demande avec un avertissement | Page |
| 2 | Il restait actif après avoir quitté le studio | Il se rend tout seul, et un bouton du studio le rend en un clic | Page |
| 3 | Il restait actif fenêtre réduite | Il se rend si rien ne joue ni n'enregistre | Relu |
| 4 | Le micro aussi était pris en exclusif : Discord n'entendait plus la personne | Le micro est toujours partagé | Windows |
| 5 | Le micro restait ouvert après une prise : un casque Bluetooth laissait tous les sons en qualité téléphone | Il se referme en quittant le studio, après 30 s sans servir, et après 5 s en Bluetooth. Un message explique | Page |
| 6 | Le micro « Communications » était proposé : Windows baisse alors tous les autres sons | Il n'est plus proposé, et un ancien choix est effacé | Page |
| 7 | Le studio, les platines, la séparation et les accords pouvaient jouer l'un sur l'autre | Celui qui démarre fait taire les autres | Relu |
| 8 | La sortie restait ouverte pour toujours : processeur occupé, ordinateur qui ne se met pas en veille | Après une minute sans rien jouer, la carte se repose. La première note la réveille | Page, Windows |

## La sortie

| | Ce qui arrivait | Maintenant | Essai |
|---|---|---|---|
| 9 | Carte choisie absente à l'ouverture : plus de moteur rapide | La sortie de Windows prend la suite | Page |
| 10 | Carte débranchée pendant la lecture | Message, puis la sortie de Windows prend la suite | Page |
| 11 | Carte rebranchée : NewLabs restait sur l'autre | Il y revient tout seul, jamais pendant une prise ou une lecture | Relu |
| 12 | Casque branché dans Windows : le moteur rapide continuait dans les enceintes | Il suit la sortie de Windows, et la lecture reprend au même endroit | Page, Calcul |
| 13 | La même chose pendant une prise l'aurait coupée | Le changement attend la fin de la prise | Page |
| 14 | Carte prise par un autre programme : bloqué sur l'autre moteur jusqu'au redémarrage | Nouvel essai au retour sur la fenêtre, ou avec le bouton « Réessayer » des Paramètres | Page |
| 15 | Moteur compatible : la sortie choisie était affichée, mais oubliée à chaque ouverture | Elle est reprise dès l'ouverture | Page |
| 16 | Elle ne servait que dans le studio | Elle sert aussi à Écouter, aux platines, à la séparation et aux accords | Relu |
| 17 | Sortie choisie débranchée : silence | Le son passe par celle de l'ordinateur, et revient quand elle revient | Page |
| 18 | NewLabs coupé dans le mélangeur de Windows : silence sans explication | Un message le dit, avec un bouton « Remettre le son » (moteur rapide) | Page, Windows |
| 19 | iPhone : le bouton silencieux rendait la lecture muette | Le son passe pendant la lecture, et la musique des autres revient à l'arrêt | Page |

## Le moteur

| | Ce qui arrivait | Maintenant | Essai |
|---|---|---|---|
| 20 | Aucune sortie sur l'ordinateur : le bouton Lecture attendait pour toujours | Au bout de 4 s, un message dit quoi brancher | Page |
| 21 | Appel, veille ou autre application : l'affichage avançait encore, sans son | La lecture s'arrête proprement, la prise est gardée, et tout repart au prochain geste | Page |
| 22 | Une erreur dans le moteur le rendait muet jusqu'au redémarrage | Il repart en gardant le projet et la position | Page |
| 23 | Un moteur bloqué sans erreur ne se voyait pas | Trois secondes sans nouvelles pendant la lecture, et il est relancé | Page |
| 24 | Une carte en panne répétait son erreur trente fois par seconde | Une panne se dit une fois | Page |
| 25 | Deux réglages changés d'affilée pouvaient ouvrir deux moteurs | Les demandes passent l'une après l'autre | Page |
| 26 | Le son craquait quand les paquets étaient trop petits | Ils doublent tout seuls, jusqu'à 1024 échantillons | Page |
| 27 | Sans carte son, importer un fichier disait « illisible » | L'import marche | Page |

## Le micro

| | Ce qui arrivait | Maintenant | Essai |
|---|---|---|---|
| 28 | Micro choisi débranché : impossible d'enregistrer | Celui de l'ordinateur prend la suite, et c'est dit | Page |
| 29 | Micro débranché pendant une prise : la suite était du silence | La prise s'arrête là, et elle est gardée | Page |
| 30 | Micro coupé, refusé par Windows ou pris par un autre programme : silence, ou message en anglais | Dit après 3 s de prise sans aucun son ; les refus disent quoi régler | Page |

## Ce que NewLabs ne peut pas corriger

- Un casque Bluetooth passe en qualité téléphone dès que son micro sert, dans tous les logiciels. Un micro à part ou un casque filaire l'évite.
- Un autre programme en mode exclusif (FL Studio avec certains pilotes, un lecteur haute fidélité) coupe NewLabs comme les autres. Il faut le régler dans ce programme.
