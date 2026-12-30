# Être trouvé sur Google

## Ce que le site fait déjà

- Accueil : titre, description, mots clés, adresse officielle (`canonical`), image de partage, données structurées (application gratuite, Windows, Android, web).
- Une page par outil, en français et en anglais, avec des captures du vrai studio : `/studio-en-ligne`, `/enregistrer-sa-voix`, `/faire-une-prod`, `/separer-voix-instru`, `/trouver-accords`, `/plugin-vst3-gratuit`, `/telecharger`, et leurs jumelles sous `/en`.
- Un titre de moins de 60 caractères et une description de 140 à 160 caractères par page, tous différents.
- Une image d'aperçu par page (`partage/`, 1200 × 630) : c'est elle qui s'affiche quand on envoie le lien sur WhatsApp, Discord ou iMessage.
- L'icône de l'onglet en plusieurs tailles, tirée du logo.
- `sitemap.xml` et `robots.txt`, écrits à chaque compilation. L'adresse en chiffres du serveur demande à ne pas être gardée, pour ne pas faire d'ombre à newlabs.fr.
- Une seule adresse par page : `www.newlabs.fr/…`, `http://…` et une barre `/` en trop sont redirigés (301). Seul l'accueil regarde d'abord si ce navigateur y a des projets, pour ne pas les perdre.
- Une adresse inconnue répond 404 et montre une page qui ramène à l'accueil et aux pages principales.
- Le texte de chaque page est dans le HTML envoyé, sans JavaScript, y compris « Confidentialité », « Cookies » et « Conditions ».

Tout vient de `apps/web/pages.ts`. L'essai `tests/unit/pages.test.ts` contrôle que les nombres annoncés sont vrais et que les liens mènent quelque part. Les captures se refont avec `tools/vues.mjs`, puis les images d'aperçu avec `tools/partage.mjs`.

## À faire une fois, par le propriétaire du domaine

1. [Google Search Console](https://search.google.com/search-console) : ajoute une propriété « Domaine », `newlabs.fr`. Google donne un enregistrement TXT ; colle-le dans Cloudflare, DNS, « Add record ».
2. Dans Search Console, **Sitemaps** : envoie `https://newlabs.fr/sitemap.xml`.
3. **Inspection de l'URL** : colle `https://newlabs.fr/`, puis « Demander une indexation ». Même chose pour les pages les plus importantes.
4. Envoie-toi un lien sur WhatsApp pour voir son aperçu. S'il montre une ancienne image, colle l'adresse dans le [débogueur de partage de Facebook](https://developers.facebook.com/tools/debug/), puis « Scrape Again ».
5. [Bing Webmaster Tools](https://www.bing.com/webmasters) : « Import from Google Search Console ». Bing nourrit aussi d'autres moteurs.

## Dans quelques mois : les questions qui sortent déjà

Search Console a besoin de deux ou trois mois de chiffres. Ensuite : « Performances », « Résultats de recherche », 16 derniers mois, « Ajouter un filtre », « Requête », « Expression régulière personnalisée » et `^(\S+\s+){4,}\S+$` (les recherches de cinq mots ou plus). Celles qui ont beaucoup d'impressions, peu de clics et une position entre 8 et 15 sont les premières à travailler : ajoute la question et sa réponse, en deux phrases, sur la page qui sort déjà.

## Ce qui fait monter ensuite

Personne ne peut garantir la première place. Le nom « NewLabs » peut remonter vite ; « studio de musique en ligne » est disputé par des sites connus depuis des années, et se gagne avec du temps et des liens. Ce qui aide vraiment : que des gens en parlent et mettent un lien (vidéos, forums de MAO, Discord, réseaux), que le site reste rapide, et que chaque page réponde à une vraie question. Google ne tient pas compte de la balise des mots clés ; acheter des liens ou répéter les mots fait descendre un site.
