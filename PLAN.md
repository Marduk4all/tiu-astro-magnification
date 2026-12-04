# TIU Astro Magnification – Analyse und Umbauplan (freigegeben)

Stand: 04.12.2026
Vorlage: `B-Magnification R2/` (PureBasic 5.51, 2016)
Verbindlich: `/Volumes/2TB extern/Claude Projekte/Dokumentation/FRAMEWORK.md`
Freigegeben am 04.12.2026 wie empfohlen (§6); vorerst **nur lokal**, Ziel ist ein lauffähiger Prototyp.

## Stand 04.12.2026
- M0–M3 umgesetzt, aus M4: Icon, macOS-App, CI/Release-Workflows, öffentliches Repo,
  Prototyp-Release `v0.1.0`. macOS-Jobs laufen auf `macos-15-intel`.
- Objekttabelle aus den NASA NSSDCA Fact Sheets; die Richtwerte in §3 sind dadurch ersetzt (Werte in `object.rs`:
  u. a. Mars bis 25,6″, Jupiter ab 30,5″, Saturn bis 19,9″). F3 gilt für Jupiter nur beim Maximum.
- Referenzfall mit neuem Mond-Mittel 1865″: ca. 434 px im 1080p-Video (die 456 px unten gelten für den alten Durchmesser).
- Ergänzt: Video „Open Gate“ (ganze Sensorfläche, Breite wählbar, Höhe berechnet, gerade Zeilenzahl);
  alle Videowerte setzen Full-Sensor-Readout voraus (Hinweis in App und CLI).
- Mondspanne geozentrisch berechnet; „Durchschnitt“ der Planeten = Mitte der Spanne.

## 1. Analyse des alten Programms

### 1.1 Zweck
Rechner für Astrofotografie am Teleskop/Objektiv: Aus Brennweite, Öffnung, Barlow-Linse,
Sensor und Videoauflösung berechnet er Bildfeld und Vergrößerung und zeigt maßstäblich,
wie groß Sonne, Mond oder ein Planet im Bild erscheint.

### 1.2 Aufbau
| Datei | Inhalt |
|---|---|
| `B-Magnification.pb` | Logik, Berechnung, Zeichnen, Hauptschleife |
| `B-Magnification.pbf` | Fenster 890 × 610 aus dem Form Designer |
| `B-Magnification.pbp` | Projektdatei (enthält Benutzer- und Rechnername) |

Ein Fenster-Timer ruft alle 500 ms `CalFocallength()` auf; diese liest alle Eingaben,
rechnet, schreibt die Ausgaben und zeichnet das Objektbild neu.

### 1.3 Eingaben und Startwerte
- Brennweite 900 mm, Öffnung 90 mm
- Barlow: ohne, ×0,5, ×0,75, ×1,5, ×2, ×3, ×4, ×5
- 14 Sensorformate (Start: Kleinbild 36 × 24) oder eigener Sensor (Breite × Höhe)
- Video: 2160, 1080 (Start), 720, 600, 480 Zeilen
- Objekt: Sonne, Mond (Start), Merkur … Pluto
- Entfernung: max. / Durchschnitt (Start) / min.

### 1.4 Formeln im Original
| Größe | Formel |
|---|---|
| Effektive Brennweite f | Brennweite × Barlow |
| Crop-Faktor C | 36 / Sensorbreite |
| Brennweite inkl. Crop | f × C |
| Vergrößerung | f / 50 × C / 39,6 × 50 (= f × C / 39,6) |
| Max. sinnvolle Vergrößerung | 2 × Öffnung |
| Öffnungsverhältnis | f / Öffnung |
| Bildfeld | 2 · atan(Sensormaß / 2f), Anzeige in °, ′ oder ″ |
| Objekt in Pixeln | Objektdurchmesser / Bildfeldhöhe × Videozeilen |
| Objektfläche | π/4 × Pixel² |

### 1.5 Befunde

