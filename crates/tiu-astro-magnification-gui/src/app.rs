//! Hauptfenster: Ausrüstung, Objekt, Ergebnis. Gerechnet wird bei jedem
//! Zeichnen (Mikrosekunden) – kein Timer wie im Original.

use std::path::PathBuf;

use eframe::egui::{self, RichText};
use tiu_astro_magnification_core::error::{Error, Field};
use tiu_astro_magnification_core::job::format_angle;
use tiu_astro_magnification_core::setup::{BARLOWS, check, parse_number};
use tiu_astro_magnification_core::{
    Distance, Object, Report, Sensor, Setup, Video, calculate, sensor, video,
};

use crate::i18n::{self, Lang};
use crate::{header, preview, settings, theme};

/// Name des Programms (Fenstertitel, App-Bundle).
pub const APP_NAME: &str = "TIU Astro Magnification";
/// Fenstertitel: Programmname plus Verfahren.
pub const WINDOW_TITLE: &str = "TIU Astro Magnification – Smart Sensor Framing";
/// Projektseite; Phase 1: das Repo (FRAMEWORK.md §10).
pub const WEBSITE: &str = "https://github.com/Marduk4all/tiu-astro-magnification";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Eingaben, wie sie in den Feldern stehen (auch während des Tippens).
struct Form {
    focal: String,
    aperture: String,
    barlow: f64,
    /// `None` = eigener Sensor
    format: Option<&'static str>,
    width: String,
    height: String,
    pixels: String,
    video: Video,
    open_gate: bool,
    /// Breite bei Open Gate; die Höhe folgt aus dem Sensor.
    gate_width: String,
    object: Object,
    distance: Distance,
}

impl Form {
    fn new(s: &Setup) -> Self {
        let n = |v: f64| v.to_string();
        Form {
            focal: n(s.focal_mm),
            aperture: n(s.aperture_mm),
            barlow: s.barlow,
            format: sensor::matching(s.sensor).map(|f| f.key),
            width: n(s.sensor.width_mm),
            height: n(s.sensor.height_mm),
            pixels: s.sensor_pixels.map(|p| p.to_string()).unwrap_or_default(),
            video: s.video,
            open_gate: s.open_gate,
            gate_width: s.video.width.to_string(),
            object: s.object,
            distance: s.distance,
        }
    }

    fn sensor(&self) -> Option<Sensor> {
        match self.format {
            Some(key) => sensor::find(key).map(|f| f.sensor),
            None => Some(Sensor::new(
                value(Field::SensorWidth, &self.width)?,
                value(Field::SensorHeight, &self.height)?,
            )),
        }
    }

    fn setup(&self) -> Option<Setup> {
        let pixels = if self.pixels.trim().is_empty() {
            None
        } else {
            // geprüfter Bereich liegt innerhalb von u32
            Some(value(Field::SensorPixels, &self.pixels)?.round() as u32)
        };
        let video = if self.open_gate {
            let width = value(Field::VideoWidth, &self.gate_width)?.round() as u32;
            Video::new(width, self.video.height)
        } else {
            self.video
        };
        Some(Setup {
            focal_mm: value(Field::Focal, &self.focal)?,
            aperture_mm: value(Field::Aperture, &self.aperture)?,
            barlow: self.barlow,
            sensor_pixels: pixels,
            object: self.object,
            distance: self.distance,
            sensor: self.sensor()?,
            video,
            open_gate: self.open_gate,
        })
    }
}

fn value(field: Field, text: &str) -> Option<f64> {
    parse_number(text).filter(|v| check(field, *v).is_ok())
}

