# Fabrication du compositeur

Trois petits réseaux récurrents (733 143 poids, 1,5 Mo) dans `apps/web/public/compo.bin`, exécutés par `apps/web/src/compo.ts`.

| Réseau | Appris sur | Rôle |
| --- | --- | --- |
| `cho` | PDMX | un accord par demi-mesure |
| `mel` | PDMX | mélodie et basse au seizième de temps, guidées par les accords |
| `dru` | E-GMD | frappe, force et décalage de 9 éléments de batterie |

1. PDMX (`openmusic/pdmx` sur Hugging Face) : `liste.py` ne garde que les partitions du domaine public ou CC0, sans doublon. `prep.py` les ramène en do majeur ou la mineur, relève les accords, la voix du haut et la basse. Seules les partitions en 4/4, 2/4 ou 2/2 dont 93 % des notes sont dans une gamme sont gardées.
2. E-GMD (`yalishanda/e-gmd-v1.0.0-midi`) : `drums.py` garde une prise par performance.
3. `train.py cho 7`, `train.py dru 4`, `train.py mel 45` (durée en minutes, sur processeur).
4. `export.py <dossier> apps/web/public/compo.bin`, puis `controle.py <dossier> tests/fixtures/compo.json` pour le test qui compare JavaScript et PyTorch.

Les renversements d'accords et les septièmes sont ajoutés par règle, pas par un réseau. Les styles que les batteurs d'E-GMD n'ont pas joués (trap, drill, house, techno, reggaeton) utilisent les rythmes écrits à la main de NewLabs, et l'interface le dit.
