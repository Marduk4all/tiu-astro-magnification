//! Videoformate und der Sensorausschnitt, den ein Video nutzt.

use serde::{Deserialize, Serialize};

use crate::sensor::Sensor;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Video {
    pub width: u32,
    pub height: u32,
}

impl Video {
    pub const fn new(width: u32, height: u32) -> Self {
        Video { width, height }
    }

    /// Open Gate: bei gegebener Breite folgt die Höhe aus dem Seitenverhältnis
    /// des Sensors, gerundet auf eine gerade Zeilenzahl (bei Video üblich).
    pub fn open_gate(width: u32, s: Sensor) -> Self {
        let lines = f64::from(width) * s.height_mm / s.width_mm;
        Video::new(width, (lines / 2.0).round() as u32 * 2)
    }

    /// Größtes Rechteck im Seitenverhältnis des Videos, das auf den Sensor passt.
    pub fn crop_of(self, s: Sensor) -> Sensor {
        let aspect = f64::from(self.width) / f64::from(self.height);
        let width_mm = s.width_mm.min(s.height_mm * aspect);
        Sensor::new(width_mm, width_mm / aspect)
    }
}

pub const FORMATS: &[(&str, &str, Video)] = &[
    ("4k", "4K (3840 × 2160)", Video::new(3840, 2160)),
    ("1080p", "1080p (1920 × 1080)", Video::new(1920, 1080)),
    ("720p", "720p (1280 × 720)", Video::new(1280, 720)),
    ("svga", "SVGA (800 × 600)", Video::new(800, 600)),
    ("vga", "VGA (640 × 480)", Video::new(640, 480)),
];

pub fn find(key: &str) -> Option<Video> {
    FORMATS
        .iter()
        .find(|f| f.0.eq_ignore_ascii_case(key))
        .map(|f| f.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_gate_height_follows_sensor() {
        let ff = Sensor::new(36.0, 24.0);
        assert_eq!(Video::open_gate(1920, ff), Video::new(1920, 1280));
        assert_eq!(Video::open_gate(6000, ff), Video::new(6000, 4000));
        // 1442,8 Zeilen → gerade Zahl
        assert_eq!(Video::open_gate(1920, Sensor::new(17.3, 13.0)).height, 1442);
    }

    #[test]
    fn wide_video_crops_height_and_narrow_video_crops_width() {
        let ff = Sensor::new(36.0, 24.0);
        let hd = Video::new(1920, 1080).crop_of(ff);
        assert!((hd.width_mm - 36.0).abs() < 1e-9 && (hd.height_mm - 20.25).abs() < 1e-9);
        let vga = Video::new(640, 480).crop_of(ff);
        assert!((vga.width_mm - 32.0).abs() < 1e-9 && (vga.height_mm - 24.0).abs() < 1e-9);
    }
}