**Rechnung und Daten**
| Nr. | Befund | Vorschlag |
|---|---|---|
| F1 | Pluto steht als `0.1/360` Grad = 1″; real ca. 0,1″ (Faktor 10, gemeint war wohl `/3600`) | korrigieren |
| F2 | Venus 9–21″; real ca. 10–66″ | Tabelle neu |
| F3 | Mars 5,8–18,5″, Merkur 5–12″, Jupiter 30,5–44″ weichen von den realen Spannen ab | Tabelle neu |
| F4 | Sonne und Mond haben für alle drei Entfernungen denselben Wert | echte Spannen |
| F5 | Vergrößerung teilt eine Brennweite durch den Bildwinkel 39,6° (Einheiten gemischt); bei 900 mm KB „23-fach“ statt 900/50 = 18 | f × C / 50 |
| F6 | Crop-Faktor nur aus der Breite; üblich ist die Diagonale (MFT: 2,00 statt 2,08) | Diagonale 43,27 mm |
| F7 | Pixelgröße des Objekts setzt Videohöhe = Sensorhöhe. 16:9 auf 3:2-Sensor beschneidet oben/unten: Mond im Beispiel ca. 456 statt 384 px | Video-Ausschnitt aus dem Seitenverhältnis |
| F8 | „Vollformat“ = 48 × 36 mm; Vollformat ist 36 × 24 (= Kleinbild), 48 × 36 ist Mittelformat | umbenennen |

**Bedienung und Technik**
| Nr. | Befund |
|---|---|
| T1 | Pixeldichte unfertig: Auflösungsfelder ohne Vorgabe und Beschriftung, Division durch leeren Wert, Breite geteilt durch „Höhe“ |
| T2 | Eigener Sensor: Wert ≤ 1 wird beim Tippen überschrieben; mit dem alten Wert wird trotzdem weitergerechnet; Höhe ungeprüft |
| T3 | Dezimalkomma wird abgeschnitten („6,17“ → 6); Brennweite nur ganzzahlig (`Val`) |
| T4 | Öffnung 0 oder leer ergibt Division durch null |
| T5 | Neuberechnung und neues Bild alle 500 ms statt bei Änderung |
| T6 | Planeten sind im Bild oft kleiner als 1 px und unsichtbar |
| T7 | Sensordaten doppelt gepflegt (`GetCurrentSensorDimensions`, `GetCrop_fix`) |
| T8 | Überlappende Elemente im Fenster, feste Pixelpositionen, macOS-Schrift fest eingetragen |

Korrekt und zu übernehmen: Bildfeldformel, Öffnungsverhältnis, Faustregel 2 × Öffnung,
Zuordnung „Entfernung max. → kleinster Durchmesser“.

## 2. Ziel

| Was | Vorschlag |
|---|---|
| Name / Slug | `TIU Astro Magnification` / `tiu-astro-magnification` |
| Untertitel | „Smart sensor framing“ / „Intelligente Bildfeldberechnung“ |
| Palette (neue Familie) | ACCENT Violett `#6D28A8`, ACCENT2 Magenta `#B83280` (Kontrast beim Anlegen prüfen) |

Desktop-App und Kommandozeile mit gemeinsamem Kern, offline, EN/DE, macOS/Windows/Linux.

## 3. Architektur

```
crates/
├── tiu-astro-magnification-core
│   ├── sensor.rs    Sensortabelle (eine Quelle), eigener Sensor, Diagonale, Crop
│   ├── object.rs    Himmelsobjekte: Durchmesser min/mittel/max in ″, Farbe, Quelle
│   ├── optics.rs    Brennweite, Barlow, Öffnungsverhältnis, Bildfeld, Vergrößerung
│   ├── video.rs     Videoformate, Sensorausschnitt, Objektgröße in Pixeln
│   ├── setup.rs     Eingaben mit Prüfung, Presets (TOML)
│   ├── job.rs       calculate(&Setup) -> Result<Report, Error>
│   └── error.rs     thiserror
├── tiu-astro-magnification-cli   clap: calc, sensors, objects
└── tiu-astro-magnification-gui   app, preview, theme, i18n, flags, header, settings
```

```rust
pub struct Setup {
    pub focal_mm: f64,
    pub aperture_mm: f64,
    pub barlow: f64,            // 1.0 = ohne
    pub sensor: Sensor,         // Breite × Höhe in mm
    pub video: VideoFormat,     // Breite × Höhe in px
    pub object: Object,
    pub distance: Distance,     // Nearest, Average, Farthest
}

pub struct Report {
    pub effective_focal_mm: f64,
    pub crop: f64,
    pub equivalent_focal_mm: f64,
    pub magnification: f64,
    pub max_useful_magnification: f64,
    pub f_ratio: f64,
    pub field_width_deg: f64,
    pub field_height_deg: f64,
    pub object_diameter_px: f64,
    pub object_area_px: f64,
}
```

### Formeln neu
- Crop = 43,267 / √(B² + H²)
- Bildfeld = 2 · atan(Maß / 2f)
- Vergrößerung = f × Crop / 50 (gegenüber Normalobjektiv)
- Genutzter Sensorausschnitt: größtes Rechteck im Seitenverhältnis des Videos;
  Pixel = 2f · tan(θ/2) / genutzte Breite × Videobreite

