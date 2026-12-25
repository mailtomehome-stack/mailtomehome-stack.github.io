#!/bin/bash
# Dépose des fichiers dans la publication brouillon de cette version. Usage : bash essais/deposer.sh <fichiers> | <nom de la machine d'essai>
set -euo pipefail
V=$(sed -n 's/^version = "\([0-9]*\.[0-9]*\)\..*/\1/p' Cargo.toml | head -1); D="pesidee-$V"; export GH_REPO="$GITHUB_REPOSITORY"
if [ "$(gh release view "$D" --json isDraft --jq .isDraft 2>/dev/null || true)" != true ]; then echo "Pas de brouillon $D : rien à déposer."; exit 0; fi
if [ -f "$1" ]; then gh release upload "$D" "$@" --clobber; exit 0; fi
[ -d essais/resultats ] || exit 0
tar -czf "essai-$1.tgz" -C essais resultats && gh release upload "$D" "essai-$1.tgz" --clobber
