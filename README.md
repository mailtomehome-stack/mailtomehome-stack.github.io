# mailtomehome-stack.github.io

- `index.html` : accueil commun « Les Applications de Domino » : sept applis gratuites au service du quotidien, pour lâcher du lest.
- `presentation-notenca/index.html` : présentation de Notencas. **C'est ici, et non plus à la racine, qu'il faut déposer ses mises à jour** : un `index.html` de Notencas déposé à la racine effacerait l'accueil commun.
- `presentation-coach-des-fetes/` : page « Découvrir » de Coach des fêtes.
- `40-questions/` : « Pesidée » (ex-Entonnoir des 40 questions ; l'adresse ne change pas). Page autonome et générée : ne pas la modifier à la main, car sa règle de sécurité contient l'empreinte du script, qui cesserait alors de fonctionner. `pesidee.html` est la version à télécharger ; `sw.js` et `manifest.webmanifest` permettent l'installation et l'usage hors connexion.
- `pesidee-bureau/` : le logiciel Pesidée pour Windows et Mac ; GitHub en fabrique les installateurs, rangés dans `40-questions/telecharger/`.
- `lignee-et-racines/` : présentation et installateur Windows de « Lignée & racines », version d'essai. Les sources ne sont pas dans ce dépôt. À chaque version, mettre à jour le numéro et l'empreinte SHA-256 de la page.
- `polices/`, `images/` : fichiers de l'accueil commun (polices sous licence OFL).

Les anciens liens de Notencas (`#usages`, `#installer`…) sont redirigés vers `presentation-notenca/`.
