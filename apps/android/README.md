# NewLabs pour Android

Une fenêtre sur le site (WebView) : même code, mêmes comptes, même serveur. Le téléphone ajoute le micro, le choix de fichiers, l'enregistrement des exports dans `Téléchargements/NewLabs`, le bouton retour et un écran clair quand le réseau manque. Tout tient dans `MainActivity.java`. Android 8 ou plus.

- **Site en ligne** (`NEWLABS_SERVER` ou `newlabs.config.json` en HTTPS) : l'application ouvre ce site. Une mise à jour du site suffit, sans nouvel APK.
- **Pas encore de site** : l'APK embarque une copie du site. Le studio marche hors ligne, la communauté reste masquée. Il est donc bien plus lourd (environ 130 Mo).

## Compiler

Il faut Java 17 et le SDK Android 36 (Android Studio l'installe).

```sh
npm install && npm run build:app
cd apps/android && ./gradlew assembleRelease     # app/build/outputs/apk/release/app-release.apk
```

Sans rien installer : le workflow `android.yml` compile l'APK, l'essaie sur un émulateur Android 14 (`tools/essai-android.mjs`) et le joint à chaque release sous le nom `NewLabs-Android.apk`.

## Signer

Sans clé, l'APK est signé avec `cle-essai.jks`, **qui est publique** : pratique pour essayer, mais n'importe qui peut signer avec. Avant de diffuser l'application, crée ta clé sur ton ordinateur :

```sh
keytool -genkeypair -v -keystore newlabs.jks -alias newlabs -keyalg RSA -keysize 4096 -validity 10950
base64 -w0 newlabs.jks > newlabs.jks.txt
```

Puis, dans GitHub (Settings, Secrets and variables, Actions), crée `ANDROID_CLE` avec le contenu de `newlabs.jks.txt` et `ANDROID_MDP` avec le mot de passe. Garde `newlabs.jks` et son mot de passe à deux endroits : sans eux, aucune mise à jour n'est possible. Android refuse d'installer par-dessus une version signée autrement : ceux qui ont la version d'essai devront la désinstaller, donc exporter leurs projets avant.

## Google Play

- Le magasin veut un `.aab`, compilé en même temps que l'APK (artefact `NewLabs-Android` du workflow), signé avec ta clé.
- Il faut un compte développeur, une page de confidentialité, la fiche « sécurité des données » et, pour un contenu publié par les membres, le signalement et le blocage (déjà dans l'application).
- **Premium** : pour un abonnement vendu dans l'application, Google impose ses règles de paiement et ses frais, qui changent selon les pays. L'APK du site n'est pas concerné. Avant de publier sur Google Play, ajoute Google Play Billing ou retire l'achat de cette version, et relis [les règles en cours](https://support.google.com/googleplay/android-developer/answer/9858738).
