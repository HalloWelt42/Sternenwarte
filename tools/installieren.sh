#!/usr/bin/env bash
# Baut die Mac-App, signiert sie und legt sie als Sternenwarte.app in den Ordner Programme; eine schon installierte ersetzt
# sie. Aufnahmen und Einstellungen liegen woanders und bleiben. Die frühere Swift-App gleichen Namens wird nie ersetzt:
# Liegt sie noch dort, heißt die neue daneben "Sternenwarte Neu.app".
#   bash tools/installieren.sh              bauen und installieren
#   bash tools/installieren.sh --nur-bauen  bauen und signieren, ohne zu installieren
# STERNENWARTE_SIGNATUR oder `git config sternenwarte.signatur` nennt die Identität im Schlüsselbund, sonst geht es ohne. Mit derselben bleiben Freigaben des Systems, etwa
# für den Schreibtisch, über neue Versionen hinweg bestehen.
set -euo pipefail
wurzel="$(cd "$(dirname "$0")/.." && pwd)"
signatur="${STERNENWARTE_SIGNATUR:-$(git -C "$wurzel" config sternenwarte.signatur || echo -)}"
kennung="io.github.hallowelt42.sternenwarte"
gebaut="${CARGO_TARGET_DIR:-$wurzel/target}/release/bundle/macos/Sternenwarte.app"
ziel="/Applications/Sternenwarte.app"
dort="$(plutil -extract CFBundleIdentifier raw "$ziel/Contents/Info.plist" 2>/dev/null || true)"
if [ -d "$ziel" ] && [ "$dort" != "$kennung" ]; then ziel="/Applications/Sternenwarte Neu.app"; fi

if [ "$signatur" != "-" ] && ! security find-identity -v -p codesigning | grep -qF "\"$signatur\""; then
  echo "Im Schlüsselbund fehlt die Identität \"$signatur\". STERNENWARTE_SIGNATUR=- baut ohne sie." >&2
  exit 1
fi
# Meldungen des Programms sollen nicht verraten, in welchem Ordner es gebaut wurde
export RUSTFLAGS="--remap-path-prefix=$wurzel=sternenwarte --remap-path-prefix=$HOME=heim -Clink-arg=-Wl,-S"
(cd "$wurzel/app/src-tauri" && APPLE_SIGNING_IDENTITY="$signatur" ../../oberflaeche/node_modules/.bin/tauri build \
  --bundles app)
codesign --verify --deep --strict "$gebaut"
if grep -rqF "$HOME" "$gebaut"; then
  echo "Im Paket steht noch der Ordner, in dem es gebaut wurde." >&2
  exit 1
fi
version="$(plutil -extract CFBundleShortVersionString raw "$gebaut/Contents/Info.plist")"
echo "Gebaut: $gebaut (v$version)"
[ "${1:-}" = "--nur-bauen" ] && exit 0

laeuft() { pgrep -qf "^$ziel/Contents/MacOS/sternenwarte-app"; }
if laeuft; then
  # Auf dem üblichen Weg: Sternenwarte fragt selbst, wenn noch etwas läuft
  osascript -e "tell application id \"$kennung\" to quit" >/dev/null 2>&1 || true
  for _ in $(seq 1 60); do laeuft || break; sleep 0.5; done
  if laeuft; then
    echo "Sternenwarte läuft noch und bleibt, wie es ist. Beenden und noch einmal versuchen." >&2
    exit 1
  fi
fi

# Erst daneben ablegen, dann tauschen: Bricht etwas ab, bleibt die alte Version heil
neu="$ziel.neu" alt="$ziel.alt"
rm -rf "$neu" "$alt"
ditto "$gebaut" "$neu"
if [ -d "$ziel" ]; then mv "$ziel" "$alt"; fi
mv "$neu" "$ziel"
rm -rf "$alt"
# Finder, Dock und Links kennen sie damit gleich, und nur sie: Das Paket im Bauordner stünde sonst doppelt da
anmeldung=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
"$anmeldung" -f "$ziel"
"$anmeldung" -u "$gebaut" >/dev/null 2>&1 || true
echo "Installiert: $ziel (v$version)"
