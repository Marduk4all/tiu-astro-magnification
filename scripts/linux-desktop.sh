#!/usr/bin/env bash
# Richtet „TIU Astro Magnification“ unter Linux als Programm im Startmenü ein (KDE, GNOME, …),
# damit es ohne Terminal-Fenster startet. Installiert für den aktuellen Benutzer:
#   ~/.local/bin/tiu-astro-magnification-gui, Icon und .desktop-Eintrag.
#
# Aufruf:  scripts/linux-desktop.sh [GUI-Binary]
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
bin="${1:-$root/target/release/tiu-astro-magnification-gui}"
if [ $# -eq 0 ]; then
  (cd "$root" && cargo build --release -p tiu-astro-magnification-gui)
fi
[ -x "$bin" ] || { echo "GUI-Binary fehlt: $bin" >&2; exit 1; }

data="${XDG_DATA_HOME:-$HOME/.local/share}"
install -Dm755 "$bin" "$HOME/.local/bin/tiu-astro-magnification-gui"
install -Dm644 "$root/assets/icon-256.png" "$data/icons/hicolor/256x256/apps/tiu-astro-magnification.png"
install -Dm644 /dev/stdin "$data/applications/tiu-astro-magnification.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=TIU Astro Magnification
GenericName=Astro-Rechner
Comment=Bildfeld und Objektgröße für die Astrofotografie
Exec=$HOME/.local/bin/tiu-astro-magnification-gui
Icon=tiu-astro-magnification
Terminal=false
Categories=Science;Astronomy;
DESKTOP
command -v update-desktop-database >/dev/null && update-desktop-database "$data/applications" || true
echo "Installiert: $data/applications/tiu-astro-magnification.desktop"
