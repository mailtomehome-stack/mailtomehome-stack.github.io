# Pesidée pour Windows et Mac

Logiciel [Tauri](https://tauri.app/) : la page de l'outil, dans sa propre fenêtre, avec des menus et des fichiers.

- `page/index.html` est généré par `build-site.mjs <site> <page>` : ne pas le modifier à la main.
- `src/main.rs` : fenêtre, menus, lecture et écriture des réponses (`reponses.json`, dans le dossier de données de l'utilisateur).
- À chaque envoi sur une branche, GitHub fabrique les installateurs puis les essaie sur Windows et Mac (`essais/`).
- Monter `version` dans `Cargo.toml` à chaque mise à jour.
