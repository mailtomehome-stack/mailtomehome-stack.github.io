# mailtomehome-stack.github.io

- `index.html` : accueil commun « Utiles et gratuites » : six applis au service du quotidien, pour lâcher du lest.
- `presentation-notenca/index.html` : présentation de Notencas. **C'est ici, et non plus à la racine, qu'il faut déposer ses mises à jour** : un `index.html` de Notencas déposé à la racine effacerait l'accueil commun.
- `presentation-coach-des-fetes/` : page « Découvrir » de Coach des fêtes.
- `detecteur/` : téléchargement de l'appli Android « Dans le doute » (ex-Détecteur ; l'adresse ne change pas). Retirée de l'accueil commun, elle reste accessible par lien direct. À chaque version : déposer le nouvel APK, puis changer dans `index.html` le nom du fichier, l'empreinte et `DERNIERE` (le versionCode).
- `40-questions/` : « Pesidée » (ex-Entonnoir des 40 questions ; l'adresse ne change pas). Page autonome et générée : ne pas la modifier à la main, car sa règle de sécurité contient l'empreinte du script, qui cesserait alors de fonctionner. `pesidee.html` est la version à télécharger ; `sw.js` et `manifest.webmanifest` permettent l'installation et l'usage hors connexion.
- `polices/`, `images/` : fichiers de l'accueil commun (polices sous licence OFL).

Les anciens liens de Notencas (`#usages`, `#installer`…) sont redirigés vers `presentation-notenca/`.
