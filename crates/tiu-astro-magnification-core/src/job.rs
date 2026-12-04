//! Der gemeinsame Auftrag von Kommandozeile und Oberfläche.

use serde::Serialize;

use crate::error::Error;
use crate::optics::{self, Sampling};
use crate::sensor::Sensor;
use crate::setup::Setup;
use crate::video::Video;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Report {
    pub effective_focal_mm: f64,
    pub crop: f64,
    pub equivalent_focal_mm: f64,
    pub magnification: f64,
    pub max_useful_magnification: f64,
    pub f_ratio: f64,
    pub field_width_deg: f64,
    pub field_height_deg: f64,
    pub dawes_limit_arcsec: f64,
    pub object_diameter_arcsec: f64,
    /// Durchmesser des Objektbilds auf dem Sensor.
    pub object_on_sensor_mm: f64,
    /// Aufgezeichnetes Videoformat (bei Open Gate mit berechneter Höhe).
    pub video: Video,
    /// Vom Video genutzter Sensorausschnitt.
    pub video_area: Sensor,
    pub object_video_px: f64,
    pub object_video_area_px: f64,
    pub pixels: Option<Pixels>,
}

/// Werte, die die Pixelzahl des Sensors brauchen.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pixels {
    pub pitch_um: f64,
    pub scale_arcsec: f64,
    pub object_px: f64,
    pub per_dawes_limit: f64,
    #[serde(skip)]
    pub sampling: Sampling,
}

pub fn calculate(s: &Setup) -> Result<Report, Error> {
    s.validate()?;
    let focal = s.focal_mm * s.barlow;
    let crop = s.sensor.crop();
    let arcsec = s.object.diameter_arcsec(s.distance);
    let on_sensor = optics::image_size_mm(arcsec, focal);
    // Annahme: Full-Sensor-Readout, die Kamera beschneidet nicht zusätzlich
    let video = s.effective_video();
    let video_area = if s.open_gate {
        s.sensor
    } else {
        video.crop_of(s.sensor)
    };
    let video_px = on_sensor / video_area.width_mm * f64::from(video.width);
    let dawes = optics::dawes_limit_arcsec(s.aperture_mm);
    let pixels = s.sensor_pixels.map(|n| {
        let pitch_um = optics::pixel_pitch_um(s.sensor.width_mm, n);
        let scale_arcsec = optics::image_scale_arcsec(pitch_um, focal);
        let per_dawes_limit = dawes / scale_arcsec;
        Pixels {
            pitch_um,
            scale_arcsec,
            object_px: on_sensor / pitch_um * 1000.0,
            per_dawes_limit,
            sampling: Sampling::of(per_dawes_limit),
        }
    });
    Ok(Report {
        effective_focal_mm: focal,
        crop,
        equivalent_focal_mm: focal * crop,
        magnification: optics::magnification(focal, crop),
        max_useful_magnification: optics::max_useful_magnification(s.aperture_mm),
        f_ratio: focal / s.aperture_mm,
        field_width_deg: optics::field_deg(s.sensor.width_mm, focal),
        field_height_deg: optics::field_deg(s.sensor.height_mm, focal),
        dawes_limit_arcsec: dawes,
        object_diameter_arcsec: arcsec,
        object_on_sensor_mm: on_sensor,
        video,
        video_area,
        object_video_px: video_px,
        object_video_area_px: std::f64::consts::PI / 4.0 * video_px * video_px,
        pixels,
    })
}

/// Winkel in Grad lesbar: ab 1° in Grad, ab 1′ in Minuten, sonst Sekunden.
pub fn format_angle(deg: f64) -> (f64, &'static str) {
    if deg >= 1.0 {
        (deg, "°")
    } else if deg * 60.0 >= 1.0 {
        (deg * 60.0, "′")
    } else {
        (deg * 3600.0, "″")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64, eps: f64) {
        assert!((a - b).abs() < eps, "{a} ≠ {b}");
    }

    /// Referenzfall aus PLAN.md (Startwerte des Originals).
    #[test]
    fn reference_case() {
        let r = calculate(&Setup::default()).unwrap();
        near(r.field_width_deg, 2.2915, 1e-4);
        near(r.field_height_deg, 1.5278, 1e-4);
        near(r.f_ratio, 10.0, 1e-12);
        near(r.crop, 1.0, 1e-12);
        near(r.magnification, 18.0, 1e-12);
        near(r.max_useful_magnification, 180.0, 1e-12);
        // Mond 1865″: 8,1378 mm auf dem Sensor, 434 px im 1080p-Video
        near(r.object_on_sensor_mm, 8.1378, 1e-3);
        near(r.object_video_px, 434.02, 0.05);
        let p = r.pixels.unwrap();
        near(p.pitch_um, 6.0, 1e-12);
        near(p.scale_arcsec, 1.3751, 1e-4);
        assert_eq!(p.sampling, Sampling::Under);
    }

    #[test]
    fn barlow_doubles_focal_length() {
        let r = calculate(&Setup {
            barlow: 2.0,
            ..Setup::default()
        })
        .unwrap();
        near(r.effective_focal_mm, 1800.0, 1e-12);
        near(r.f_ratio, 20.0, 1e-12);
    }

    #[test]
    fn open_gate_uses_whole_sensor() {
        let s = Setup {
            open_gate: true,
            ..Setup::default()
        };
        let r = calculate(&s).unwrap();
        assert_eq!(r.video, Video::new(1920, 1280));
        assert_eq!(r.video_area, s.sensor);
        // volle Breite wie bei 16:9 → gleiche Objektgröße in Pixeln
        near(r.object_video_px, 434.02, 0.05);
    }

    #[test]
    fn without_sensor_pixels() {
        let s = Setup {
            sensor_pixels: None,
            ..Setup::default()
        };
        assert!(calculate(&s).unwrap().pixels.is_none());
    }

    #[test]
    fn angle_units() {
        assert_eq!(format_angle(2.0).1, "°");
        assert_eq!(format_angle(0.5).1, "′");
        assert_eq!(format_angle(0.001).1, "″");
    }
}
