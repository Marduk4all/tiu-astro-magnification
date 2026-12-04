//! Screenshots der Oberfläche (Deutsch und Englisch), ohne Fenster gerendert.
//!
//! Aufruf: cargo run --release -p tiu-astro-magnification-gui --example screenshots -- [Zielordner]
#![allow(clippy::unwrap_used)]

use std::path::PathBuf;

use egui_kittest::Harness;
use tiu_astro_magnification_core::{Object, Setup};
use tiu_astro_magnification_gui::app::App;
use tiu_astro_magnification_gui::i18n::Lang;
use tiu_astro_magnification_gui::theme;

fn main() {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "docs/images".into()),
    );
    std::fs::create_dir_all(&out).unwrap();
    for (lang, tag) in [(Lang::De, "de"), (Lang::En, "en")] {
        for (view, object) in [
            ("moon", Object::Moon),
            ("opengate", Object::Moon),
            ("jupiter", Object::Jupiter),
        ] {
            let setup = Setup {
                object,
                open_gate: view == "opengate",
                ..Setup::default()
            };
            let mut h = Harness::builder()
                .with_size([720.0, 900.0])
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_eframe(move |cc| {
                    theme::apply(&cc.egui_ctx);
                    App::with_setup(lang, &setup)
                });
            h.run_steps(4);
            let path = out.join(format!("gui-{view}-{tag}.png"));
            h.render().unwrap().save(&path).unwrap();
            println!("{}", path.display());
        }
    }
}
