#!/bin/bash
# Installe Pesidée depuis le .dmg, l'utilise au clavier, le ferme, le rouvre. Usage : bash essais/mac.sh
set -euo pipefail
cd "$(dirname "$0")"; mkdir -p resultats; R="$PWD/resultats"
F="$HOME/Library/Application Support/io.github.mailtomehome-stack.pesidee/reponses.json"
trap 'screencapture -x "$R/fin.png" || true' EXIT
jusqua() { local n=0; until eval "$1"; do n=$((n+1)); [ $n -lt 60 ] || { echo "✗ attendu en vain : $2"; exit 1; }; sleep .5; done; echo "✓ $2"; }
se() { osascript -e "tell application \"System Events\" to tell process \"Pesidee\"" -e "$1" -e "end tell"; }
sw_vers; uname -m
hdiutil attach -nobrowse -mountpoint /tmp/pesidee ../sortie/Pesidee-mac.dmg >/dev/null
ls -la /tmp/pesidee; cp -R /tmp/pesidee/*.app /Applications/; hdiutil detach /tmp/pesidee >/dev/null
A=$(ls -d /Applications/Pesid*.app); lipo -archs "$A/Contents/MacOS/Pesidee"
codesign --verify --deep --strict --verbose=2 "$A"; echo "Avis de Gatekeeper, attendu négatif :"; spctl -a -vv "$A" || true
open "$A"
jusqua '[ "$(se "count windows" 2>/dev/null || echo 0)" -ge 1 ]' "fenêtre ouverte"
sleep 4; screencapture -x "$R/1-ouverture.png"
se 'get name of every menu bar item of menu bar 1'
# Tab puis Espace ou chiffres : la première case atteinte doit s'écrire dans le fichier.
for i in $(seq 1 14); do se 'key code 48'; se 'keystroke "7"'; se 'keystroke " "'; done
jusqua '[ -s "$F" ]' "réponses écrites dans le fichier local"; sleep 1; cat "$F"; echo; screencapture -x "$R/2-reponses.png"
python3 -c 'import json,sys; r=json.load(open(sys.argv[1]))["r"]; assert any(r.values()), r' "$F"
rm -f "$HOME/Documents/essai-pesidee.json"
se 'keystroke "s" using command down'; sleep 3; screencapture -x "$R/3-enregistrer.png"
se 'keystroke "a" using command down'; se 'keystroke "essai-pesidee"'; sleep 1; se 'key code 36'
jusqua 'find "$HOME" -maxdepth 2 -name "essai-pesidee*" 2>/dev/null | grep -q .' "sauvegarde enregistrée par la boîte de dialogue"
se 'keystroke "q" using command down'
jusqua '! pgrep -x Pesidee >/dev/null' "fermé"; cp "$F" "$R/avant.json"
open "$A"; jusqua '[ "$(se "count windows" 2>/dev/null || echo 0)" -ge 1 ]' "rouvert"; sleep 4
screencapture -x "$R/4-reouverture.png"; cmp "$F" "$R/avant.json"; echo "✓ réponses intactes après réouverture"
