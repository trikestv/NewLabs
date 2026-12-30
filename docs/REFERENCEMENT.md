# Être trouvé sur Google

## Ce que le site fait déjà

- Accueil : titre, description, mots clés, adresse officielle (`canonical`), image de partage, données structurées (application gratuite, Windows, Android, web).
- Une page par outil, en français et en anglais, avec des captures du vrai studio : `/studio-en-ligne`, `/enregistrer-sa-voix`, `/faire-une-prod`, `/separer-voix-instru`, `/trouver-accords`, `/plugin-vst3-gratuit`, `/telecharger`, et leurs jumelles sous `/en`.
- `sitemap.xml` et `robots.txt`, écrits à chaque compilation. Une adresse inconnue répond 404. L'adresse en chiffres du serveur demande à ne pas être gardée, pour ne pas faire d'ombre à newlabs.fr.

Tout vient de `apps/web/pages.ts`. L'essai `tests/unit/pages.test.ts` contrôle que les nombres annoncés sont vrais et que les liens mènent quelque part. Les captures se refont avec `tools/vues.mjs`.

## À faire une fois, par le propriétaire du domaine

1. [Google Search Console](https://search.google.com/search-console) : ajoute une propriété « Domaine », `newlabs.fr`. Google donne un enregistrement TXT ; colle-le dans Cloudflare, DNS, « Add record ».
2. Dans Search Console, **Sitemaps** : envoie `https://newlabs.fr/sitemap.xml`.
3. **Inspection de l'URL** : colle `https://newlabs.fr/`, puis « Demander une indexation ». Même chose pour les pages les plus importantes.
4. [Bing Webmaster Tools](https://www.bing.com/webmasters) : « Import from Google Search Console ». Bing nourrit aussi d'autres moteurs.

## Ce qui fait monter ensuite

Personne ne peut garantir la première place. Le nom « NewLabs » peut remonter vite ; « studio de musique en ligne » est disputé par des sites connus depuis des années, et se gagne avec du temps et des liens. Ce qui aide vraiment : que des gens en parlent et mettent un lien (vidéos, forums de MAO, Discord, réseaux), que le site reste rapide, et que chaque page réponde à une vraie question. Google ne tient pas compte de la balise des mots clés ; acheter des liens ou répéter les mots fait descendre un site.
