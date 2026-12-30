# Licences

NewLabs (code, interface, logo, mascotte Vega) : MIT.

Boucles (des notes, pas des enregistrements), presets et styles de mastering : créés pour NewLabs, sous licence CC0 1.0.

## Sons des instruments

Tous les instruments et toutes les batteries jouent des échantillons de banques publiées sous licence CC0 1.0 (domaine public). Une exception voulue : le synthé réglable (`lab`), dont l'utilisateur façonne le timbre à partir de 24 ondes enregistrées du projet AKWF (Adventure Kid Waveforms, Kristoffer Ekstrand, CC0 1.0), préparées par `tools/build_waves.py`. Les fichiers ont été découpés, égalisés, accordés et convertis en MP3 par `tools/build_sounds.py`, `tools/build_kits.py`, `tools/build_synths.py` et `tools/level_banks.py`. Les kits de production superposent plusieurs de ces enregistrements.

| Fichiers (`apps/web/public/sounds`) | Source | Auteur | Licence |
| --- | --- | --- | --- |
| `piano` (Steinway B), `piano_soft` (piano droit Knight), `marimba`, `vibraphone`, `sax` | VCSL | Versilian Studios | CC0 1.0 |
| `organ`, `strings`, `strings_stac`, `pizzicato`, `violin`, `cello`, `harp`, `flute`, `trumpet`, `brass` | VSCO 2 Community Edition | Versilian Studios | CC0 1.0 |
| `kit_acoustic`, `kit_boombap`, `kit_lofi` | Virtuosity Drums | Versilian Studios (dépôt sfzinstruments) | CC0 1.0 |
| shaker de `kit_acoustic` | VSCO 2 Community Edition | Versilian Studios | CC0 1.0 |
| `bass_pluck` | Growlybass | Karoryfer Samples | CC0 1.0 |
| `contrabass` | Meatbass | Karoryfer Samples | CC0 1.0 |
| `guitar_clean` | Emilyguitar | Karoryfer Samples | CC0 1.0 |
| `guitar` | Spanish Classical Guitar | FreePats | CC0 1.0 |
| `epiano` | Discord-SFZ-GM-Bank, « 005-Electric Piano 1 » (jRhodes GM) | Jeff Learman | CC0 1.0 |
| `guitar_steel` | Discord-SFZ-GM-Bank, « 026-Acoustic Guitar (steel) » | Jeff Learman | CC0 1.0 |
| `kit_808`, `kit_trap`, `kit_club`, `kit_drill`, `kit_rnb`, `kit_electro` | échantillons fournis avec Sonic Pi, choisis sur Freesound (liens dans leur `README.md`) | contributeurs Freesound, Uwe Zahn | CC0 1.0 |
| claps, claves, shakers, cabasa et caisses claires de ces kits, claps des autres kits, `kit_perc` | VCSL | Versilian Studios | CC0 1.0 |
| `kit_rock` | Big Rusty Drums | Karoryfer Samples | CC0 1.0 |
| `kit_jazz` | Swirly Drums | Karoryfer Samples | CC0 1.0 |
| `guitar_jazz` | Shinyguitar | Karoryfer Samples | CC0 1.0 |
| `bass_pick` | Black And Blue Basses | Karoryfer Samples | CC0 1.0 |
| `sax_alto` | Weresax | Karoryfer Samples | CC0 1.0 |
| `epiano_fm`, `harpsichord`, `kalimba`, `glock`, `tubular`, `zither`, `recorder`, `harmonica`, `bell` (carillon à main), `ocarina`, `dantranh`, `strumstick` | VCSL | Versilian Studios | CC0 1.0 |
| `clarinet`, `oboe`, `bassoon`, `horn`, `trombone`, `viola` | VSCO 2 Community Edition | Versilian Studios | CC0 1.0 |
| `bass808` | `bd_boom` et `bd_808`, fournis avec Sonic Pi, choisis sur Freesound (liens dans leur `README.md`) | contributeurs Freesound | CC0 1.0 |
| `bass_reese` (Thick Unison), `lead_saw` (Super Saw), `lead_dark` (Muuger), `pad_warm` (Warmth), `pad_air` (Unfolding), `pad_dark` (Dark Future), `choir_ooh` (Choir Ooh 2), `pluck` (J60 Saw Pluck), `pluck_glass` (Mallet Synth), `strings_synth` (String Machine), `brass_synth` (Silky Polybrass), `organ_rotary` (Rotary Organ 2) | cc0-obxf-multisamples | auteurs de chaque son dans son `SOURCES.md`, prises de User1362 | CC0 1.0 |
| `bass_sub` (FM Bass), `bass_analog` (Bassment), `lead_theremin` (Theremin) | cc0-synth-multisamples | auteurs de chaque son dans son `SOURCES.md`, prises de User1362 | CC0 1.0 |
| `lead_square` (Synth Square), `choir` (Synth Pad Choir), `bass_fm` (Synth Bass 2) | FreePats | Roberto, 快乐爱的小精灵, projet FreePats | CC0 1.0 |