pub struct App {
    pub lang: Lang,
    form: Form,
    /// Konfig-Ordner; `None` in Tests und Screenshots (nichts wird geschrieben).
    config: Option<PathBuf>,
    saved: Option<Setup>,
    preset_name: String,
    presets: Vec<String>,
    message: Option<String>,
    logo: Option<(f32, egui::TextureHandle)>,
    flags: Option<(f32, [egui::TextureHandle; 2])>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let config = settings::config_dir();
        let setup = config
            .as_ref()
            .and_then(|d| settings::load(&d.join("settings.toml")))
            .unwrap_or_default();
        let mut app = App::with_setup(Lang::default(), &setup);
        app.presets = config.as_deref().map(settings::presets).unwrap_or_default();
        app.config = config;
        app
    }

    /// Ohne Zugriff auf den Konfig-Ordner (Tests, Screenshots).
    pub fn with_setup(lang: Lang, setup: &Setup) -> Self {
        App {
            lang,
            form: Form::new(setup),
            config: None,
            saved: Some(*setup),
            preset_name: String::new(),
            presets: Vec::new(),
            message: None,
            logo: None,
            flags: None,
        }
    }

    fn ui_equipment(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        theme::section(ui, "1", l.t("Ausrüstung", "Equipment"));
        let f = &mut self.form;
        egui::Grid::new("equipment")
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                number(ui, l, Field::Focal, &mut f.focal, "mm");
                number(ui, l, Field::Aperture, &mut f.aperture, "mm");

                let label = ui.label(l.t("Barlow / Reducer", "Barlow / reducer"));
                let barlow_text = |v: f64| {
                    if v == 1.0 {
                        l.t("ohne", "none").to_string()
                    } else {
                        format!("× {}", short(l, v))
                    }
                };
                egui::ComboBox::from_id_salt("barlow")
                    .selected_text(barlow_text(f.barlow))
                    .show_ui(ui, |ui| {
                        for b in BARLOWS {
                            ui.selectable_value(&mut f.barlow, b, barlow_text(b));
                        }
                    })
                    .response
                    .labelled_by(label.id);
                ui.end_row();

                let label = ui.label("Sensor");
                let custom = l.t("Eigener Sensor", "Custom sensor");
                let sensor_text = |key: Option<&str>| match key.and_then(sensor::find) {
                    Some(s) => i18n::sensor(l, s.key, s.name),
                    None => custom.to_string(),
                };
                let before = f.format;
                egui::ComboBox::from_id_salt("sensor")
                    .width(220.0)
                    .height(420.0)
                    .selected_text(sensor_text(f.format))
                    .show_ui(ui, |ui| {
                        for s in sensor::FORMATS {
                            ui.selectable_value(
                                &mut f.format,
                                Some(s.key),
                                sensor_text(Some(s.key)),
                            );
                        }
                        ui.selectable_value(&mut f.format, None, custom);
                    })
                    .response
                    .labelled_by(label.id);
                ui.end_row();
                if f.format != before
                    && let Some(s) = f.format.and_then(sensor::find)
                {
                    f.width = s.sensor.width_mm.to_string();
                    f.height = s.sensor.height_mm.to_string();
                }
                if f.format.is_none() {
                    number(ui, l, Field::SensorWidth, &mut f.width, "mm");
                    number(ui, l, Field::SensorHeight, &mut f.height, "mm");
                }

                number(
                    ui,
                    l,
                    Field::SensorPixels,
                    &mut f.pixels,
                    l.t("px (optional)", "px (optional)"),
                );

                let label = ui.label("Video");
                let video_text = |v: Video| {
                    video::FORMATS
                        .iter()
                        .find(|x| x.2 == v)
                        .map(|x| x.1.to_string())
                        .unwrap_or_else(|| format!("{} × {}", v.width, v.height))
                };
                let open_gate = "Open Gate";
                let selected = if f.open_gate {
                    open_gate.to_string()
                } else {
                    video_text(f.video)
                };
                let was_open = f.open_gate;
                egui::ComboBox::from_id_salt("video")
                    .width(220.0)
                    .height(320.0)
                    .selected_text(selected)
                    .show_ui(ui, |ui| {
                        for (_, name, v) in video::FORMATS {
                            if ui
                                .selectable_label(!f.open_gate && f.video == *v, *name)
                                .clicked()
                            {
                                (f.video, f.open_gate) = (*v, false);
                            }
                        }
                        ui.selectable_value(&mut f.open_gate, true, open_gate);
                    })
                    .response
                    .labelled_by(label.id);
                ui.end_row();
                // Beim Umschalten die zuletzt gewählte Breite übernehmen
                if f.open_gate && !was_open {
                    f.gate_width = f.video.width.to_string();
                }
                if f.open_gate {
                    let height = value(Field::VideoWidth, &f.gate_width)
                        .zip(f.sensor())
                        .map(|(w, s)| Video::open_gate(w.round() as u32, s).height);
                    let unit = match height {
                        Some(h) => format!("px × {h} px {}", l.t("(berechnet)", "(calculated)")),
                        None => "px".to_string(),
                    };
                    number(ui, l, Field::VideoWidth, &mut f.gate_width, &unit);
                }
            });
        ui.small(l.t(
            "Annahme für Video: Full-Sensor-Readout – die Kamera liest den Sensor voll aus, ohne zusätzlichen Crop.",
            "Video assumes full sensor readout – the camera reads the whole sensor, without an extra crop.",
        ));
        self.ui_presets(ui);
    }

    fn ui_presets(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        egui::CollapsingHeader::new(l.t("Eigene Presets", "My presets")).show(ui, |ui| {
            let Some(dir) = self.config.clone() else {
                ui.label(l.t("Kein Konfigurationsordner.", "No configuration folder."));
                return;
            };
            ui.horizontal_wrapped(|ui| {
                for name in &self.presets {
                    if ui.button(name).clicked() {
                        match settings::preset_path(&dir, name).and_then(|p| settings::load(&p)) {
                            Some(s) => {
                                self.form = Form::new(&s);
                                self.preset_name = name.clone();
                                self.message = None;
                            }
                            None => {
                                self.message = Some(
                                    l.t("Preset nicht lesbar.", "Cannot read preset.")
                                        .to_string(),
                                );
                            }
                        }
                    }
                }
            });
            ui.horizontal(|ui| {
                let label = ui.label(l.t("Name", "Name"));
                ui.add(egui::TextEdit::singleline(&mut self.preset_name).desired_width(200.0))
                    .labelled_by(label.id);
                let path = settings::preset_path(&dir, &self.preset_name);
                let exists = path.as_ref().is_some_and(|p| p.exists());
                let text = if exists {
                    l.t("Überschreiben", "Overwrite")
                } else {
                    l.t("Speichern", "Save")
                };
                let setup = self.form.setup();
                let ready = path.is_some() && setup.is_some();
                if ui.add_enabled(ready, egui::Button::new(text)).clicked()
                    && let (Some(p), Some(s)) = (path, setup)
                {
                    self.message = Some(match settings::save(&p, &s) {
                        Ok(()) => l.t("Gespeichert.", "Saved.").to_string(),
                        Err(e) => e,
                    });
                    self.presets = settings::presets(&dir);
                }
            });
            if let Some(m) = &self.message {
                ui.label(m);
            }
        });
    }

    fn ui_object(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        theme::section(ui, "2", l.t("Objekt", "Object"));
        let f = &mut self.form;
        ui.horizontal_wrapped(|ui| {
            let label = ui.label(l.t("Himmelsobjekt", "Celestial object"));
            egui::ComboBox::from_id_salt("object")
                .width(180.0)
                .height(320.0)
                .selected_text(i18n::object(l, f.object))
                .show_ui(ui, |ui| {
                    for o in Object::ALL {
                        ui.selectable_value(&mut f.object, o, i18n::object(l, o));
                    }
                })
                .response
                .labelled_by(label.id);
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(l.t("Entfernung", "Distance"));
            for d in Distance::ALL {
                ui.radio_value(&mut f.distance, d, i18n::distance(l, d));
            }
        });
        if f.object == Object::Sun {
            ui.label(
                RichText::new(l.t(
                    "Nie ohne zertifizierten Sonnenfilter vor der Öffnung auf die Sonne richten!",
                    "Never point at the Sun without a certified solar filter over the aperture!",
                ))
                .strong()
                .color(theme::ERROR),
            );
        }
    }

    fn ui_result(&mut self, ui: &mut egui::Ui) {
        let l = self.lang;
        theme::section(ui, "3", l.t("Ergebnis", "Result"));
        let result = match self.form.setup() {
            Some(s) => calculate(&s).map(|r| (s, r)),
            None => {
                ui.colored_label(
                    theme::ERROR,
                    l.t(
                        "Bitte die markierten Eingaben prüfen.",
                        "Please check the marked inputs.",
                    ),
                );
                return;
            }
        };
        match result {
            Ok((s, r)) => {
                preview::show(ui, l, &s, &r);
                ui.add_space(6.0);
                table(ui, l, &s, &r);
            }
            Err(Error::OutOfRange { field, .. }) => {
                ui.colored_label(theme::ERROR, i18n::field(l, field));
            }
            Err(e) => {
                ui.colored_label(theme::ERROR, e.to_string());
            }
        }
    }

    fn autosave(&mut self) {
        let (Some(dir), Some(s)) = (&self.config, self.form.setup()) else {
            return;
        };
        if self.saved != Some(s) {
            if let Err(e) = settings::save(&dir.join("settings.toml"), &s) {
                self.message = Some(e);
            }
            self.saved = Some(s);
        }
    }
}

