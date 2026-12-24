# Inventions NewLabs

Douze effets conçus pour NewLabs, codés dans le moteur (`packages/audio-engine/dsp/src/neo.rs`) et rangés dans la catégorie **Inventions**. Ce document raconte tout le cycle : première version, autocritique, 25 améliorations, consigne de relance, version finale, essais, limites.

**L'idée commune.** Un effet classique applique la même transformation en continu. Ici, chaque effet *écoute d'abord* : qui parle, sur quelle note, avec quelle force, voyelle ou consonne, phrase finie ou non. Puis il décide.

## Sommaire

1. [Première version](#1-première-version)
2. [Autocritique : 25 améliorations](#2-autocritique--25-améliorations)
3. [Consigne de relance](#3-consigne-de-relance)
4. [Réévaluation](#4-réévaluation)
5. [Les douze fiches](#5-les-douze-fiches)
6. [Essais](#6-essais)
7. [Dernière évaluation](#7-dernière-évaluation)
8. [Ce qui existait déjà](#8-ce-qui-existait-déjà)

## 1. Première version

| Concept | Idée de départ | Verdict |
|---|---|---|
| Réplique | Un écho qui attend la fin de la phrase | Gardé, à approfondir |
| Déjà-vu | Un écho déclenché par la ressemblance, pas par le temps | Gardé, à approfondir |
| Alchimie | Remplacer la source de la voix par une matière | Gardé, renommé **Matière** |
| Théâtre | Amplifier l'intonation | Gardé, trop simple |
| Foule | Une voix qui devient plusieurs personnes | Gardé, trop proche d'un doubleur |
| Chimère | Un personnage par syllabe | Gardé |
| Gravité | Des échos qui rebondissent | Gardé, trop proche des échos « balle » existants |
| Traîne | Une réverbe réservée aux voyelles | Gardé |
| Distance vivante | Plus tu chuchotes, plus tu es près | **Remplacé** : revient à piloter une réverbe et un filtre |
| Givre | Les notes tenues se figent en cristaux | **Remplacé** : gel spectral déjà courant |
| Courtoisie | La prod laisse la place à la voix, zone par zone | **Remplacé** : compression spectrale déjà courante |
| Voix de verre | Des résonateurs accordés sur la voix | **Remplacé** : accord fixe, déjà vu |

## 2. Autocritique : 25 améliorations

Chacune est dans le code. La colonne de droite dit où la trouver.

| N° | Amélioration | Où elle est |
|---|---|---|
| 1 | Une seule oreille pour tous : note, présence, attaques, brillance, force | `Ear`, utilisée par les 12 effets |
| 2 | Juger la force par rapport à l'habitude de la personne, jamais avec un seuil fixe : marche quel que soit le gain du micro | `Ear::rel`, `Ear::react` |
| 3 | Rendre les effets sensibles au jeu | **Réaction** (Gorge, Matière, Orbites), **Ralliement** (Foule), **Recul** (Traîne) |
| 4 | Changer l'effort sans changer le volume, sinon « plus fort » trompe l'oreille | Gorge : volume égalisé en continu |
| 5 | Une raucité née de la gorge, pas d'une distorsion | Gorge : une période vocale sur deux est écrasée |
| 6 | Mesurer l'intonation autour d'une moyenne qui suit la personne | Théâtre : **Mémoire** |
| 7 | Jouer aussi la fin des phrases et le trac | Théâtre : **Fin de phrase**, **Tremblement** |
| 8 | Reconnaître une syllabe à son creux puis sa reprise, pas à la seule attaque | Chimère (défaut révélé par un test) |
| 9 | Laisser l'intensité choisir le personnage | Chimère : **Change à** → Intensité |
| 10 | Séparer la bouche de la gorge sans traîner les harmoniques d'origine | Matière : enveloppe lissée, matière aplatie avant mélange |
| 11 | Rester compréhensible | Matière : **Consonnes** garde les bruits d'origine |
| 12 | De vraies personnes : hauteur, gabarit, retard et place propres à chacune | Foule : **Diversité**, **Décalage** |
| 13 | Distinguer un « t » bref d'un « s » tenu | Boîte à consonnes : charley fermé ou ouvert |
| 14 | Remettre en rythme une diction approximative | Boîte à consonnes : **Calage** |
| 15 | Ne jamais couper la parole | Réplique : **Politesse** |
| 16 | Reprendre au début d'un mot, pas au milieu | Réplique : repérage des débuts de mots |
| 17 | Raconter un éloignement | Réplique : chaque réponse plus sourde, plus basse, plus réverbérée |
| 18 | Rappeler *ce qui suivait* le moment ressemblant, pas ce moment lui-même | Déjà-vu : lecture à partir de la fin du passage reconnu |
| 19 | Ne pas radoter, et s'accorder à maintenant | Déjà-vu : souvenir récent pénalisé, note et volume recalés |
| 20 | Donner une masse à chaque son, et inverser la gravité | Gravité : **Poids**, **Gravité** négative |
| 21 | Une traîne lisse et juste | Traîne : chaque note déplacée d'un bloc, à sa vraie fréquence |
| 22 | Survivre au téléphone et au club en mono | Orbites : gauche + droite = son d'origine, exactement |
| 23 | Apprendre l'accord d'une autre piste | Sympathie : **Écoute** → Piste sidechain |
| 24 | Rester léger et se taire vraiment | 12 effets à 1 ou 2 % d'un cœur, silence total ensuite |
| 25 | Se comprendre d'un coup d'œil | Vignettes branchées sur les vraies mesures, 66 réglages prêts, 15 presets, français et anglais |

## 3. Consigne de relance

> Reprends les douze concepts. Pour chacun, réponds en une phrase : *qu'est-ce que l'effet a compris du son pour agir ainsi ?* S'il n'a rien compris, il est trop classique : jette-le ou donne-lui une oreille.
>
> Applique les 25 améliorations dans le code, pas dans le texte. Interdits : un seuil absolu là où l'habitude de la personne suffit, un effet qui gagne parce qu'il est plus fort, un son qui disparaît en mono, un clic, un réglage sans effet audible, un nom qui cache un effet connu.
>
> Écris pour chaque effet une promesse mesurable, puis un test qui peut échouer. Si le test échoue, corrige l'effet, pas la promesse.
>
> Enfin, cherche ce qui existe déjà et dis-le, même quand ça fait mal.

## 4. Réévaluation

**Remplacés**

- *Distance vivante* → **Gorge**. La bonne idée n'était pas la distance, c'était l'effort vocal. Gorge agit dessus directement.
- *Courtoisie* → **Boîte à consonnes**. Écouter la voix pour vider la prod est connu ; l'écouter pour en tirer un rythme est plus créatif.
- *Givre* → **Orbites**. Figer les harmoniques est courant ; leur donner à chacune une orbite l'est beaucoup moins.
- *Voix de verre* → **Sympathie**. Les résonateurs s'accordent désormais seuls, y compris sur une autre piste.

**Approfondis**

- *Foule* ne duplique plus : elle recrute selon l'intensité.
- *Gravité* ne répète plus : elle pèse chaque attaque.
- *Théâtre* joue la phrase entière, plus seulement la note.
- *Déjà-vu* joue la suite du souvenir, ce qui en fait un contre-chant plutôt qu'un écho.

## 5. Les douze fiches

Difficulté : ●○○○○ simple, ●●●●● très difficile. Retard : compensé automatiquement au mixage ; il compte seulement si tu t'écoutes à travers l'effet.

### Gorge

- **Fonctionnement.** Suit la note de la voix, puis agit sur ce que fait la gorge quand on force : aigus, zone de projection vers 3 kHz, harmoniques, souffle qui bat avec la voix. La rauque écrase une période vocale sur deux.
- **Résultat.** Du murmure au cri, au même volume.
- **Différence.** Une saturation salit tout le son. Ici la rauque naît à la moitié de la note chantée, comme dans une vraie gorge.
- **Utilisations.** Refrain chanté trop sagement, cri de rock sans abîmer sa voix, confidence pour un podcast, créature de jeu vidéo.
- **Réglages.** Effort (−100 à 100), Rocaille, Souffle, Réaction.
- **Évolutions.** Fatigue qui s'installe au fil du morceau, larmes dans la voix, voix de fumeur.
- **Difficulté.** ●●●○○
- **Implémentation.** Détection de note, 4 filtres en série, 9 bandes de souffle, modulation à la demi-fréquence, saturation suréchantillonnée ×4, gain asservi au volume d'entrée. Retard : 0,2 ms.
- **Technologies.** Détection de hauteur YIN, filtres biquad, vocodeur de bruit.

### Théâtre

- **Fonctionnement.** Mesure la note habituelle de la personne, puis multiplie l'écart entre cette moyenne et chaque instant. Ajoute une pente par phrase, un tremblement, et accentue les différences de volume.
- **Résultat.** Une lecture plate devient vivante, ou l'inverse : une voix sans émotion, sans effet robot.
- **Différence.** Une correction de justesse tire vers une note. Théâtre part de la voix habituelle de la personne et joue la phrase entière.
- **Utilisations.** Voix off, livre audio, personnage inquiet ou froid, narration de vidéo.
- **Réglages.** Intonation (0 à 300 %), Fin de phrase, Tremblement, Contraste, Mémoire.
- **Évolutions.** Modèles d'intention (ironie, menace), débit de parole ajusté.
- **Difficulté.** ●●●○○
- **Implémentation.** Moyenne mobile de la note en demi-tons, transposition PSOLA qui garde le timbre, gain retardé d'autant. Retard : 32 ms.
- **Technologies.** YIN, PSOLA.

### Chimère

- **Fonctionnement.** Repère chaque syllabe et change alors de personnage : hauteur, gabarit, brillance, place. Le changement peut aussi suivre les phrases, les temps ou l'intensité.
- **Résultat.** Une seule prise, tout un casting.
- **Différence.** Un changeur de voix garde un seul personnage. Ici, c'est la parole qui les fait tourner.
- **Utilisations.** Dialogue de jeu vidéo, conte, ad-libs, couplet à plusieurs voix.
- **Réglages.** Personnages, Change à, Ordre, Écart, Fondu, Largeur.
- **Évolutions.** Casting enregistré par l'utilisateur, un personnage par mot choisi.
- **Difficulté.** ●●●○○
- **Implémentation.** Creux puis reprise du niveau pour la syllabe, table de personnages, glissement réglable, PSOLA. Retard : 32 ms.
- **Technologies.** YIN, PSOLA.

### Matière

- **Fonctionnement.** Garde ta bouche (les formants) et remplace tes cordes vocales par une matière jouée à ta note : archet, eau, feu, métal, verre, essaim. La matière réagit à ta force.
- **Résultat.** Tes mots restent compréhensibles, mais c'est l'eau ou le feu qui parle.
- **Différence.** Un vocodeur attend un synthé et une mélodie. Ici la matière suit ta voix seule, et tes vraies consonnes restent.
- **Utilisations.** Créature, magie, bande-annonce, texture sous une voix lead.
- **Réglages.** Matière, Rugosité, Consonnes, Hauteur, Réaction, Largeur.
- **Évolutions.** Matière tirée d'un son de l'utilisateur, passage progressif d'une matière à l'autre.
- **Difficulté.** ●●●●○
- **Implémentation.** Deux spectres pour une seule FFT de 1 024 points, enveloppe lissée selon la note, matière aplatie puis remodelée. Retard : 21 ms.
- **Technologies.** FFT, synthèse additive, bulles et crépitements aléatoires.

### Foule

- **Fonctionnement.** Jusqu'à 8 personnes, chacune avec sa hauteur, son gabarit, son retard et sa place. Leur nombre suit ta force.
- **Résultat.** Couplet seul, refrain repris par le stade, sans automatisation.
- **Différence.** Un doubleur ajoute toujours les mêmes copies. Ici les gens arrivent et repartent.
- **Utilisations.** Refrain, slogan, chœur, ambiance de foule.
- **Réglages.** Personnes, Ralliement, Diversité, Décalage, Lieu, Largeur, Niveau.
- **Évolutions.** Groupes qui se répondent, claquements de mains synchronisés.
- **Difficulté.** ●●●○○
- **Implémentation.** 8 PSOLA, calculées seulement quand la personne est présente, puis un petit espace diffus. Retard : aucun sur la voix directe.
- **Technologies.** PSOLA, réseau de retards croisés.

### Boîte à consonnes

- **Fonctionnement.** Reconnaît les bruits de bouche : « p » joue la grosse caisse, « k » la caisse claire, « t » le charley, « s » tenu le charley ouvert.
- **Résultat.** La diction devient une batterie, seule ou sous la voix.
- **Différence.** Les outils de beatbox visent une performance dédiée, souvent après apprentissage. Ici, c'est un effet : il marche sur un couplet déjà enregistré, sans apprentissage.
- **Utilisations.** Rap a cappella, maquette de rythme, percussion collée au texte.
- **Réglages.** Sensibilité, Sons, Calage, Hauteur, Durée, Voix, Niveau.
- **Évolutions.** Sons personnels, envoi des frappes vers une piste de batterie.
- **Difficulté.** ●●●○○
- **Implémentation.** Trois bandes, deux détecteurs d'attaque, tri en 4 à 7 ms, synthèse des sons, file d'attente calée sur la grille. Retard : aucun sur la voix.
- **Technologies.** Filtres à variable d'état, synthèse soustractive.

### Réplique

- **Fonctionnement.** Enregistre ta phrase, attend le silence demandé, puis la redit avec une autre voix. Si tu reprends, elle se tait en 70 ms.
- **Résultat.** Un partenaire de scène : ombre, enfant, géant, radio, message à l'envers.
- **Différence.** Un délai répète après un temps fixe. Réplique répond après la phrase, à partir d'un début de mot.
- **Utilisations.** Ad-libs automatiques, question-réponse, personnage intérieur, fiction audio.
- **Réglages.** Personnage, Patience, Départ (libre, au temps, à la mesure), Longueur, Répliques, Éloignement, Politesse, Largeur, Niveau.
- **Évolutions.** Réponse limitée au dernier mot reconnu, réponse sur l'accord suivant.
- **Difficulté.** ●●●●○
- **Implémentation.** Mémoire circulaire de 11 s, repérage des phrases et des mots, PSOLA, filtres et espace qui se referment à chaque réponse. Retard : aucun.
- **Technologies.** YIN, PSOLA, automate à états.

### Déjà-vu

- **Fonctionnement.** Prend un portrait du son 47 fois par seconde (12 notes, 10 zones de timbre). Quand le présent ressemble à un moment passé, il joue *la suite* de ce moment.
- **Résultat.** Des fragments du morceau remontent au bon endroit, accordés au présent.
- **Différence.** Le retard n'est pas un réglage : c'est la ressemblance qui le choisit. Voir la partie 8 pour les travaux proches.
- **Utilisations.** Contre-chant, nappe de souvenirs, pont, musique de film.
- **Réglages.** Mémoire (3 à 40 s), Ressemblance, Durée, Accordé, Brume, Largeur, Niveau.
- **Évolutions.** Mémoire de tout le projet, souvenirs venus d'une autre piste.
- **Difficulté.** ●●●●○
- **Implémentation.** FFT de 2 048 points, comparaison de trois portraits successifs, pénalité pour les souvenirs récents, trois têtes de lecture fondues. Retard : aucun.
- **Technologies.** Chromagramme, similarité cosinus.

### Gravité

- **Fonctionnement.** Chaque attaque est pesée en 12 ms : sombre = lourde, brillante = légère. Elle tombe, rebondit, roule sur un côté. Gravité négative : les rebonds s'écartent et montent.
- **Résultat.** Un charley sautille longtemps, un kick s'écrase.
- **Différence.** Les échos « balle » appliquent la même courbe à tout. Ici chaque son a sa masse, donc sa trajectoire.
- **Utilisations.** Percussions, transitions, interface de jeu vidéo, mots isolés.
- **Réglages.** Rythme, Chute, Élasticité, Gravité, Poids, Grain, Largeur, Niveau.
- **Évolutions.** Collisions entre rebonds, sols différents (sable, tôle).
- **Difficulté.** ●●○○○
- **Implémentation.** 8 balles, 24 grains lus dans une mémoire commune, filtre et hauteur par rebond. Retard : aucun.
- **Technologies.** Synthèse granulaire, modèle de chute.

### Traîne

- **Fonctionnement.** Ne garde que les voyelles : les harmoniques de la note chantée persistent, les consonnes et le souffle sont ignorés. La trace peut sonner à l'octave ou à la quinte.
- **Résultat.** Un voile chantant derrière une voix parfaitement nette.
- **Différence.** Une réverbe prolonge tout, y compris les « s ». La Traîne ne prolonge que la note.
- **Utilisations.** Chant intime avec un grand espace, nappe tirée de la voix, voix off lisible.
- **Réglages.** Durée (0,2 à 20 s), Voyelles, Note, Mouvement, Recul, Couleur, Largeur, Niveau.
- **Évolutions.** Trace qui suit les accords du morceau, trace différente par voyelle.
- **Difficulté.** ●●●●○
- **Implémentation.** FFT de 2 048 points, peigne calé sur la note, vraie fréquence de chaque raie, sommets déplacés d'un bloc. Retard : aucun sur la voix directe.
- **Technologies.** Vocodeur de phase, YIN.

### Orbites

- **Fonctionnement.** Le grave reste au centre. Chaque harmonique tourne à sa vitesse, plus lente quand elle est lointaine, comme les planètes.
- **Résultat.** Un son qui bouge de l'intérieur, sans se promener d'un bloc.
- **Différence.** Un auto-pan déplace tout le son. Ici ses composants bougent séparément, et le mono redonne exactement l'original.
- **Utilisations.** Chœurs, nappes, voix au casque, ambiance de jeu.
- **Réglages.** Vitesse, Synchro, Écart, Kepler, Graves fixes, Réaction, Corps (harmoniques ou bandes).
- **Évolutions.** Rendu binaural avec hauteur, orbites dessinées à la main.
- **Difficulté.** ●●●○○
- **Implémentation.** FFT de 2 048 points, seul le signal de côté est calculé puis ajouté à gauche et retiré à droite. Retard : 43 ms.
- **Technologies.** FFT, codage milieu-côté.

### Sympathie

- **Fonctionnement.** Relève les notes les plus présentes et accorde dessus 2 à 12 cordes virtuelles, que le son fait vibrer. Peut apprendre les notes d'une autre piste.
- **Résultat.** Une harpe invisible toujours dans l'accord ; une batterie qui chante la grille.
- **Différence.** Les cordes sympathiques virtuelles se règlent d'habitude à la main ou au clavier. Ici elles apprennent seules.
- **Utilisations.** Batterie accordée, voix habillée, guitare sèche, sound design.
- **Réglages.** Écoute, Cordes, Résonance, Mémoire, Octave, Brillance, Largeur, Niveau.
- **Évolutions.** Anticipation de l'accord suivant, cordes frottées.
- **Difficulté.** ●●●○○
- **Implémentation.** FFT de 4 096 points, histogramme des 12 notes, cordes en boucle de retard filtrée, étouffées avant d'être réaccordées. Retard : aucun.
- **Technologies.** Synthèse Karplus-Strong, chromagramme.

## 6. Essais

Chaque promesse a son test dans `packages/audio-engine/dsp/tests/neo.rs`. Un test rouge a fait corriger l'effet, jamais la promesse.

| Effet | Promesse | Mesure |
|---|---|---|
| Gorge | Effort sans changement de volume | De −100 à +100 : 0,15 dB d'écart au plus ; octave du dessous présente avec la rocaille |
| Théâtre | Exagère ou efface | Écart de hauteur 1,5 demi-ton → 3,4 (à 220 %) ou 0,2 (à 0 %) |
| Chimère | Change à chaque syllabe | 6 syllabes : la hauteur alterne de 7 demi-tons à chaque fois |
| Matière | Garde le débit et la note | Débit identique à 99 % ; octave juste à 0,01 demi-ton près |
| Foule | Grandit avec l'intensité | Doux 1,7 personne, normal 6,6, fort 8 |
| Boîte à consonnes | Reconnaît et cale | p, t, k reconnus ; consonne à 0,550 s jouée à 0,625 s, sur la grille |
| Réplique | Attend, puis se tait | Silence pendant la phrase, réponse ensuite, arrêt dès la reprise |
| Déjà-vu | Rappelle la suite | Après « A puis B », A seul ramène B, plus de 20 fois au-dessus des autres notes |
| Gravité | Pèse le son | Son clair 14 rebonds, son sourd 12 et plus serrés ; gravité inversée : ils s'écartent |
| Traîne | Voyelles seulement | Voyelle −9 dB, « s » inaudible ; note juste à 1 centième près |
| Orbites | Intact en mono | Écart nul au-dessus de 0,00001 |
| Sympathie | Apprend l'accord | Notes de l'accord présentes, notes étrangères absentes, y compris depuis une autre piste |

**Coût** : 0,8 à 2,1 % d'un cœur par effet avec les réglages d'origine (moteur natif, machine d'essai ; compte davantage dans un navigateur). Tous passent aussi les tests communs du moteur : réglages poussés aux extrêmes, bypass sans clic, chaque réglage a un effet.

**Pas encore vérifié** : l'écoute par une vraie personne, et de vraies voix au micro. Les essais utilisent des voix calculées. La reconnaissance des consonnes est la plus susceptible de demander un réglage de **Sensibilité** selon la voix et le micro.

Pour essayer un effet sur un fichier :

```sh
cd packages/audio-engine/dsp
cargo run --release --example essai -- voix.wav sortie.wav "reply:who=2,n=3;trail:dur=6"
```

## 7. Dernière évaluation

**Ce qui peut encore s'améliorer.** Le tri des consonnes avec de vrais enregistrements variés. Le grain de Théâtre au-delà de 250 %. Un personnage dessiné par l'utilisateur dans Chimère et Réplique.

**Combinaisons les plus fortes.** Elles sont livrées en presets.

- Gorge + Chimère : *Dialogue de créatures*.
- Matière + Traîne : *Voix sous-marine*.
- Orbites + Traîne à l'octave : *Chant en orbite*.
- Boîte à consonnes + Sympathie : une diction qui joue l'accord.

**Fonctions à inventer ensuite.** Une « oreille » partagée entre pistes : la batterie sait que la voix vient de finir sa phrase. Un enregistrement des décisions des effets (syllabes, réponses, rebonds) en notes modifiables.

**Limites techniques.** L'oreille suit une seule note à la fois : sur un accord, les effets de voix perdent la hauteur. Un effet en direct ne peut pas deviner la fin d'une phrase avant qu'elle arrive.

**Sur papier seulement.** Ces trois idées demandent un modèle d'IA entraîné. NewLabs marche sans serveur : elles attendront un modèle libre assez léger.

- *Interprète* : reprend l'émotion d'une prise de référence de la même personne. À réserver à sa propre voix.
- *Démêleur vivant* : isole la voix dans un mix en direct, pour appliquer une invention à elle seule.
- *Décor* : tu écris « tunnel de métro vide », l'espace est fabriqué.

## 8. Ce qui existait déjà

Recherche rapide faite le 24 décembre 2026, pas une étude de brevets. Presque chaque idée a un cousin : la nouveauté tient à la façon d'écouter et de réagir, pas au principe de base.

| Effet | Cousins connus | Ce que NewLabs ajoute |
|---|---|---|
| Gorge | [ANGUS](https://cream.ircam.fr/?p=787) (rugosité vocale), [modeleurs de gorge](https://www.soundonsound.com/node/4915601) | Un seul axe murmure-cri, à volume constant, qui suit la force de la personne |
| Théâtre | [Transformateur vocal de Logic](https://help.apple.com/logicpro/mac/9.1.6/en/logicpro/effects/chapter_10_section_3.html), qui élargit ou réduit la mélodie | Moyenne qui suit la personne, pente par phrase, tremblement, contraste |
| Chimère | [Voix multiples modulables](https://cdm.link/2023/06/bleass/) | Changement déclenché par la syllabe ou la phrase |
| Matière | Vocodeurs, [remplacement de source](https://www.musicradar.com/music-tech/zplanes-timbre-is-a-formant-shifting-plugin-with-a-few-tricks-up-its-sleeve) | Matières jouées à la note de la voix, sensibles à sa force |
| Foule | [CROWD](https://www.pluginboutique.com/products/18148), [Choir](https://www.antarestech.com/products/creative-vocal-effects/choir) | Le nombre de personnes suit l'intensité |
| Boîte à consonnes | [BillaBoop](https://mtg.upf.edu/node/399) (2005), [DubBox](https://www.soundonsound.com/news/vochlea-announce-dubbox) | Effet de piste sans apprentissage, « s » tenu, mélange avec la voix |
| Réplique | Délais dosés ou atténués pour remplir les silences | Attend la fin de la phrase, repart d'un début de mot, se tait à la reprise |
| Déjà-vu | [Délai par caractéristiques](https://dafx.de/paper-archive/details/ON4PbrCzKrT46yBKlgY7wg) (recherche DAFx), [DelayCat](https://www.kvraudio.com/product/delaycat-by-red-timbre-audio) | Joue la suite du souvenir, l'accorde, évite de radoter |
| Gravité | [Bouncing Ball Delay](https://plugins.audacityteam.org/nyquist-plugins/effect-plugins/delay-and-reverb), [GDelay](https://isotonikstudios.com/product/gdelay-by-ldm-design/) (avec antigravité) | Masse mesurée sur chaque attaque |
| Traîne | [TAILS](https://www.gearnews.com/unfiltered-audio-tails-shimmer-reverb-plugin), réverbe qui écarte attaques et dissonances | Tri voyelle/consonne par la note chantée, trace transposable |
| Orbites | [MSpectralPan](https://www.kvraudio.com/product/mspectralpan-by-meldaproduction), qui place chaque fréquence | Mouvement par harmonique suivie, mono intact |
| Sympathie | [Superchord](https://www.kvraudio.com/product/superchord-by-lmdsp), [Tessera](https://www.synthtopia.com/content/2026/07/20/audio-damage-intros-tessera-tuned-resonator-effect/) | Apprentissage automatique des notes, y compris d'une autre piste |

Aucun code, son ou preset de ces produits n'a été utilisé.
