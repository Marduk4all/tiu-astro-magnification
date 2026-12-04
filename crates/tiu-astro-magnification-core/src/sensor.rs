//! Sensorformate – die einzige Tabelle dafür (das Original pflegte sie doppelt).

use serde::{Deserialize, Serialize};

/// Diagonale des Kleinbildformats 36 × 24 mm, Bezug für den Crop-Faktor.
pub const FULL_FRAME_DIAGONAL_MM: f64 = 43.266_615_305_567_875;

/// Sensorfläche in Millimetern.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Sensor {
    pub width_mm: f64,
    pub height_mm: f64,
}

impl Sensor {
    pub const fn new(width_mm: f64, height_mm: f64) -> Self {
        Sensor {
            width_mm,
            height_mm,
        }
    }

    pub fn diagonal_mm(self) -> f64 {
        self.width_mm.hypot(self.height_mm)
    }

    /// Crop-Faktor über die Diagonale.
    pub fn crop(self) -> f64 {
        FULL_FRAME_DIAGONAL_MM / self.diagonal_mm()
    }
}

/// Eingebautes Sensorformat.
#[derive(Debug, Clone, Copy)]
pub struct Format {
    pub key: &'static str,
    pub name: &'static str,
    pub sensor: Sensor,
}

const fn f(key: &'static str, name: &'static str, w: f64, h: f64) -> Format {
    Format {
        key,
        name,
        sensor: Sensor::new(w, h),
    }
}

/// Formate wie im Original; „Vollformat 48 × 36“ heißt jetzt Mittelformat.
pub const FORMATS: &[Format] = &[
    f("1/3.2", "1/3.2″", 4.5, 3.4),
    f("1/2.7", "1/2.7″", 5.4, 4.0),
    f("1/2.5", "1/2.5″", 5.8, 4.3),
    f("1/2.3", "1/2.3″ (Pentax Q)", 6.17, 4.55),
    f("1/1.8", "1/1.8″", 7.2, 5.4),
    f("1/1.7", "1/1.7″ (Pentax Q-S1)", 7.44, 5.58),
    f("2/3", "2/3″", 8.8, 6.6),
    f("cx", "CX (1″)", 13.2, 8.8),
    f("mft", "Micro Four Thirds", 17.3, 13.0),
    f("foveon", "Foveon", 20.7, 13.8),
    f("aps-c", "APS-C (Canon)", 22.2, 14.8),
    f("dx", "DX / APS-C", 23.7, 15.6),
    f("full-frame", "35 mm full frame", 36.0, 24.0),
    f("medium", "Medium format 48 × 36", 48.0, 36.0),
];

pub fn find(key: &str) -> Option<&'static Format> {
    FORMATS.iter().find(|f| f.key.eq_ignore_ascii_case(key))
}

/// Eingebautes Format mit genau diesen Maßen.
pub fn matching(s: Sensor) -> Option<&'static Format> {
    FORMATS.iter().find(|f| f.sensor == s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_uses_diagonal() {
        assert!((find("full-frame").unwrap().sensor.crop() - 1.0).abs() < 1e-12);
        assert!((find("mft").unwrap().sensor.crop() - 1.999).abs() < 1e-3);
    }

    #[test]
    fn keys_are_unique() {
        for a in FORMATS {
            assert_eq!(FORMATS.iter().filter(|b| b.key == a.key).count(), 1);
        }
    }
}