/// Die eingebettete egui-Schrift kennt die Zeichen für Bogenminuten und
/// -sekunden nicht; in der Oberfläche stehen deshalb ' und ".
fn ascii_marks(unit: &str) -> &str {
    match unit {
        "′" => "'",
        "″" => "\"",
        other => other,
    }
}

/// Zahl ohne überflüssige Nullen, mit Dezimalkomma auf Deutsch.
fn short(l: Lang, v: f64) -> String {
    let s = v.to_string();
    match l {
        Lang::De => s.replace('.', ","),
        Lang::En => s,
    }
}

/// Eine Zeile des Eingaberasters mit Prüfung direkt am Feld.
fn number(ui: &mut egui::Ui, l: Lang, field: Field, text: &mut String, unit: &str) {
    let label = ui.label(i18n::field(l, field));
    ui.horizontal(|ui| {
        let empty_ok = field == Field::SensorPixels && text.trim().is_empty();
        let valid = empty_ok || value(field, text).is_some();
        let mut edit = egui::TextEdit::singleline(text).desired_width(80.0);
        if !valid {
            edit = edit.text_color(theme::ERROR);
        }
        ui.add(edit).labelled_by(label.id);
        ui.label(unit);
        if !valid {
            let (min, max) = tiu_astro_magnification_core::setup::limits(field);
            ui.colored_label(
                theme::ERROR,
                format!(
                    "{} {} – {}",
                    l.t("erlaubt:", "allowed:"),
                    short(l, min),
                    short(l, max)
                ),
            );
        }
    });
    ui.end_row();
}

