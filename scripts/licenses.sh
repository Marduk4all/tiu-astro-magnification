#!/usr/bin/env bash
# Erzeugt THIRD_PARTY_LICENSES.txt: Rust-Crates (cargo-about) und eingebettete Schriften.
# Bei jeder Änderung der Abhängigkeiten neu ausführen und das Ergebnis mit ausliefern.
set -euo pipefail
cd "$(dirname "$0")/.."
out=THIRD_PARTY_LICENSES.txt
{
  echo "TIU Astro Magnification – third-party licenses"
  echo "===================================="
  echo
  echo "This program contains the following third-party components."
  echo
  echo "FONTS OF THE DESKTOP APP (tiu-astro-magnification-gui only, embedded via egui)"
  echo "======================================================================"
  echo "Hack, Noto Emoji – SIL Open Font License 1.1:"
  echo
  cat licenses/OFL-1.1-Hack-Noto.txt
  echo
  echo "Ubuntu Light – Ubuntu Font Licence 1.0:"
  echo
  cat licenses/Ubuntu-font-1.0.txt
  echo
  # Ausgeliefert werden tiu-astro-magnification (Kommandozeile) und tiu-astro-magnification-gui.
  # Die Kommandozeile bringt zusätzlich clap und serde_json mit,
  # daher werden beide Manifeste zusammengeführt.
  cargo about generate -m crates/tiu-astro-magnification-gui/Cargo.toml about.hbs
  cargo about generate -m crates/tiu-astro-magnification-cli/Cargo.toml about.hbs
} > "$out"
echo "geschrieben: $out ($(wc -c < "$out" | tr -d ' ') Bytes)"
