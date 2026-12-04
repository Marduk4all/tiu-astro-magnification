//! Barrierefreiheit (FRAMEWORK.md §6): Jedes Bedienelement hat einen Namen für
//! Screenreader (AccessKit); geprüft in beiden Sprachen, mit eigenem Sensor,
//! Sonnenwarnung und aufgeklappten Presets.
#![allow(clippy::unwrap_used)]

use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use tiu_astro_magnification_core::{Object, Sensor, Setup};
use tiu_astro_magnification_gui::app::App;
use tiu_astro_magnification_gui::i18n::Lang;

fn harness(lang: Lang, setup: Setup) -> Harness<'static, App> {
    Harness::builder()
        .with_size(egui::vec2(760.0, 2000.0))
        .build_eframe(move |_cc| App::with_setup(lang, &setup))
}

#[test]
fn every_control_has_an_accessible_name() {
    for lang in [Lang::En, Lang::De] {
        let setup = Setup {
            sensor: Sensor::new(10.0, 8.0),
            object: Object::Sun,
            ..Setup::default()
        };
        let mut h = harness(lang, setup);
        h.run_steps(2);
        h.get_by_label(lang.t("Eigene Presets", "My presets"))
            .click();
        h.run_steps(4);
        for label in [
            lang.t("Brennweite", "Focal length"),
            lang.t("Sensorbreite", "Sensor width"),
            lang.t("Himmelsobjekt", "Celestial object"),
            "DE",
            "EN",
        ] {
            assert!(
                h.query_all_by_label(label).next().is_some(),
                "{lang:?}: {label} fehlt"
            );
        }
        assert!(
            h.query_all_by_label_contains(lang.t("Vorschau:", "Preview:"))
                .next()
                .is_some(),
            "{lang:?}: Vorschau fehlt"
        );
    }
}

#[test]
fn invalid_input_shows_a_hint_instead_of_a_result() {
    let setup = Setup {
        aperture_mm: 0.0,
        ..Setup::default()
    };
    let mut h = harness(Lang::En, setup);
    h.run_steps(2);
    assert!(
        h.query_by_label("Please check the marked inputs.")
            .is_some()
    );
}

/// Aufgeklappte Sensorliste: ein Zeichen ohne Glyphe in der Schrift ließe den
/// Test abbrechen (so fiel das Zollzeichen ″ zunächst nicht auf).
#[test]
fn sensor_list_renders_all_names() {
    for lang in [Lang::En, Lang::De] {
        let setup = Setup {
            sensor: Sensor::new(4.5, 3.4),
            ..Setup::default()
        };
        let mut h = harness(lang, setup);
        h.run_steps(2);
        h.get_by_value("1/3.2\"").click();
        h.run_steps(4);
        assert!(
            h.query_by_label("2/3\"").is_some(),
            "{lang:?}: Liste nicht offen"
        );
    }
}

#[test]
fn open_gate_calculates_the_height_and_names_the_assumption() {
    let setup = Setup {
        open_gate: true,
        ..Setup::default()
    };
    let mut h = harness(Lang::En, setup);
    h.run_steps(2);
    for label in ["Video width", "px × 1280 px (calculated)", "1920 × 1280"] {
        assert!(
            h.query_all_by_label(label).next().is_some(),
            "{label} fehlt"
        );
    }
    assert!(
        h.query_all_by_label_contains("full sensor readout")
            .next()
            .is_some()
    );
}
