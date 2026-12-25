#!/bin/bash
# Ajoute à la branche de travail un installateur, ou les captures d'une machine d'essai. Usage : bash essais/deposer.sh <fichier | nom de machine>
set -euo pipefail
[ "$GITHUB_REF_NAME" != main ] || exit 0
if [ -f "$1" ]; then D=../40-questions/telecharger; mkdir -p "$D"; cp "$1" "$D/"
else [ -d essais/resultats ] || exit 0; D="essais/captures/$1"; mkdir -p "$D"; cp essais/resultats/*.png "$D/" || exit 0; fi
git config user.name 'github-actions[bot]'; git config user.email '41898282+github-actions[bot]@users.noreply.github.com'
git add "$D"; git diff --cached --quiet && exit 0
git commit -qm "Pesidée bureau : $(basename "$1")"
git reset -q --hard # fins de ligne ou verrou retouchés par la fabrication
for i in 1 2 3 4 5; do git pull -q --rebase origin "$GITHUB_REF_NAME" && git push -q origin "HEAD:$GITHUB_REF_NAME" && exit 0; sleep $((i * 3)); done
exit 1
