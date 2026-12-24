# Licences

NewLabs (code, interface, logo) : MIT.

Boucles, instruments de synthèse, presets et styles de mastering : créés pour NewLabs, sous licence CC0 1.0.

## Sons enregistrés

Tous viennent d'enregistrements publiés sous licence CC0 1.0 (domaine public). Ils ont été découpés, égalisés, accordés et convertis en MP3 par `tools/build_sounds.py`, `tools/build_kits.py` et `tools/level_banks.py`. Les kits de production superposent plusieurs de ces enregistrements.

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
| `epiano_fm`, `harpsichord`, `kalimba`, `glock`, `tubular`, `zither`, `recorder`, `harmonica` | VCSL | Versilian Studios | CC0 1.0 |

Dépôts : `github.com/sonic-pi-net/sonic-pi` (dossier `etc/samples`), `github.com/sgossner/VSCO-2-CE`, `github.com/sgossner/VCSL`, `github.com/sfzinstruments/virtuosity_drums`, `github.com/freepats/spanish-classical-guitar`, `github.com/sfzinstruments/karoryfer.*`.

## Logiciels

| Composant | Usage | Licence |
| --- | --- | --- |
| React, React DOM | interface | MIT |
| Zustand, Immer | état et historique | MIT |
| Lucide | icônes | ISC |
| fflate | archives .newlabs et .zip | MIT |
| @breezystack/lamejs | export MP3 | LGPL-3.0 (module séparé, chargé à la demande) |
| Mediabunny | export OGG et M4A | MPL-2.0 (module séparé, chargé à la demande) |
| Inter, JetBrains Mono | polices | SIL OFL 1.1 |
| Tauri 2, tauri-plugin-dialog | application Windows | MIT ou Apache-2.0 |
| percent-encoding | noms de fichiers | MIT ou Apache-2.0 |
| Microsoft WebView2Loader | application Windows | licence du SDK Microsoft WebView2 |

Le moteur audio (`packages/audio-engine/dsp`) n'a aucune dépendance externe. Les filtres suivent des formules publiques (Audio EQ Cookbook) et la mesure de sonie suit la recommandation ITU-R BS.1770.
