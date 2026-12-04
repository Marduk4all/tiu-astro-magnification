//! Farben und Abschnittsköpfe – gleicher Aufbau wie TIU Audio Leveler und TIU
//! Audio Ducker (eigene Projekte, MIT OR Apache-2.0), hier mit violetter Palette.

use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};

/// Violett (Icon oben).
pub const ACCENT: Color32 = Color32::from_rgb(0x6D, 0x28, 0xA8);
/// Magenta (Icon unten).
pub const ACCENT2: Color32 = Color32::from_rgb(0xB8, 0x32, 0x80);
pub const OK: Color32 = Color32::from_rgb(0x1B, 0x8A, 0x4B);
pub const WARN: Color32 = Color32::from_rgb(0xD9, 0x8A, 0x0E);
pub const ERROR: Color32 = Color32::from_rgb(0xA6, 0x1B, 0x29);
/// Palette fest anwenden: helles Thema erzwingen und die Farben für Hell
/// *und* Dunkel setzen. Nur `ctx.set_visuals(visuals())` reicht nicht – eframe
/// übernimmt beim Start die Systemvorgabe und ersetzt dann Hintergrund,
/// Auswahl und Widgets durch die egui-Standardfarben (in Test-Screenshots
/// unsichtbar, nur im echten Fenster). In `App::new`: `theme::apply(&cc.egui_ctx)`.
pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Light);
    ctx.set_visuals_of(egui::Theme::Light, visuals());
    ctx.set_visuals_of(egui::Theme::Dark, visuals());
}

pub fn visuals() -> Visuals {
    let mut v = Visuals::light();
    v.panel_fill = Color32::from_rgb(0xF9, 0xF7, 0xFC);
    v.window_fill = Color32::WHITE;
    v.faint_bg_color = Color32::from_rgb(0xF2, 0xED, 0xFA);
    v.extreme_bg_color = Color32::WHITE;
    v.hyperlink_color = ACCENT;
    v.error_fg_color = ERROR;
    v.warn_fg_color = WARN;
    v.selection.bg_fill = Color32::from_rgb(0xD9, 0xC4, 0xF2);
    v.selection.stroke = Stroke::new(1.0, ACCENT);
    let r = CornerRadius::same(6);
    let w = &mut v.widgets;
    w.inactive.weak_bg_fill = Color32::from_rgb(0xEA, 0xDF, 0xF7);
    w.inactive.bg_fill = Color32::from_rgb(0xDF, 0xD0, 0xF2);
    w.hovered.weak_bg_fill = Color32::from_rgb(0xE1, 0xD1, 0xF4);
    w.hovered.bg_fill = Color32::from_rgb(0xCF, 0xB6, 0xEC);
    w.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    w.active.weak_bg_fill = Color32::from_rgb(0xB9, 0x97, 0xE2);
    w.active.bg_fill = ACCENT;
    w.active.bg_stroke = Stroke::new(1.0, ACCENT);
    for s in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        s.corner_radius = r;
    }
    v.slider_trailing_fill = true;
    v
}

/// Abschnittsüberschrift mit farbiger Nummer.
pub fn section(ui: &mut egui::Ui, nr: &str, title: &str) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(ACCENT)
            .corner_radius(CornerRadius::same(11))
            .inner_margin(egui::Margin::symmetric(7, 1))
            .show(ui, |ui| {
                ui.label(egui::RichText::new(nr).strong().color(Color32::WHITE));
            });
        ui.label(egui::RichText::new(title).heading().strong().color(ACCENT));
    });
    ui.add_space(2.0);
}