Dépôts : `github.com/sonic-pi-net/sonic-pi` (dossier `etc/samples`), `github.com/sgossner/VSCO-2-CE`, `github.com/sgossner/VCSL`, `github.com/sfzinstruments/virtuosity_drums`, `github.com/freepats/spanish-classical-guitar`, `github.com/sfzinstruments/karoryfer.*`, `github.com/User1362/cc0-obxf-multisamples`, `github.com/User1362/cc0-synth-multisamples`, `github.com/freepats/synth-square`, `github.com/freepats/synth-pad-choir`, `github.com/freepats/synth-bass-2`.

Les sons de synthé sont des prises, note par note, de synthétiseurs logiciels libres (OB-Xf, Surge XT, ZynAddSubFX). C'est ainsi que se fait toute banque de synthé.

## Banque de sons

`apps/web/public/biblio` : 3 249 sons, tous sous licence CC0 1.0.

- 3 122 viennent de Freesound, par le jeu `benjamin-paine/freesound-laion-640k` (Hugging Face). La licence a été lue son par son et seuls les CC0 ont été gardés.
- 127 percussions viennent de VCSL (Versilian Studios, CC0 1.0).

`apps/web/public/biblio/sources.txt` donne pour chaque son son nom, son auteur et son numéro Freesound (`https://freesound.org/s/<numéro>/`). Les sons ont été coupés, normalisés et convertis en MP3 par `tools/banque`. La licence CC0 ne demande aucune mention ; les auteurs sont nommés par respect.

## Dictionnaires de rimes

`apps/web/public/rimes/fr.txt` et `en.txt`, fabriqués par `tools/build_rhymes.py` : fréquence des mots tirée de `wordfreq` (Robyn Speer), données sous licence **CC BY-SA 4.0**, et prononciation calculée avec eSpeak NG (GPL-3.0, utilisé comme outil, non redistribué). Ces deux fichiers sont donc eux aussi sous licence CC BY-SA 4.0.

## Modèles d'IA

| Modèle | Usage | Origine | Licence |
| --- | --- | --- | --- |
| SCNet, petit et grand | séparation : voix, batterie, basse, reste | starrytong, « SCNet: Sparse Compression Network for Music Source Separation », `github.com/starrytong/SCNet`. Poids repris dans `github.com/ZFTurbo/Music-Source-Separation-Training` (MIT), versions v.1.0.6 et v1.0.9 | MIT |
| HTDemucs 6 pistes (`htdemucs_6s`) | séparation : guitare et piano | Meta, `github.com/facebookresearch/demucs`. Export ONNX : StemSplit, `huggingface.co/StemSplitio/htdemucs-6s-onnx` | MIT |
| Compositeur NewLabs (`compo.bin`) | accords, mélodie, basse, batterie | entraîné pour NewLabs, recette dans `tools/compo` | CC0 1.0 |
| BTC, vocabulaire large | détection d'accords | Jonggwon Park et al., ISMIR 2019, `github.com/jayg996/BTC-ISMIR19` | MIT |
| Large-Vocabulary Chord Recognition, réseaux s0 et s4 | détection d'accords | Junyan Jiang et al. (Music X Lab), ISMIR 2019, `github.com/music-x-lab/ISMIR2019-Large-Vocabulary-Chord-Recognition`, poids pris dans le paquet PyPI `lv-chordia` 1.1.0 | MIT |

