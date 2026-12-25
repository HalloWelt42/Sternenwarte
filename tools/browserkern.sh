#!/usr/bin/env bash
# Baut den Himmel des Kerns als WebAssembly und legt ihn zu den Daten der Seite.
set -euo pipefail
wurzel="$(cd "$(dirname "$0")/.." && pwd)"
ziel="$wurzel/oberflaeche/seite/daten"
cargo_heim="${CARGO_HOME:-$HOME/.cargo}"
# Meldungen des Programms sollen nicht verraten, in welchem Ordner es gebaut wurde
export RUSTFLAGS="--remap-path-prefix=$wurzel=sternenwarte --remap-path-prefix=$cargo_heim=cargo --remap-path-prefix=$HOME=heim -Copt-level=s -Cstrip=symbols -Cpanic=abort"
cargo build --manifest-path "$wurzel/Cargo.toml" -p sternenwarte-browser --release --target wasm32-unknown-unknown
mkdir -p "$ziel"
cp "${CARGO_TARGET_DIR:-$wurzel/target}/wasm32-unknown-unknown/release/sternenwarte_browser.wasm" "$ziel/kern.wasm"
if grep -qaF "$HOME" "$ziel/kern.wasm"; then
  echo "Im Kern steht noch der Ordner, in dem er gebaut wurde." >&2
  exit 1
fi