fn table(ui: &mut egui::Ui, l: Lang, s: &Setup, r: &Report) {
    let angle = |deg| {
        let (v, unit) = format_angle(deg);
        format!("{}{}", l.num(v, 2), ascii_marks(unit))
    };
    let mut rows = vec![
        (
            l.t("Bildfeld (Breite × Höhe)", "Field of view (width × height)"),
            format!(
                "{} × {}",
                angle(r.field_width_deg),
                angle(r.field_height_deg)
            ),
        ),
        (
            l.t("Effektive Brennweite", "Effective focal length"),
            format!("{} mm", l.num(r.effective_focal_mm, 0)),
        ),
        (
            l.t("Öffnungsverhältnis", "Focal ratio"),
            format!("1:{}", l.num(r.f_ratio, 1)),
        ),
        (l.t("Crop-Faktor", "Crop factor"), l.num(r.crop, 2)),
        (
            l.t("Kleinbild-äquivalent", "35 mm equivalent"),
            format!("{} mm", l.num(r.equivalent_focal_mm, 0)),
        ),
        (
            l.t(
                "Vergrößerung (gegenüber 50 mm)",
                "Magnification (vs. 50 mm)",
            ),
            format!("{}×", l.num(r.magnification, 1)),
        ),
        (
            l.t("Max. sinnvolle Vergrößerung", "Max. useful magnification"),
            format!("{}×", l.num(r.max_useful_magnification, 0)),
        ),
        (
            l.t("Auflösungsgrenze (Dawes)", "Resolution limit (Dawes)"),
            format!("{}\"", l.num(r.dawes_limit_arcsec, 2)),
        ),
        (
            l.t("Scheinbarer Durchmesser", "Apparent diameter"),
            format!("{}\"", l.num(r.object_diameter_arcsec, 2)),
        ),
        (
            l.t("Videoauflösung", "Video resolution"),
            format!("{} × {}", r.video.width, r.video.height),
        ),
        (
            l.t("Durchmesser im Video", "Diameter in the video"),
            format!("{} px", l.num(r.object_video_px, 1)),
        ),
        (
            l.t("Fläche im Video", "Area in the video"),
            format!("{} px", l.num(r.object_video_area_px, 0)),
        ),
    ];
    if let Some(p) = &r.pixels {
        rows.push((
            l.t("Durchmesser im Foto", "Diameter in the photo"),
            format!("{} px", l.num(p.object_px, 1)),
        ));
        rows.push((
            l.t("Pixelgröße", "Pixel size"),
            format!("{} µm", l.num(p.pitch_um, 2)),
        ));
        rows.push((
            l.t("Abbildungsmaßstab", "Image scale"),
            format!("{}\"/px", l.num(p.scale_arcsec, 2)),
        ));
    }
    // Breites Fenster: zwei Tabellen nebeneinander, damit alles ohne Rollen passt
    if ui.available_width() >= 640.0 {
        let right = rows.split_off(rows.len().div_ceil(2));
        ui.horizontal_top(|ui| {
            grid(ui, "result-left", rows);
            ui.add_space(24.0);
            grid(ui, "result-right", right);
        });
    } else {
        grid(ui, "result", rows);
    }
    if let Some(p) = &r.pixels {
        let color = match p.sampling {
            tiu_astro_magnification_core::optics::Sampling::Good => theme::OK,
            _ => ui.visuals().text_color(),
        };
        ui.colored_label(
            color,
            format!(
                "Sampling: {} px {} – {}",
                l.num(p.per_dawes_limit, 2),
                l.t("je Auflösungsgrenze", "per resolution limit"),
                i18n::sampling(l, p.sampling)
            ),
        );
    }
    if s.barlow != 1.0 {
        ui.small(l.t(
            "Barlow / Reducer ist eingerechnet.",
            "Barlow / reducer is included.",
        ));
    }
}

fn grid(ui: &mut egui::Ui, id: &str, rows: Vec<(&str, String)>) {
    egui::Grid::new(id)
        .num_columns(2)
        .striped(true)
        .spacing([12.0, 4.0])
        .show(ui, |ui| {
            for (name, v) in rows {
                ui.label(name);
                ui.label(RichText::new(v).strong());
                ui.end_row();
            }
        });
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        header::header(ui, &mut self.lang, &mut self.logo, &mut self.flags);
        egui::CentralPanel::default_margins().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.ui_equipment(ui);
                    self.ui_object(ui);
                    self.ui_result(ui);
                });
        });
        self.autosave();
    }
}
