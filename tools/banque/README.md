# Fabrication de la banque de sons

Ordre : `meta.py` (fiches du jeu `benjamin-paine/freesound-laion-640k`, licence CC0 lue son par son), `cand.py` (tri par étiquettes), `fetch.py` (téléchargement), `mesure.py` (niveau, durée, attaque, tempo, tonalité, puis écoute automatique par CLAP), `vcsl.py` (percussions de VCSL), `choose.py` (choix final), `bank.py` (découpe, normalisation, paquets MP3, `index.json`, `sources.txt`), `packs.py` (packs par style).

`apps/web/public/biblio/sources.txt` donne le numéro Freesound et l'auteur de chaque son. Les sons ont été mesurés et vérifiés par un modèle d'écoute, pas un par un par une personne.
