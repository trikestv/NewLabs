# Design de NewLabs

Règles suivies par toute l'interface. Les valeurs sont dans `apps/web/src/style.css`, tout en haut.

## Couleurs

| Variable | Sombre | Clair | Usage |
| --- | --- | --- | --- |
| `--bg` | `#08080C` | `#F5F5F9` | fond de page, timeline |
| `--pn` | `#111117` | `#FFFFFF` | panneaux, cartes, navigation |
| `--hv`, `--h2`, `--kt` | gris de plus en plus clairs | | champ ou survol, appui, repère |
| `--ac`, `--ac2`, `--acs` | violet | violet | action principale, élément actif, fond d'élément actif |
| `--acb` | violet plus foncé | violet plus foncé | fond d'un bouton plein : le blanc s'y lit à 4,5 pour 1 au moins. Au survol, il fonce. |
| `--cy` | cyan | cyan foncé | données : ondes, notes |
| `--rc`, `--ok` | rouge, vert | | enregistrement et danger, réussite |

Le violet est réservé à ce qui se clique en premier ou à ce qui est actif. Les couleurs de piste ne servent qu'à reconnaître une piste.

## Mesures

- Espacements : multiples de 4 px. Dans une carte 16, entre cartes 12, entre sections 36.
- Coins : 6 px pour un petit bouton ou un champ, 8 pour un bouton, 12 pour une carte ou un panneau, 16 pour le grand bloc de l'accueil.
- Pas de bordure pour séparer : on change de fond. Une ligne `--line` seulement dans les listes de réglages.
- Cible tactile : 40 px au moins sur téléphone, 44 pour la navigation.

## Texte

Inter pour tout, JetBrains Mono pour les valeurs. Titre de page 26 à 34 px, titre de section 19, corps 15, détail 13, minimum 11 dans le studio. Une phrase courte sous chaque titre dit à quoi sert la page. Un bouton dit ce qu'il fait (« Séparer le morceau », pas « Valider »).

## Composants

| Besoin | Classe ou composant |
| --- | --- |
| Titre de page, phrase, actions | `Head` (`Nav.tsx`) |
| Action principale, secondaire, danger | `.btn`, `.btn.gh`, `.btn.dg`, tailles `.sm` et `.big` |
| Bouton icône | `.ib`, avec `aria-label` et `title` (le `title` devient une infobulle) |
| Carte cliquable | `.pick` dans `.picks.c2`, `.c3` ou `.c4` ; `.pr2` pour une carte en ligne |
| Choix exclusif court, filtre | `.seg`, `.chips` |
| Menu, fenêtre | `Menu`, `Pop`, `Modal` (`packages/ui`) |
| Choix d'un son | `SoundBox` (`Choix.tsx`) : liste dans le panneau, `SoundWin` pour la même en grand |
| Plusieurs pistes ou clips | `selection.ts` ; ce qui est choisi s'affiche dans `ClipBar`, en bas |
| Projet en miniature | `Mini` (`Accueil.tsx`) : les vrais clips, jamais un dessin inventé |
| Assistant du studio | `.side.as` (`Assist.tsx`) : ce qui est fait porte une coche verte, ce qui est proposé attend un bouton |
| Platine, table de mixage | `.deck`, `.djm` (`Dj.tsx`) |
| Fiche de morceau, de personne | `.post`, `Avatar` (`Communaute.tsx`) |
| Connexion, porte des outils IA | `HautCompte` : le bouton en haut à droite de l’accueil, puis la photo et le nom. `Connexion`, `Porte` (`Compte.tsx`) : ce qui demande un compte le dit à sa place, sans masquer le reste |
| Synchronisation des projets | `EtatSynchro` (`Synchro.tsx`) : une ligne grise sous le titre de « Mes projets », en orange seulement quand il faut agir |
| Quelqu'un d'autre dans le projet | `Duo.tsx` : une couleur par personne (jamais le violet), la même partout : photo, souris, clip, piste, barre de lecture. Son geste s'écrit en bas à gauche et s'efface |
| Façade d'effet | `Card` (`Panels.tsx`), `Facades.tsx` et `facades.css` : une carte d'effet reste sombre dans les deux thèmes, comme un appareil posé dans l'interface. Quatre façades, choisies par la famille : `verre` (EQ, voix, nettoyage, hauteur : verre noir et boutons à diodes), `studio` (compresseurs, limiteurs : métal brossé, boutons en aluminium, aiguille de réduction), `pedale` (distorsion, saturation, amplis : laque de couleur, boutons cannelés), `espace` (délais, réverbes, modulations, inventions : dégradé profond, boutons à halo). Rien n'imite un appareil ni un logiciel existant. |
| Réglage principal | `.hero` : un à trois réglages passent devant (`DEVANT`), 60 à 112 px, contre 40 pour les autres. Le plus grand bouton est toujours celui qu'on règle en premier. Le dosage est toujours à droite, au curseur (`Dosage`) ; le voyant à gauche du nom allume et coupe l'effet. |
| DeEsser sur mesure | `Sibil.tsx` : les S sont toujours bleu clair (`#6FD3FF`), les CH orange clair (`#FFB26B`), dans la carte, la fenêtre de calibration et le bilan. L'écran montre le portrait de la voix, le son du moment, et en haut ce qui est retiré. |
| Pochette de preset | `Pochette` : un anneau par effet, dans l'ordre du signal, de la couleur de sa famille, plus large quand le dosage est fort. Toujours calculée depuis la chaîne, jamais une image choisie au hasard. |
| Mascottes du plugin | `Mascotte` (`plugin/Mascotte.tsx`) : un écran toujours sombre, dans les deux thèmes. Une seule famille : pelage sombre, contour en trois néons, casque au spectre, yeux de verre à pupille en étoile. Chaque lumière veut dire quelque chose (niveau, spectre, tempo, saturation, effets coupés) ; avec la galerie et les façades d'effets, seul endroit où d'autres couleurs que l'accent brillent. Petits gestes toutes les 7 à 16 secondes au plus. |
| Projet à découvrir | `.dsl` (`Decouverte.tsx`) : un par écran, ses vraies pistes dessinées |
| Travail long | `.iaprog` sur sa page, `Tasks` ailleurs, puis un message à la fin |

## Tailles d'écran

- Plus de 1100 px : colonne de navigation de 232 px.
- De 761 à 1100 px : colonne étroite, icône et nom dessous.
- 760 px et moins : barre du bas à cinq entrées, le reste dans « Plus ». Dans le studio, tempo, tonalité et export se déplient avec le bouton de réglages.

## Fenêtre Windows

L'application n'a pas la barre du système : `TitleBar` (`Fenetre.tsx`) fait 32 px, porte le logo, le nom et les trois boutons, et se glisse comme une barre normale. Sur `html.tb`, la page défile dans `#root`, sous elle. Rien d'autre ne va dans cette barre.

## Choix de l'utilisateur

Cinq couleurs d'accent (`ACCENTS`, `store.ts`), taille des pages (`--zp`), `html.calm` coupe les animations, `html.sharp` renforce les contrastes. Une nouvelle règle de style ne doit jamais écrire une couleur violette en dur : elle passe par `--ac`, `--ac2` ou `--acs`.

## Aide

Une visite guidée (`Guide.tsx`) se fait dans le vrai studio : chaque étape attend le geste, rien n'est simulé. Elle est proposée une fois, jamais imposée. `Ctrl+K` trouve toute page, action, effet ou instrument.
