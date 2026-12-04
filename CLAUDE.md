# TIU Astro Magnification – Projektregeln

Es gilt das Framework: `/Volumes/2TB extern/Claude Projekte/Dokumentation/FRAMEWORK.md`
(Kopiervorlagen: `…/Dokumentation/vorlagen/`). Alles dort ist verbindlich; hier steht nur Projektspezifisches.
Abweichungen vom Framework nur hier, mit Begründung.

Rechner für Astrofotografie: Bildfeld, Vergrößerung und Größe von Sonne, Mond und Planeten im Bild.
Gesamtplan und Meilensteine: `PLAN.md` (verbindlich; Abweichungen dort nachtragen). Entscheidungen: `docs/adr/`.

## Steckbrief
- Name / Slug: `TIU Astro Magnification` / `tiu-astro-magnification` · Untertitel: „Smart sensor framing“ / „Intelligente Bildfeldberechnung“
- Palette: ACCENT `#6D28A8` (Violett), ACCENT2 `#B83280` (Magenta) – eingetragen in FRAMEWORK.md §7
- Repo (öffentlich): https://github.com/Marduk4all/tiu-astro-magnification
- **Phase: 1 – Entwicklung.** Website und ausführliche Doku erst nach ausdrücklicher Freigabe (FRAMEWORK.md §10).

## Fachliche Grundsätze
- Objektdurchmesser: NASA NSSDCA Fact Sheets (Details im Modulkopf `object.rs`).
- Vergrößerung = Brennweite × Crop / 50; Crop über die Diagonale; Video nutzt den größten passenden Sensorausschnitt.

## Struktur
- `crates/tiu-astro-magnification-core` – `sensor`, `object`, `optics`, `video`, `setup`, `job`, `error`
- `crates/tiu-astro-magnification-cli` – Binary `tiu-astro-magnification`
- `crates/tiu-astro-magnification-gui` – `app`, `preview`, `settings`, `header`, `theme`, `i18n`, `flags`
- `B-Magnification R2/` – PureBasic-Original, nur lokal (ignoriert, enthält Benutzer- und Rechnernamen)

## Abweichungen vom Framework
- Reiner Rechner: kein Drag & Drop, keine Ausgabedateien, kein Stapel, kein Hintergrund-Thread, kein `rayon`/`rfd`.
- Kein Hauptknopf, keine untere Leiste (gerechnet wird bei jeder Änderung).
- Fenster-Startgröße 720 × 900 statt ≈ 680 × 620, damit das Ergebnis ohne Rollen sichtbar ist.
- Bogenminuten/-sekunden in der Oberfläche als `'` und `"` (der eingebauten Schrift fehlen ′ ″).
- Einziges `unsafe`: keines.

## Befehle (zusätzlich zu den Pflicht-Befehlen aus FRAMEWORK.md §3)
- CLI: `cargo run --release -p tiu-astro-magnification-cli -- calc --focal 900 --aperture 90`
- GUI: `cargo run --release -p tiu-astro-magnification-gui` · macOS-Programm: `scripts/macos-app.sh`
- Screenshots: `cargo run --release -p tiu-astro-magnification-gui --example screenshots -- docs/images`
- Icon: `swift scripts/make-icon.swift --assets` · Lizenzen: `scripts/licenses.sh`