- `apps/web/public/modeles/pistes.onnx` est le graphe HTDemucs allégé par `tools/build_stems.py`. Les poids ne sont pas dans ce dépôt : l'application les télécharge depuis Hugging Face la première fois qu'on demande la guitare et le piano, puis vérifie leur empreinte SHA-256 (`pistes.json`).
- `apps/web/public/modeles/pistes-4.bin` (petit SCNet) et `modeles/pistes-grand-1.bin` (grand SCNet, téléchargé à la demande) contiennent les poids d'origine convertis par `tools/build_scnet.py`. Le calcul est réécrit en Rust dans `dsp/src/separe.rs`. Le dépôt SCNet est sous licence MIT ; la notice du paquet npm `@audio/neural-separate`, qui redistribue les mêmes poids, indique que l'auteur l'a confirmé pour les poids (`github.com/starrytong/SCNet/issues/35`).
- `apps/web/public/modeles/accords-2.bin` contient les poids des deux modèles d'accords convertis par `tools/build_chords.py`. Le calcul est réécrit en Rust dans `dsp/src/chords.rs` et `dsp/src/reseau.rs`.
- Le compositeur a appris sur deux jeux publics. **PDMX** (Phillip Long, Zachary Novack, Taylor Berg-Kirkpatrick, Julian McAuley) : seules les partitions marquées domaine public ou CC0 ont servi. **E-GMD** (Expanded Groove MIDI Dataset, Lee Callender, Curtis Hawthorne, Jesse Engel, Google Magenta), licence CC BY 4.0. Ni les partitions ni les prises ne sont redistribuées.
- Le tri automatique de la banque de sons a utilisé CLAP (LAION, export ONNX `Xenova/clap-htsat-unfused`), un outil de fabrication qui n'est pas distribué.
- Un modèle de langage branché à l'assistant n'est pas fourni : sa licence et ses conditions sont celles que choisit l'utilisateur.
- Meta publie le code et les poids de Demucs dans un dépôt sous licence MIT, sans licence séparée pour les poids. Les morceaux d'entraînement ne sont pas redistribués.

Texte de la licence MIT, valable pour ces modèles, avec leurs mentions : « Copyright (c) Meta Platforms, Inc. and affiliates. » (Demucs), « Copyright (c) 2024 starrytong » (SCNet), « Copyright (c) 2019 Jonggwon Park » (BTC) et « Copyright (c) 2023 Music X Lab » (accords, second modèle).

> Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:
>
> The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.
>
> THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

## Logiciels

| Composant | Usage | Licence |
| --- | --- | --- |
| React, React DOM | interface | MIT |
| Zustand, Immer | état et historique | MIT |
| Lucide | icônes | ISC |
| fflate | archives .newlabs et .zip | MIT |
| qrcode-generator (Kazuhiko Arase) | QR code des virements | MIT |
| @breezystack/lamejs | export MP3 | LGPL-3.0 (module séparé, chargé à la demande) |
| Mediabunny | export OGG et M4A | MPL-2.0 (module séparé, chargé à la demande) |
| ws | liaisons directes du serveur | MIT |
| jSquash (Jamie Sinclair), tiré de Squoosh (Google) : libwebp, MozJPEG, image-rs | conversion des images lourdes sur le serveur | Apache-2.0 (code), BSD-3-Clause (libwebp, MozJPEG), MIT ou Apache-2.0 (image-rs) |
| @noble/ciphers, @noble/curves, @noble/hashes (Paul Miller) | canal chiffré quand le serveur n'a pas de HTTPS | MIT |
| ONNX Runtime Web (Microsoft) | exécute le modèle de séparation | MIT |
| Inter, JetBrains Mono | polices | SIL OFL 1.1 |
| Tauri 2, tauri-plugin-dialog | application Windows | MIT ou Apache-2.0 |
| wasapi, libloading, base64, serde | carte son, plugins et réglages dans l'application Windows | MIT, ISC ou Apache-2.0 |
| tauri-plugin-single-instance | une seule fenêtre, ouverture des fichiers | MIT ou Apache-2.0 |
| ureq, native-tls, sha2, miniz_oxide | mises à jour de l'application Windows, liaison avec le serveur | MIT ou Apache-2.0 |
| vst3 (coupler-rs), en-têtes VST 3 de Steinberg | plugins VST3 dans l'application Windows, plugin NewLabs | MIT |
| androidx.webkit | application Android | Apache-2.0 |
| percent-encoding | noms de fichiers | MIT ou Apache-2.0 |
| wry, windows-rs, raw-window-handle | fenêtre du plugin VST3 | MIT ou Apache-2.0 |
| Microsoft WebView2Loader | application et plugin Windows | licence du SDK Microsoft WebView2 |

VST est une marque déposée de Steinberg Media Technologies GmbH, enregistrée en Europe et dans d'autres pays.

Le moteur audio (`packages/audio-engine/dsp`) n'a aucune dépendance externe. Les filtres suivent des formules publiques (Audio EQ Cookbook) et la mesure de sonie suit la recommandation ITU-R BS.1770.
