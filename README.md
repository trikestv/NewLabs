# NewLabs

Studio de musique gratuit, en site web et en application Windows. Tout fonctionne sur l'appareil : pas de compte, pas de serveur, pas de publicité.

**[Télécharger la dernière version pour Windows](https://github.com/trikestv/NewLabs/releases/latest)**

## Ce qui marche

- **Enregistrement** : micro en 32 bits flottants, décompte, punch in/out, boucle tracée au clic droit sur la règle, une prise par passage, montage composite, mesure de latence, récupération après plantage.
- **Édition** : plusieurs pistes ou plusieurs clips choisis à la fois (volume, muet, solo, couleur, déplacer, couper, copier, supprimer), couper, étirer, transposer, inverser, fondus et fondus enchaînés, automation de chaque réglage, annuler/rétablir (200 étapes).
- **Instruments** : 62 sons et 12 batteries, tous joués par des échantillons de banques libres (CC0), liste à côté des réglages avec recherche, familles, favoris et écoute sur les notes de la piste, sons personnels sur les pads, sampler avec découpage automatique, éditeur de notes (longueur, force, pinceau, ciseaux), clavier MIDI USB, dossiers de sons dans l'application Windows.
- **90 effets**, dont [12 inventions NewLabs](INVENTIONS.md), avec réglages prêts, 159 presets modifiables, micro mono rendu stéréo, correction de justesse avec formants, sidechain, bus et envois.
- **Séparation IA** : voix et instrumental, 4 ou 6 pistes (voix, batterie, basse, guitare, piano, autres), sur l'appareil. Écoute synchronisée, muet, solo, boucle, export WAV, MP3 et ZIP, ouverture dans le studio.
- **Détection d'accords** : 14 types d'accords, basse, tonalité, tempo, moments exacts. Lecture ralentie sans changer la hauteur, corrections à la main, export PDF, texte et MIDI. Fonctionne sur un morceau ou sur une piste séparée.
- **Mastering** : 8 styles calés en LUFS, comparaison à volume égal.
- **Import** : WAV, MP3, OGG, FLAC, M4A, MIDI, .newlabs. **Export** : WAV, MP3, FLAC, MIDI, pistes séparées, .newlabs, plus OGG et M4A si le navigateur sait les encoder.
- **Application Windows** : fenêtre et barre de titre propres à NewLabs, fermeture qui enregistre d'abord le projet.
- **Prise en main** : accueil qui reprend le dernier projet, visites guidées dans le vrai studio, recherche rapide `Ctrl+K`, infobulles avec les raccourcis, français et anglais, thème sombre et clair.

## Pas encore fait

- **Comptes, cloud, collaboration, communauté** (phases 9 et 10) : il faut un projet Supabase.
- **Moteur audio natif dans l'exe** (cpal, WASAPI exclusif, ASIO) : l'application utilise WebView2, donc la latence de Chrome. L'objectif de 15 ms aller-retour n'est pas atteint. Le crate `newlabs-dsp` compile déjà en natif, c'est la base pour le faire.
- **Signature de l'exe** : Windows SmartScreen affiche un avertissement.
- **Séparer les cordes ou les cuivres** : aucun modèle libre fiable ne le fait, ils restent dans « Autres ». La piste de piano est la plus fragile du modèle.
- Les effets sont testés par mesure, pas à l'oreille : les réglages d'usine méritent une écoute.

## Installer et lancer

Il faut Node 22 et Rust (`rustup target add wasm32-unknown-unknown`).

```sh
npm install
npm run wasm      # compile le moteur (déjà fourni dans packages/audio-engine/src/dsp.wasm)
npm run dev       # http://localhost:5173
```

## Tester

```sh
npm run test:dsp                    # Rust : chaque effet et chaque réglage
npm run test:unit                   # formats, presets, rendu
npx playwright install chromium
npm run build && npm run test:e2e   # scénarios complets dans Chrome
```

## Compiler l'exe

Sous Windows, avec les Build Tools C++ de Microsoft : `npm run desktop:build`. L'installateur sort dans `apps/desktop/src-tauri/target/release/bundle/nsis`.

Sans PC Windows : pousse sur `main`. Le workflow `.github/workflows/windows.yml` lance les tests, compile sur Windows, puis crée une release avec l'installateur et la version portable. Si la version du dépôt est déjà sortie, il prend la suivante (1.3.0 → 1.3.1). Un push qui ne touche que les `.md`, `tests/` ou `.github/` ne crée pas de release. Avant la release, `tools/essai-windows.mjs` installe le setup sur Windows, lance l'application et s'en sert. Pour choisir un numéro : `node tools/version.mjs 1.4.0`.

Depuis Linux : installe `mingw-w64` et `nsis`, puis `sh apps/desktop/build-linux.sh`.

## Mettre le site en ligne

`npm run build`, puis envoie `apps/web/dist` sur n'importe quel hébergeur statique (GitHub Pages, Cloudflare Pages, Netlify, Nginx). Le micro exige le HTTPS. Pour que la séparation utilise tous les cœurs du processeur quand il n'y a pas de carte graphique, l'hébergeur doit envoyer `Cross-Origin-Opener-Policy: same-origin` et `Cross-Origin-Embedder-Policy: require-corp` ; sans eux, tout marche mais plus lentement. Le bouton de téléchargement pointe vers la dernière release de ce dépôt ; pour une autre adresse, compile avec `NEWLABS_DOWNLOAD_URL=https://… npm run build`.

## Architecture

| Dossier | Rôle |
| --- | --- |
| `packages/audio-engine/dsp` | moteur en Rust : effets, instruments, mixeur, analyse |
| `apps/web/public/sounds` | instruments enregistrés (MP3), chargés à la demande et gardés hors ligne |
| `packages/audio-engine/src/banks.json` | découpage de ces fichiers : note, vélocité, variante, boucle, relâchement |
| `apps/web/public/modeles` | modèles d'IA : graphe de séparation, poids des accords |
| `tools/` | fabrication des banques et des modèles à partir des fichiers d'origine |
| `packages/audio-engine/src` | AudioWorklet, synchronisation du projet, rendu hors ligne, encodeurs |
| `packages/project-format` | modèle de projet, .newlabs, WAV, MIDI |
| `packages/ui` | boutons rotatifs, faders, menus |
| `apps/web` | site et studio (React, Zustand) |
| `apps/desktop` | application Windows (Tauri 2) |

La lecture et l'export passent par le même code WebAssembly : l'export sonne comme la lecture. Le catalogue d'effets vit dans `fx.rs` ; l'interface le lit, donc ajouter un effet dans ce fichier suffit pour le voir apparaître.

La sauvegarde utilise IndexedDB, y compris pour l'écriture continue des prises. Le cahier des charges citait aussi OPFS : il n'apportait rien ici et manque dans certains navigateurs.

## Pages et aide

- `App.tsx` : pages et aiguillage. `Nav.tsx` : navigation des trois tailles d'écran, page « Outils IA », tâches en cours. `Accueil.tsx` : accueil et miniature de projet. `Sons.tsx` : pages Instruments et Effets.
- `Guide.tsx` : infobulles, visites guidées (`TOURS`, une étape = un élément, un texte, une condition), recherche rapide.
- Les règles visuelles sont dans [DESIGN.md](DESIGN.md).

## Studio

- `Studio.tsx` : barre du haut, en-têtes de piste, timeline, zoom, vue d'ensemble, raccourcis, barre du bas.
- `Clips.tsx` : clips (déplacer, étirer, fondus) et menus du clic droit. `follow()` suit la souris jusqu'au relâchement et fait défiler la vue près des bords.
- `Panels.tsx`, `Editors.tsx` : panneau du bas. `Dialogs.tsx` : fenêtres Effets, Sons, Nouvelle piste, Raccourcis, Export.
- `Roll.tsx` : éditeur de notes commun aux instruments et à la batterie. Une note de batterie dont la longueur compte porte `h: 1`, les autres sonnent en entier.
- `folders.tsx` : dossiers de sons de l'ordinateur (application Windows). Les commandes sont dans `apps/desktop/src-tauri/src/sounds.rs`, qui refuse tout fichier hors des dossiers choisis.
- `tools/logo/build_logo.py` : refait le logo et les icônes à partir de `tools/logo/newlabs.webp`.
- `presets.ts` : 159 presets de chaîne et réglages prêts de chaque effet. Leur volume a été égalisé : si tu en ajoutes un, compare-le au son sans effets.
- `Viz.tsx` : visuel animé de chaque effet, dessiné avec les formules du moteur (`dsp/src/fx.rs`). Si une formule change là-bas, change-la aussi ici. Rien ne s'anime à l'arrêt ni si le système demande moins de mouvement.
- `icons.tsx` : vignette et description de chaque effet et de chaque son. Un test échoue si l'un d'eux n'a pas de fiche.
- Fondus : `fadeShape` (`packages/project-format`) et `fade` (`dsp/src/engine.rs`) doivent rester identiques.

## Outils IA

- `Ia.tsx` : les deux pages. `ia.ts` : état et actions, qui continuent quand on change de page. La dernière séparation et la dernière liste d'accords sont gardées dans IndexedDB.
- `sep.worker.ts` : télécharge et vérifie le modèle, puis le fait tourner avec ONNX Runtime Web sur la carte graphique (WebGPU), sinon sur le processeur. `separation.ts` : transformée de Fourier, fenêtres de 7,8 s qui se recouvrent, raccords, WAV et ZIP.
- Mémoire : environ 540 Mo pour le modèle, puis 4 octets par échantillon et par piste. Le mode d'exécution « parallel » est voulu : sans lui, le moteur garde 1,8 Go.
- `dsp/src/chords.rs` : spectre, accordage, temps et réseau BTC. `accords.worker.ts` l'appelle, `theorie.ts` écrit les noms, les notes et la tonalité, `exportAccords.ts` fabrique le PDF, le texte et le MIDI, `lecteur.ts` joue les pistes ensemble.
- Refaire les modèles : `tools/build_stems.py`, `tools/build_chords.py`. `tools/build_jouet.py` fabrique le petit réseau des tests.

## Instruments

Les 62 sons et les 12 batteries jouent des échantillons de banques libres ; le moteur ne fabrique aucun timbre lui-même (`LICENSES.md` donne la source de chacun). Un son n'est téléchargé que s'il est utilisé, puis il reste dans le navigateur (IndexedDB). La lecture attend que les sons du morceau soient chargés. S'il est introuvable, l'instrument reste muet et un message l'indique.

Les kits de production et les instruments ajoutés en 1.5.0 sont fabriqués par `tools/build_kits.py`, ceux ajoutés en 1.10.0 (synthés, 808, chœurs, bois, cuivres) par `tools/build_synths.py`.

Pour ajouter un instrument : déclare ses prises dans `tools/sounds_list.py`, lance `python3 tools/build_sounds.py <sources> <sortie>`, copie les MP3 dans `apps/web/public/sounds` et `banks.json` dans `packages/audio-engine/src`, lance `python3 tools/level_banks.py apps/web/public/sounds packages/audio-engine/src/banks.json`, puis ajoute le son À LA FIN de `PATCHES` (les projets enregistrent son numéro, `dsp/src/inst.rs`), avec son icône et sa description dans `SNI` (`apps/web/src/icons.tsx`). `LISTE=niveaux.txt npx vitest run niveaux` rend chaque instrument et écrit son volume et sa justesse.
