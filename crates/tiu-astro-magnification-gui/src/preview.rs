//! Maßstäbliche Vorschau: Sensorfläche, Video-Ausschnitt und Objekt.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, StrokeKind, vec2};
use tiu_astro_magnification_core::{Report, Setup};

use crate::i18n::{self, Lang};

const SKY: Color32 = Color32::from_rgb(0x14, 0x12, 0x1C);
const FRAME: Color32 = Color32::from_rgb(0xB9, 0x97, 0xE2);
const TEXT: Color32 = Color32::from_rgb(0xE6, 0xE0, 0xF0);

pub fn show(ui: &mut egui::Ui, l: Lang, s: &Setup, r: &Report) {
    let aspect = (s.sensor.width_mm / s.sensor.height_mm) as f32;
    let max_w = ui.available_width();
    let height = (max_w / aspect).min(230.0);
    let size = vec2(height * aspect, height);
    let (area, resp) = ui.allocate_exact_size(vec2(max_w, height), egui::Sense::hover());
    // linksbündig mit den Eingaben und der Tabelle darunter
    let sensor = Rect::from_min_size(area.min, size);
    let per_mm = sensor.width() / s.sensor.width_mm as f32;
    let video = Rect::from_center_size(
        sensor.center(),
        vec2(r.video_area.width_mm as f32, r.video_area.height_mm as f32) * per_mm,
    );
    let name = i18n::object(l, s.object);
    let description = format!(
        "{}: {name}, {} px",
        l.t("Vorschau", "Preview"),
        l.num(r.object_video_px, 1)
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, description.clone()));

    let p = ui.painter_at(sensor);
    p.rect_filled(sensor, 4.0, SKY);
    p.rect_stroke(video, 0.0, Stroke::new(1.0, FRAME), StrokeKind::Inside);
    let [cr, cg, cb] = s.object.color();
    let color = Color32::from_rgb(cr, cg, cb);
    let radius = r.object_on_sensor_mm as f32 / 2.0 * per_mm;
    let center: Pos2 = sensor.center();
    // Maßstäblich zeichnen; sehr kleine Objekte zusätzlich markieren
    p.circle_filled(center, radius.max(0.6), color);
    if radius < 6.0 {
        p.circle_stroke(center, 14.0, Stroke::new(1.0, TEXT));
        p.text(
            center + vec2(0.0, 20.0),
            egui::Align2::CENTER_TOP,
            format!("{name}: {} px", l.num(r.object_video_px, 1)),
            egui::FontId::proportional(12.0),
            TEXT,
        );
    }
    p.text(
        video.left_top() + vec2(6.0, 4.0),
        egui::Align2::LEFT_TOP,
        format!(
            "{} {} × {}",
            if s.open_gate { "Open Gate" } else { "Video" },
            r.video.width,
            r.video.height
        ),
        egui::FontId::proportional(12.0),
        FRAME,
    );
}
