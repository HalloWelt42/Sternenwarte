#!/usr/bin/env bash
# Baut die App ohne eigene Signatur und packt sie als Sternenwarte.dmg zum Weitergeben:  bash tools/paket.sh <Zielordner>
set -euo pipefail
wurzel="$(cd "$(dirname "$0")/.." && pwd)"
ziel="$(mkdir -p "${1:?Zielordner fehlt}" && cd "$1" && pwd)/Sternenwarte.dmg"
STERNENWARTE_SIGNATUR=- bash "$wurzel/tools/installieren.sh" --nur-bauen
inhalt="$(mktemp -d)"
trap 'rm -rf "$inhalt"' EXIT
ditto "${CARGO_TARGET_DIR:-$wurzel/target}/release/bundle/macos/Sternenwarte.app" "$inhalt/Sternenwarte.app"
ln -s /Applications "$inhalt/Programme"
hdiutil create -quiet -ov -volname Sternenwarte -srcfolder "$inhalt" -format UDZO "$ziel"
hdiutil verify -quiet "$ziel"
echo "Gepackt: $ziel"