### Objekttabelle (Richtwerte in ″, vor Übernahme gegen eine Quelle prüfen und dort nennen)
| Objekt | min | max |
|---|---|---|
| Sonne | 1887 | 1953 |
| Mond | 1764 | 2010 |
| Merkur | 4,5 | 13 |
| Venus | 9,7 | 66 |
| Mars | 3,5 | 25,1 |
| Jupiter | 29,8 | 50,1 |
| Saturn (Scheibe ohne Ringe) | 14,5 | 20,1 |
| Uranus | 3,3 | 4,1 |
| Neptun | 2,2 | 2,4 |
| Pluto | 0,06 | 0,11 |

## 4. Oberfläche (Framework §6)

Kopfzeile nach Vorlage, darunter:
1. **Ausrüstung** – Brennweite, Öffnung, Barlow, Sensor (oder eigener), Video; Preset speichern
2. **Objekt** – Objekt, Entfernung
3. **Ergebnis** – Vorschau im Seitenverhältnis des Sensors mit Video-Ausschnitt, Kennwerte als Tabelle

- Rechnet bei jeder Änderung sofort; kein Timer.
- Zahlenfelder mit Komma und Punkt, Fehlerhinweis am Feld statt Überschreiben.
- Sehr kleine Objekte: Lupe bzw. Markierung mit Pixelangabe.
- Objekt Sonne: deutlicher Hinweis „nur mit geeignetem Objektiv-Sonnenfilter“.
- Einstellungen werden gespeichert; Fenster ≈ 680 × 620.

### Abweichungen vom Framework (in `CLAUDE.md` festhalten)
- Reiner Rechner: kein Drag & Drop, keine Ausgabedateien, kein Stapel.
- Kein Hintergrund-Thread/Abbrechen, kein `rayon`, kein `rfd` (Rechnung dauert Mikrosekunden).
- Kein Hauptknopf und kein „Quit“-Knopf (Live-Berechnung, Fenster schließen genügt).

## 5. Meilensteine (Phase 1)

| M | Inhalt | Fertig, wenn |
|---|---|---|
| M0 | Gerüst aus den Vorlagen, Workspace, `CLAUDE.md`, ADRs, Palette im Framework eintragen | Pflicht-Befehle grün |
| M1 | Kern mit Unit-Tests | Referenzwerte unten erfüllt, Fehlerfälle (0, negativ, NaN) getestet |
| M2 | CLI `calc` (Text und JSON), `sensors`, `objects` | Beispielaufruf liefert Referenzwerte |
| M3 | GUI mit Vorschau, EN/DE, Einstellungen, Presets | Barrierefreiheitstest in beiden Sprachen grün |
| M4 | Icon, macOS-App, CI, Release-Workflow, kurze READMEs, Prototyp `v0.1.0` | startet auf den Zielplattformen |

Phase 2 (Website, Anleitungen) nur nach ausdrücklicher Freigabe.

### Referenzfall für Tests
900 mm, 90 mm, ohne Barlow, 36 × 24 mm, 1920 × 1080, Mond 0,54383°:

| Größe | alt | neu |
|---|---|---|
| Bildfeld | 2,29° × 1,53° | gleich |
| Öffnungsverhältnis | 1:10,0 | gleich |
| Crop | 1,00 | 1,00 |
| Vergrößerung | 23-fach | 18-fach |
| Max. sinnvoll | 180-fach | gleich |
| Mond im Video | ca. 384 px | ca. 456 px |

### Ablage und Datenschutz
- `neues-projekt.sh` verlangt einen leeren Zielordner: in einen temporären Ordner erzeugen,
  dann hierher übernehmen.
- `B-Magnification R2/` bleibt unverändert und kommt in `.gitignore`: Das Repo ist laut
  Framework öffentlich, die `.pbp` enthält Benutzer- und Rechnernamen.
- Das öffentliche GitHub-Repo wird erst nach Rückfrage angelegt.

## 6. Offene Entscheidungen

| Nr. | Frage | Empfehlung |
|---|---|---|
| E1 | Name, Untertitel, Palette wie in §2? | ja |
| E2 | F1–F8 korrigieren oder Original exakt nachbauen? | korrigieren |
| E3 | Pixeldichte fertig bauen: Pixelgröße (µm), Abbildungsmaßstab (″/px), Auflösungsgrenze, Sampling-Hinweis | ja, in M1–M3 |
| E4 | Später: Okular-Vergrößerung für visuelle Beobachtung, Saturnringe, Deep-Sky-Objekte | nach v0.1.0 |
