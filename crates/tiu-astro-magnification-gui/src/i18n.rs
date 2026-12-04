//! Sprache der Oberfläche: Englisch (Start) oder Deutsch, live umschaltbar
//! über die Flaggen-Knöpfe oben rechts (FRAMEWORK.md §6).
//! Herkunft: TIU Audio Ducker / Compressed PDF, `crates/*-gui/src/i18n.rs` (MIT OR Apache-2.0).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    /// Startsprache ist immer Englisch.
    #[default]
    En,
    De,
}

impl Lang {
    /// Text in der gewählten Sprache – Reihenfolge immer (Deutsch, Englisch).
    pub fn t(self, de: &'static str, en: &'static str) -> &'static str {
        match self {
            Lang::De => de,
            Lang::En => en,
        }
    }

    /// Zahl mit Dezimalkomma (Deutsch) bzw. -punkt (Englisch).
    pub fn num(self, v: f64, decimals: usize) -> String {
        let s = format!("{v:.decimals$}");
        match self {
            Lang::De => s.replace('.', ","),
            Lang::En => s,
        }
    }
}

use tiu_astro_magnification_core::error::Field;
use tiu_astro_magnification_core::optics::Sampling;
use tiu_astro_magnification_core::{Distance, Object};

pub fn object(l: Lang, o: Object) -> &'static str {
    match o {
        Object::Sun => l.t("Sonne", "Sun"),
        Object::Moon => l.t("Mond", "Moon"),
        Object::Mercury => l.t("Merkur", "Mercury"),
        Object::Venus => "Venus",
        Object::Mars => "Mars",
        Object::Jupiter => "Jupiter",
        Object::Saturn => l.t("Saturn (ohne Ringe)", "Saturn (without rings)"),
        Object::Uranus => "Uranus",
        Object::Neptune => l.t("Neptun", "Neptune"),
        Object::Pluto => "Pluto",
    }
}

pub fn distance(l: Lang, d: Distance) -> &'static str {
    match d {
        Distance::Nearest => l.t("nah", "nearest"),
        Distance::Average => l.t("Durchschnitt", "average"),
        Distance::Farthest => l.t("fern", "farthest"),
    }
}

/// Die eingebettete Schrift kennt das Zollzeichen ″ nicht; angezeigt wird `"`.
pub fn sensor(l: Lang, key: &str, name: &str) -> String {
    let text = match key {
        "full-frame" => l.t("Kleinbild / Vollformat", "35 mm full frame"),
        "medium" => l.t("Mittelformat 48 × 36", "Medium format 48 × 36"),
        _ => name,
    };
    text.replace('″', "\"")
}

pub fn field(l: Lang, f: Field) -> &'static str {
    match f {
        Field::Focal => l.t("Brennweite", "Focal length"),
        Field::Aperture => l.t("Öffnung", "Aperture"),
        Field::Barlow => l.t("Barlow-Faktor", "Barlow factor"),
        Field::SensorWidth => l.t("Sensorbreite", "Sensor width"),
        Field::SensorHeight => l.t("Sensorhöhe", "Sensor height"),
        Field::SensorPixels => l.t("Sensorpixel (Breite)", "Sensor pixels (width)"),
        Field::VideoWidth => l.t("Videobreite", "Video width"),
        Field::VideoHeight => l.t("Videohöhe", "Video height"),
    }
}

pub fn sampling(l: Lang, s: Sampling) -> &'static str {
    match s {
        Sampling::Under => l.t(
            "unterabgetastet – längere Brennweite oder Barlow zeigt mehr Details",
            "undersampled – a longer focal length or Barlow shows more detail",
        ),
        Sampling::Good => l.t("gut abgetastet", "well sampled"),
        Sampling::Over => l.t(
            "überabgetastet – mehr Vergrößerung bringt keine Details",
            "oversampled – more magnification adds no detail",
        ),
    }
}
