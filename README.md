# NewLabs

**[Ouvrir le studio : newlabs.fr](https://newlabs.fr/)**

Studio de musique gratuit, en site web, en application Windows et en application Android : enregistrer, composer, mixer, masteriser, écouter, publier. Le studio et tous ses outils IA tournent sur l'appareil. Pas de publicité, pas de mesure d'audience.

**[Télécharger la dernière version, Windows et Android](https://github.com/trikestv/NewLabs/releases/latest)**

## Ce qui marche

- **Enregistrement** : micro en 32 bits flottants, décompte, punch in/out, boucle tracée au clic droit sur la règle, une prise par passage, montage composite, mesure de latence, récupération après plantage.
- **S'entendre en direct** : un bouton (ou `H`) renvoie sa voix dans le casque avec les effets de la piste armée. Elle passe par une copie de la piste qui n'attend ni les autres pistes ni le master, et l'autotune y travaille sans retard (0,1 ms au lieu de 28). La prise reste sans effet. Un larsen est coupé tout seul.
- **Édition** : plusieurs pistes ou clips choisis à la fois, couper, étirer, transposer, inverser, fondus, automation de chaque réglage, annuler/rétablir (200 étapes), **historique des versions** du projet.
- **Mêmes projets partout** : avec un compte, les projets et leurs sons passent tout seuls du site à l'application Windows et à Android (`apps/web/src/synchro.ts`, `apps/server/src/miens.js`). Deux versions modifiées chacune de son côté sont gardées toutes les deux, la corbeille suit, et rien ne part sans compte ni sur un appareil où c'est coupé.
- **Projets protégés** : corbeille de trente jours, « Tout sauvegarder » dans un seul fichier, alerte si le projet est ouvert dans deux onglets ou si la mémoire de l'appareil est presque pleine, écran de secours si l'affichage plante.
- **Banque de sons** : 3 249 vrais sons CC0 (2 549 coups, 700 boucles calées sur des mesures entières), 18 packs par style, recherche, filtres, favoris, imports et packs personnels `.nlpack`.
- **Instruments** : 62 sons et 12 batteries échantillonnés (CC0), un **synthé réglable** (2 oscillateurs sur ondes enregistrées, sub, bruit, filtre, LFO), un **arpégiateur**, sampler, éditeur de notes, clavier MIDI USB.
- **Moteur audio direct** (application Windows) : relié à la carte son par WASAPI, en partagé ou en exclusif, paquets de 64 à 1024 échantillons, micro suivi à l'échantillon.
- **Plugins VST3** (application Windows, 64 bits) : effets et instruments, fenêtre du plugin, réglages gardés dans le projet, retard compensé, export compris.
- **NewLabs dans FL Studio** (Windows, 64 bits) : un plugin VST3 avec les mêmes effets, tes presets et les effets de tes pistes NewLabs. Entrée sidechain, tous les réglages automatisables. L'application l'installe depuis ses Paramètres ; il marche aussi dans les autres logiciels VST3.
- **Mascottes** : seize petits compagnons dans le plugin, à choisir dans une galerie : Vega le chat, et un chien, un chaton, un hibou, un renard, un lapin, un panda, une grenouille, un ours, un pingouin, un raton laveur, un cerf, un koala, un hamster, un loup et un écureuil. Chacun mime la voix, suit le tempo du logiciel, regarde les réglages qu'on tourne, et a ses propres gestes : le hibou tourne la tête, la gorge de la grenouille gonfle avec les basses, les bois du cerf montent avec le niveau. Le choix est gardé d'une ouverture à l'autre. Un bouton les montre en grand, un autre les masque. Yeux roses : la sortie sature. Néons éteints : les effets sont coupés.
- **Petits ordinateurs** : les pistes muettes ne calculent plus leurs effets, l'écran n'est redessiné que si quelque chose bouge, et l'affichage s'allège seul (Paramètres, Confort, Affichage). La fenêtre s'adapte aux écrans dès 1024 × 552.
- **Fichiers de projet** : `.newlabs` et `.nlpreset` ont leur icône et s'ouvrent d'un double-clic sur Windows.
- **Importer un preset** : fichier `.nlpreset`, ou liste d'effets et de réglages collée, en français ou en anglais, même copiée depuis des captures d'un autre logiciel. Chaque preset s'exporte en fichier.
- **Partager un preset à la communauté** : bouton « Partager » du panneau Effets, avec un nom et un style. Tout le monde le retrouve dans les presets, catégorie « Communauté », l'essaie d'un clic et peut le garder. Son auteur le retire quand il veut.
- **DeEsser sur mesure** : la personne dit cinq « S » et cinq « CH », NewLabs mesure ses fréquences, puis adoucit ces deux sons séparément, sans retard. Le profil de voix est gardé et suit le compte, l'application et le plugin FL Studio.
- **Presets partagés** entre le site, l'application et le plugin : par un fichier de l'ordinateur, et par le compte quand le serveur est en ligne.
- **91 effets**, dont [12 inventions NewLabs](INVENTIONS.md), 159 presets modifiables, correction de justesse, réduction de bruit, sidechain, bus et envois.
- **Coupe précise** : plus on zoome, plus la barre de lecture, les coupes et les clips se placent finement (environ 2 millisecondes au zoom maximal, à 120 BPM), sur une onde lue échantillon par échantillon. `S` coupe là où est la barre, même pendant la lecture. À l'arrêt, la barre revient à son point de départ.
- **Assistant** (touche `I`) : demandes en langage courant (« baisse la voix de 3 dB, ajoute de la réverbe »), analyse mesurée du mix et de la voix avec corrections en un clic. Un modèle de langage de ton choix (Ollama, LM Studio ou un service compatible, essayé avec Qwen3 4B) peut l'aider sur les phrases libres.
- **Compositeur** : accords, mélodie, basse et batterie écrits par trois réseaux entraînés pour NewLabs, 21 styles, suite d'un clip existant, notes modifiables.
- **Paroles** : syllabes, schéma de rimes, dictionnaire de rimes français et anglais, prompteur.
- **Séparation IA** (voix et instrumental, 4 ou 6 pistes, deux qualités) et **détection d'accords** (écoute rapide ou précise), sur l'appareil, sur tous les cœurs, avec exports.
- **Mastering** : 8 styles calés en LUFS.
- **Lecteur** : bibliothèque, file d'attente, playlists, favoris, pochettes, commandes du clavier et du téléphone. **Platines** : deux morceaux calés sur les temps, égaliseur, filtre, écho, boucles, repères, enregistrement du mix.
- **Compte** : bouton **Connexion** en haut à droite de l'accueil, dans les applications comme sur le site. Avec un mot de passe, ou par Google et Discord si le serveur a le HTTPS, avec un nom, une photo et un identifiant unique. Le studio marche sans compte ; l'assistant, la séparation et les accords en demandent un.
- **Collaborer** (menu ☰ du studio) : on invite quelqu'un par son identifiant, il reçoit une notification, accepte, et ouvre le projet quand il veut. Chacun voit en direct ce que fait l'autre : souris, piste, clips choisis, effet réglé, barre de lecture, et chaque geste en toutes lettres (« Ilyès a coupé un clip sur Cloches »).
- **Découverte** : un projet par écran, à faire défiler, avec ses pistes dessinées. On écoute, on aime, on commente, et on ouvre une copie dans son studio si l'auteur l'a permis.
- **Communauté** : profils, publications, commentaires, abonnements, messages, groupes, défis et concours, offres de sons et de services.
- **Premium** (facultatif, quand le serveur est en ligne) : plus d'espace, plus de projets en ligne, statistiques détaillées. Au mois ou à l'année, payé par virement sans frais ni prélèvement automatique, codes promo. Le studio reste gratuit et complet.
- **Administration** : membres, signalements, contenus, défis, formules, codes promo, virements, journal, état du serveur.
- **Import** : WAV, MP3, OGG, FLAC, M4A, AIFF, MIDI, .newlabs. **Export** : WAV, MP3, FLAC, MIDI, pistes séparées, .newlabs, plus OGG et M4A si le navigateur sait les encoder.
- **Téléphone et tablette** : interface adaptée, site installable, studio utilisable hors connexion.
- **Mises à jour** : l'application Windows, installée ou portable, se met à jour toute seule au lancement ; sur Android, une fenêtre propose le nouveau fichier ; le serveur prend la nouvelle version après une sauvegarde.
- **Accessibilité** : taille des pages, contraste renforcé, moins de mouvement, navigation au clavier, couleurs au choix. Français et anglais.

Le détail des 50 domaines travaillés, avec ce qui manque, est dans [AMELIORATIONS.md](AMELIORATIONS.md). Les 50 défauts trouvés puis corrigés dans la 4.3 sont dans [docs/50-POINTS.md](docs/50-POINTS.md).

## Pas encore fait

- **Comptes, Découverte et Collaborer** : prêts dans les applications, sans HTTPS ni nom de domaine. Il faut que le serveur tourne : **[docs/LANCER_LE_SERVEUR.md](docs/LANCER_LE_SERVEUR.md)**, pas à pas. Tant qu'il est éteint, les outils IA restent ouverts sans compte. « Continuer avec Google » demande un nom de domaine et le HTTPS, parce que Google l'exige ; le micro sur le site aussi, parce que les navigateurs l'exigent. Les deux s'activent depuis Administration, Réglages, avec un nom gratuit.
- **Vente de Premium** : le paiement par virement est prêt et essayé de bout en bout, sauf avec un vrai compte en banque. Il manque l'IBAN, à saisir dans l'administration, et un vendeur déclaré ([docs/SERVEUR.md](docs/SERVEUR.md)). Personne ne prélève l'argent à ta place : tu confirmes les virements reçus, à la main ou avec le relevé de ta banque.
- **Signature de l'exe** : Windows SmartScreen affiche un avertissement. La demande de certificat gratuit est prête, elle doit être faite par le propriétaire du dépôt ([docs/SIGNATURE.md](docs/SIGNATURE.md)).
- **Google Play et application iPhone** : l'APK est joint aux releases, hors du magasin. Sur iPhone, le site s'installe sur l'écran d'accueil ; une application y demanderait un compte développeur Apple payant sans rien ajouter.
- **Pilotes ASIO** : leur kit de développement est sous GPLv3, ce qui changerait la licence de l'exe. Le mode exclusif de WASAPI réserve déjà la carte et accepte des paquets de 128 échantillons.
- **Plugins** : pas d'automation de leurs réglages, pas de VST2 (format abandonné, sans licence libre). L'hôte est essayé avec nos deux plugins d'essai, pas encore avec ceux du commerce.
- **Plugin FL Studio** : essayé sur un vrai Windows dans notre propre hôte, pas encore dans FL Studio lui-même. Il porte les effets et les presets, pas les instruments de NewLabs.
- Les sons de la banque et les effets sont contrôlés par mesure et par un modèle d'écoute, pas un par un à l'oreille.

## Installer et lancer

Il faut Node 22 et Rust (`rustup target add wasm32-unknown-unknown`).

```sh
npm install
npm run wasm      # compile le moteur (déjà fourni dans packages/audio-engine/src/dsp.wasm)
npm run dev       # http://localhost:5173
```

## Héberger la communauté

Tout est en JavaScript et tient dans une commande, avec Node 22.13 ou plus récent :

```sh
node server.js
```

Elle lance le site, les comptes, les sauvegardes de nuit, et relance le serveur s'il tombe. Ni nom de domaine ni HTTPS ne sont nécessaires : les applications chiffrent elles-mêmes leurs échanges ; si tu en as un, elle s'occupe aussi du certificat. Ailleurs que dans ce dépôt, `server.js` seul suffit : il va chercher le reste dans la dernière version. Base SQLite, fichiers sur le disque, aucun service extérieur obligatoire.

- **Pas à pas pour débuter, avec Pterodactyl, Windows ou Linux : [docs/LANCER_LE_SERVEUR.md](docs/LANCER_LE_SERVEUR.md)**.
- Tous les réglages, HTTPS, sauvegardes, virements, dépannage : **[docs/SERVEUR.md](docs/SERVEUR.md)**.
- API : **[docs/API.md](docs/API.md)**.
- Le son, ses pannes possibles et leurs essais : **[docs/SON.md](docs/SON.md)**.
- Application Android, signature, Google Play : **[apps/android/README.md](apps/android/README.md)**.

L'adresse du serveur est écrite une seule fois, dans [`newlabs.config.json`](newlabs.config.json) (ou dans la variable `NEWLABS_SERVER` à la compilation) : le site et les deux applications la lisent là. Les utilisateurs ne la voient jamais. `https://…` ou `http://adresse:port` conviennent. En `http://`, tout passe par un canal chiffré ([docs/API.md](docs/API.md)) ; ajoute `"cle"`, la clé publique écrite par le serveur à son démarrage, pour que personne ne puisse se faire passer pour lui, même à la première connexion.

## Tester

```sh
npm run test:dsp                    # Rust : chaque effet et chaque réglage
npm run test:unit                   # formats, presets, rendu, compositeur, assistant
npm run test:server                 # comptes, droits, projets à plusieurs
npx playwright install chromium
npm run build && npm run test:e2e   # scénarios complets dans Chrome
```

## Compiler l'exe

Sous Windows, avec les Build Tools C++ de Microsoft : `npm run desktop:build`. L'installateur sort dans `apps/desktop/src-tauri/target/release/bundle/nsis`.

Sans PC Windows : pousse sur `main`. Le workflow `.github/workflows/windows.yml` lance les tests, compile sur Windows, puis crée une release avec l'installateur et la version portable. Si la version du dépôt est déjà sortie, il prend la suivante (1.3.0 → 1.3.1). Un push qui ne touche que les `.md`, `tests/` ou `.github/` ne crée pas de release. Avant la release, `tools/essai-windows.mjs` installe le setup sur Windows, lance l'application et s'en sert. Pour choisir un numéro : `node tools/version.mjs 1.4.0`.

Depuis Linux : installe `mingw-w64` et `nsis`, puis `sh apps/desktop/build-linux.sh`.

## Mettre le site en ligne

`npm run build`, puis envoie `apps/web/dist` sur n'importe quel hébergeur statique (GitHub Pages, Cloudflare Pages, Netlify, Nginx). Le micro exige le HTTPS. Pour que la recherche de la guitare et du piano utilise tous les cœurs du processeur quand il n'y a pas de carte graphique, l'hébergeur doit envoyer `Cross-Origin-Opener-Policy: same-origin` et `Cross-Origin-Embedder-Policy: require-corp` ; sans eux, tout marche mais plus lentement. Le bouton de téléchargement pointe vers la dernière release de ce dépôt ; pour une autre adresse, compile avec `NEWLABS_DOWNLOAD_URL=https://… npm run build`.

## Architecture

| Dossier | Rôle |
| --- | --- |
| `packages/audio-engine/dsp` | moteur en Rust : effets, instruments, mixeur, analyse |
| `apps/web/public/sounds` | instruments enregistrés (MP3), chargés à la demande et gardés hors ligne |
| `packages/audio-engine/src/banks.json` | découpage de ces fichiers : note, vélocité, variante, boucle, relâchement |
| `apps/web/public/biblio` | banque de sons : paquets MP3, catalogue, sources |
| `apps/web/public/modeles`, `compo.bin` | modèles d'IA : graphe de séparation, poids des accords, compositeur |
| `server.js` | démarre le serveur |
| `apps/server` | serveur : comptes, communauté, projets à plusieurs, Premium, administration |
| `tools/` | fabrication des banques et des modèles à partir des fichiers d'origine |
| `packages/audio-engine/src` | AudioWorklet, synchronisation du projet, rendu hors ligne, encodeurs |
| `packages/project-format` | modèle de projet, .newlabs, WAV, MIDI |
| `packages/ui` | boutons rotatifs, faders, menus |
| `apps/web` | site et studio (React, Zustand) |
| `packages/natif` | le même moteur hors du navigateur : carte son Windows, micro, plugins VST3 |
| `packages/plugin` | le plugin VST3 pour FL Studio et les autres logiciels |
| `apps/desktop` | application Windows (Tauri 2) |
| `apps/android` | application Android (une fenêtre sur le site) |

La lecture et l'export passent par le même code WebAssembly : l'export sonne comme la lecture. Le catalogue d'effets vit dans `fx.rs` ; l'interface le lit, donc ajouter un effet dans ce fichier suffit pour le voir apparaître.

La sauvegarde utilise IndexedDB, y compris pour l'écriture continue des prises. Le cahier des charges citait aussi OPFS : il n'apportait rien ici et manque dans certains navigateurs.

## Pages et aide

- `App.tsx` : pages et aiguillage. `Nav.tsx` : navigation des trois tailles d'écran, page « Outils IA », tâches en cours. `Accueil.tsx` : accueil et miniature de projet. `Sons.tsx` : pages Instruments et Effets.
- `Guide.tsx` : infobulles, visites guidées (`TOURS`, une étape = un élément, un texte, une condition), recherche rapide.
- Textes : toujours passer par `t(fr, en)`, qui pose les espaces insécables du français ; nombres par `fmt`, `dec` ou `nb`, qui suivent la langue. La langue de départ est celle de l'appareil.
- `Filet.tsx` : écran de secours si une page plante. `soin.ts` : écran gardé allumé pendant une prise ou la lecture.
- Corbeille : un projet supprimé porte `jete` (la date) et `db.projects()` ne le rend plus ; `videCorbeille` l'efface après trente jours, avec les sons dont plus personne ne se sert.
- Les règles visuelles sont dans [DESIGN.md](DESIGN.md).

## Studio

- `Studio.tsx` : barre du haut, en-têtes de piste, timeline, zoom, vue d'ensemble, raccourcis, barre du bas.
- `zoom.ts` : aimant « Auto » (le pas s'affine avec le zoom, jusqu'à 1/1024) et partie visible des clips larges, seule dessinée. `store.ts` : `seek` place la barre et fixe où elle reviendra à l'arrêt, `saute` la déplace sans y toucher (boucle, punch).
- `Clips.tsx` : clips (déplacer, étirer, fondus) et menus du clic droit. `follow()` suit la souris jusqu'au relâchement et fait défiler la vue près des bords.
- `Panels.tsx`, `Editors.tsx` : panneau du bas. `Dialogs.tsx` : fenêtres Effets, Sons, Nouvelle piste, Raccourcis, Export.
- `Roll.tsx` : éditeur de notes commun aux instruments et à la batterie. Une note de batterie dont la longueur compte porte `h: 1`, les autres sonnent en entier.
- `folders.tsx` : dossiers de sons de l'ordinateur (application Windows). Les commandes sont dans `apps/desktop/src-tauri/src/sounds.rs`, qui refuse tout fichier hors des dossiers choisis.
- `MesSons.tsx`, `noms.ts`, `Dossiers.tsx` : les sons de l'utilisateur (dossiers et imports) dans les pistes Sampler, Instrument virtuel et Boîte à rythmes. Le début répété des noms est retiré à l'affichage, le type vient du nom et du dossier, et la note est mesurée (`analysis.rs`, `note`) pour que le son tombe juste au clavier.
- `tools/logo/build_logo.py` : refait le logo et les icônes à partir de `tools/logo/newlabs.webp`.
- `presets.ts` : 159 presets de chaîne et réglages prêts de chaque effet. Leur volume a été égalisé : si tu en ajoutes un, compare-le au son sans effets.
- `Viz.tsx` : visuel animé de chaque effet, dessiné avec les formules du moteur (`dsp/src/fx.rs`). Si une formule change là-bas, change-la aussi ici. Rien ne s'anime à l'arrêt ni si le système demande moins de mouvement.
- `icons.tsx` : vignette et description de chaque effet et de chaque son. Un test échoue si l'un d'eux n'a pas de fiche.
- Fondus : `fadeShape` (`packages/project-format`) et `fade` (`dsp/src/engine.rs`) doivent rester identiques.

## Assistant, composition et platines

- `ordres.ts` : une phrase devient une ou plusieurs actions exactes, par règles, en français et en anglais. `tests/unit/assistant.test.ts` contient les phrases comprises : ajoutes-y celle qui te manque avant de changer une règle.
- `llm.ts` : modèle de langage facultatif. Il répond par des phrases relues par `ordres.ts` ; il ne touche jamais au projet et ne peut rien supprimer.
- `mesure.ts` et `analyse.ts` : chaque piste est rendue à part par le vrai moteur, puis mesurée ; les conseils sont des seuils sur ces mesures.
- `compo.ts` exécute les trois réseaux, `composer.ts` les relie au projet. Fabrication : [tools/compo](tools/compo/README.md).
- `dj.ts` : platines, en Web Audio. `joue.ts` : lecteur et bibliothèque.
- `net.ts`, `duo.ts`, `publier.ts` : liaison avec le serveur, projets à plusieurs, publication. `lien.ts` choisit le chemin (HTTPS direct, ou canal chiffré en `http://`), `enveloppe.ts` chiffre, `apps/server/src/canal.js` déchiffre. Dans l'exe, `reseau.rs` porte ces paquets, parce que WebView2 interdit le `http://` à une page sûre ; sur Android, `reseau.xml`, écrit à la compilation, n'autorise que ce serveur. `Premium.tsx` : formules, paiement, espace abonné. `Admin.tsx` : administration, chargée seulement pour l'équipe.
- Côté serveur : `abo.js` (formules, droits, codes, commandes), `virement.js` (IBAN, QR code), `admin.js`, `db.js` (migrations), `outils.js` (sauvegarde). Autour : `server.js`, `lance.js` (surveillance), `certificat.js` (HTTPS), `adresse.js` (son activation depuis l'administration), `reglages.js`. Après l'activation, `Passage.tsx` emmène les projets de l'ancienne adresse du site à la nouvelle. Un droit se vérifie toujours là, jamais dans l'interface.
- `pwa.ts` et `sw.js` : installation et hors connexion.

## Moteur natif et plugins

- `packages/natif/src/coeur.rs` reprend `core.js` ligne pour ligne : si l'un change, change l'autre. `proto.rs` et `natif.ts` décrivent les paquets échangés avec la page. `son.rs` : cartes son. `flux.rs` : le micro et la sortie ont chacun leur horloge, l'écart est rattrapé en continu.
- Le moteur garde son état par fil (`thread_local` dans `ffi.rs`) : la lecture et un export tournent ensemble sans se toucher.
- `vst.rs` : une moitié du plugin vit sur le fil principal, l'autre sur le fil audio. La recherche lit chaque plugin dans un programme à part (`NewLabs.exe --lis-plugin`) : s'il plante, NewLabs continue. Côté page : `plugins.ts` et `Plugins.tsx`.
- `essai-vst` : deux plugins minuscules pour les essais. `cargo run --release --example carte` essaie une carte son, `--example plugins <dossier>` essaie tous les plugins d'un dossier.
- Une carte son d'essai, sans matériel : `NEWLABS_ESSAI_SON=1`.

## Plugin pour FL Studio

- `packages/plugin` : `rack.rs` (le son, par paquets de 128 comme l'application, donc le même résultat), `modele.rs` (l'état, les numéros de réglages vus par le logiciel : ne jamais les changer, les projets les enregistrent), `pont.rs` (messages avec la page), `vst.rs`, `fenetre.rs` (WebView2).
- La page est `apps/web/plugin.html` et `src/plugin` : les cartes d'effets du studio, reliées au plugin au lieu du moteur de la page (`host.dehors`). `npm run build:vst3` la compile, puis la range dans le plugin.
- Affichage : `allure.ts` tient la seule boucle d'image du studio. Passe par `useFrame`, `useMeter` ou `chaqueImage`, et écris avec `ecris` et `pose`, qui ne touchent la page que si la valeur change. Moteur : `set_repos` fait dormir une piste muette depuis douze secondes, en écoute seulement ; l'export calcule tout.
- Fichiers Windows : icônes dessinées par `tools/logo/build_fichiers.py`, association dans `apps/desktop/src-tauri/fichiers.nsh`, ouverture dans `ouvre.rs`.
- Mascottes : `pont.rs` envoie 24 bandes du son (`bandes`, `modele.rs`) quand la page les demande ; `moteur.ts` écoute, bouge et dessine deux calques (plein, lumineux) ; `moteur.glsl.ts` ajoute halo, échos, ondes de choc, fumée, rayons et reflets avec WebGL2, aux couleurs de la mascotte. Trois niveaux : 2 (tout), 1 (allégé), 0 (dessin simple, sans carte graphique) ; il descend seul si l'ordinateur ne suit pas. 60 images par seconde quand ça sonne, 15 au repos, 8 quand elle dort. Jamais plus de trois éclats par seconde, et rien ne saute si le système demande moins d'animations. Pour un essai : `localStorage['nl-vega-niveau']` impose un niveau.
- Ajouter un animal : une fiche dans `animaux.ts` (moitié gauche du dessin, couleurs, yeux, tempérament, petits gestes, réaction au clic). `animal.ts` la dessine avec le trait de Vega, `trait.ts` tient ce qui est commun, `vega.ts` le modèle. `Mascotte.tsx` : la place dans la fenêtre et la galerie. Le choix est dans `localStorage`, clé `nl-mascotte`.
- Plugin et rendu : un logiciel réinitialise le plugin au début et à la fin d'un rendu, sans changer de fréquence ; `frequence` renvoie donc toujours la chaîne entière (`packages/plugin/tests/rendu.rs`).
- Import et export de presets : `echange.ts` lit et écrit (fichier, liste, JSON d'un autre logiciel), `Echange.tsx` montre. Pour qu'un nouveau mot soit reconnu : `MOTS` pour un effet, `REGLE` pour un réglage. Un plugin VST3 n'est jamais lu depuis un fichier reçu.
- Taille de la fenêtre : notée dans `%LOCALAPPDATA%\NewLabs\plugin\taille.txt` à la fermeture, en points et non en pixels, pour tenir d'un écran à l'autre. Celle de l'application est dans `place.rs`.
- DeEsser sur mesure (`sibil`) : moteur dans `dsp/src/sibil.rs`, mesures dans `sibil.ts`, déroulé de la calibration dans `calib.ts`, micro dans `captation.ts`, carte et fenêtre dans `Sibil.tsx`. Les réglages de type 6 du catalogue sont le profil de voix : jamais montrés, jamais écrits dans un preset, remplis à l'ouverture avec la voix de la personne (`habille`). `sibil.rs` et `sibil.ts` partagent la largeur des bandes et `SERRE`.
- Presets de la communauté : ce sont des offres de type `preset` avec leur chaîne dans `fx` (pas de fichier). Le serveur contrôle la forme, `presetcom.ts` les relit avec `lisPresets` : effets connus et réglages dans leurs limites seulement. Fenêtre : `PresetPart.tsx`. Essai à deux personnes : `tests/e2e/presets.spec.ts`.
- Presets : `commun.ts` réunit deux copies sans rien perdre (dates et suppressions), `partage.ts` les fait circuler. Fichier commun : `%APPDATA%\NewLabs\presets.json`. Compte : route `/me/presets`.
- L'application contient le plugin et le copie dans `C:\Program Files\Common Files\VST3` (`apps/desktop/src-tauri/src/plugin.rs`), avec l'accord de Windows. Un logiciel ouvert ne gêne pas la mise à jour.
- Essais : `cargo test` dans `packages/plugin`, `tests/e2e/plugin.spec.ts` (la page reliée au vrai plugin), `tools/essai-plugin.mjs` (sur un vrai Windows, tenu ouvert par notre hôte).

## Mises à jour

- Source : la dernière version publiée sur GitHub. L'application Windows et le serveur lisent sa fiche, `version.json` (`tools/liste-version.mjs`), puis, si elle manque, l'API de GitHub, qui refuse au-delà de 60 demandes par heure et par adresse IP. Android lit l'API : les fichiers d'une release ne sont pas lisibles depuis une page.
- Pour passer un jour par le serveur de NewLabs : il sert le même `version.json` et les fichiers, puis change `LISTES` et `FICHIERS` dans `packages/natif/src/maj.rs`, `LISTE` dans `Maj.tsx`, `SOURCES` dans `server.js`, et publie une dernière fois sur GitHub pour que les applications déjà installées suivent.
- Windows : `packages/natif/src/maj.rs` cherche, télécharge (avec reprise) et contrôle l'empreinte SHA-256 ; `apps/desktop/src-tauri/src/maj.rs` installe. Installée, l'application lance le setup avec `/P /R /UPDATE` ; portable, elle échange son propre fichier. Après deux installations sans effet, elle renonce et propose le téléchargement.
- `Maj.tsx` : l'écran, seulement si la personne n'a encore rien touché. Sinon, la version attend un clic ou le prochain lancement.
- La version reste en brouillon tant que tous ses fichiers ne sont pas envoyés. Si l'APK n'a pas pu être refait, les notes disent « Inchangé depuis » et le téléphone ne propose rien.
- Essais : `cargo test` dans `packages/natif`, `tests/e2e/maj.spec.ts`, `tools/essai-maj.mjs`, qui met vraiment à jour l'application sur Windows depuis une fausse liste, et `tools/essai-maj-github.mjs`, qui part d'une version publiée et de GitHub (workflow « Moteur natif », champ « depuis »).

## Outils IA

- `Ia.tsx` : les deux pages. `ia.ts` : état et actions, qui continuent quand on change de page. La dernière séparation et la dernière liste d'accords sont gardées dans IndexedDB.
- Séparation, étape 1 (voix, batterie, basse, reste) : réseau SCNet réécrit en Rust, `dsp/src/separe.rs`, et son produit de matrices, `calcul.rs`. `pistes.ts` découpe le morceau en fenêtres de 11 s et les répartit sur plusieurs fils (`pistes.worker.ts`). Dans l'appli Windows, `packages/natif/src/separe.rs` fait le même travail en natif, avec les instructions AVX2. Le reste est calculé par différence : les pistes additionnées redonnent le morceau.
- Deux modèles : le petit est dans l'application (`public/modeles/pistes-4.bin`, 10 Mo) ; le grand (`modeles/pistes-grand-1.bin`, 41 Mo) est lu sur la branche `main` de ce dépôt à la demande, vérifié par son empreinte, puis gardé. Un nouveau modèle prend un nouveau nom de fichier.
- Séparation, étape 2 (guitare et piano, mode 6 pistes) : `sep.worker.ts` télécharge et vérifie HTDemucs, puis le fait tourner avec ONNX Runtime Web sur la carte graphique (WebGPU), sinon sur le processeur. Il repère la guitare et le piano dans le morceau ; `partage` (`separation.ts`) leur donne ensuite leur part du reste.
- Mémoire : 300 Mo par fil à l'étape 1 (le double avec le grand modèle), environ 540 Mo pour HTDemucs, puis 4 octets par échantillon et par piste. Le mode d'exécution « parallel » est voulu : sans lui, le moteur garde 1,8 Go.
- `dsp/src/chords.rs` : spectres, accordage, temps, réseau BTC ; `reseau.rs` : second réseau, en deux exemplaires. Leurs avis sont réunis par demi-temps, puis chaque tour de boucle profite des autres, et la tonalité départage les cas serrés. `accords.ts` répartit l'écoute sur plusieurs fils (`accords.worker.ts`). L'écoute « Précise » retire d'abord la voix et la batterie avec l'étape 1 de la séparation. `ia.ts` pilote le tout, `theorie.ts` écrit les noms, les notes et la tonalité, `exportAccords.ts` fabrique le PDF, le texte et le MIDI, `lecteur.ts` joue les pistes ensemble.
- Refaire les modèles : `tools/build_scnet.py`, `tools/build_stems.py`, `tools/build_chords.py`. `tests/e2e/jouet.ts` et `tools/build_jouet.py` fabriquent les petits réseaux des tests.

## Instruments

Les 62 sons et les 12 batteries jouent des échantillons de banques libres. Seul le synthé réglable fabrique son timbre, à partir d'ondes enregistrées (`LICENSES.md` donne la source de chacun). Un son n'est téléchargé que s'il est utilisé, puis il reste dans le navigateur (IndexedDB). La lecture attend que les sons du morceau soient chargés. S'il est introuvable, l'instrument reste muet et un message l'indique.

Les kits de production et les instruments ajoutés en 1.5.0 sont fabriqués par `tools/build_kits.py`, ceux ajoutés en 1.10.0 (synthés, 808, chœurs, bois, cuivres) par `tools/build_synths.py`.

Pour ajouter un instrument : déclare ses prises dans `tools/sounds_list.py`, lance `python3 tools/build_sounds.py <sources> <sortie>`, copie les MP3 dans `apps/web/public/sounds` et `banks.json` dans `packages/audio-engine/src`, lance `python3 tools/level_banks.py apps/web/public/sounds packages/audio-engine/src/banks.json`, puis ajoute le son À LA FIN de `PATCHES` (les projets enregistrent son numéro, `dsp/src/inst.rs`), avec son icône et sa description dans `SNI` (`apps/web/src/icons.tsx`). `LISTE=niveaux.txt npx vitest run niveaux` rend chaque instrument et écrit son volume et sa justesse.
