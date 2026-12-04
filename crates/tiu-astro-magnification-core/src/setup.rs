//! Eingaben mit Prüfung; als TOML speicherbar (Einstellungen und Presets).

use serde::{Deserialize, Serialize};

use crate::error::{Error, Field};
use crate::object::{Distance, Object};
use crate::sensor::Sensor;
use crate::video::Video;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Setup {
    pub focal_mm: f64,
    pub aperture_mm: f64,
    /// Faktor der Barlow-Linse bzw. des Reducers, 1 = ohne.
    pub barlow: f64,
    /// Pixel in der Breite des Fotosensors; ohne Angabe keine Pixelwerte.
    /// 0 in der Datei = nicht angegeben (TOML kennt kein „leer“).
    #[serde(with = "pixels_toml")]
    pub sensor_pixels: Option<u32>,
    pub object: Object,
    pub distance: Distance,
    pub sensor: Sensor,
    pub video: Video,
    /// Open Gate: ganze Sensorfläche, von `video` zählt nur die Breite.
    pub open_gate: bool,
}

impl Default for Setup {
    /// Startwerte wie im Original.
    fn default() -> Self {
        Setup {
            focal_mm: 900.0,
            aperture_mm: 90.0,
            barlow: 1.0,
            sensor_pixels: Some(6000),
            object: Object::Moon,
            distance: Distance::Average,
            sensor: Sensor::new(36.0, 24.0),
            video: Video::new(1920, 1080),
            open_gate: false,
        }
    }
}

mod pixels_toml {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(v: &Option<u32>, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u32(v.unwrap_or(0))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u32>, D::Error> {
        u32::deserialize(d).map(|n| (n > 0).then_some(n))
    }
}

/// Barlow-Linsen und Reducer wie im Original.
pub const BARLOWS: [f64; 8] = [1.0, 0.5, 0.75, 1.5, 2.0, 3.0, 4.0, 5.0];

/// Erlaubter Bereich eines Eingabefelds.
pub fn limits(field: Field) -> (f64, f64) {
    match field {
        Field::Focal => (1.0, 100_000.0),
        Field::Aperture => (1.0, 10_000.0),
        Field::Barlow => (0.1, 20.0),
        Field::SensorWidth | Field::SensorHeight => (0.5, 500.0),
        Field::SensorPixels => (16.0, 100_000.0),
        Field::VideoWidth | Field::VideoHeight => (16.0, 20_000.0),
    }
}

/// Prüft einen Wert gegen die Grenzen seines Felds (NaN ist ungültig).
pub fn check(field: Field, v: f64) -> Result<(), Error> {
    let (min, max) = limits(field);
    if v >= min && v <= max {
        Ok(())
    } else {
        Err(Error::OutOfRange { field, min, max })
    }
}

impl Setup {
    pub fn validate(&self) -> Result<(), Error> {
        check(Field::Focal, self.focal_mm)?;
        check(Field::Aperture, self.aperture_mm)?;
        check(Field::Barlow, self.barlow)?;
        check(Field::SensorWidth, self.sensor.width_mm)?;
        check(Field::SensorHeight, self.sensor.height_mm)?;
        if let Some(p) = self.sensor_pixels {
            check(Field::SensorPixels, f64::from(p))?;
        }
        check(Field::VideoWidth, f64::from(self.video.width))?;
        check(Field::VideoHeight, f64::from(self.effective_video().height))
    }

    /// Das tatsächlich aufgezeichnete Videoformat.
    pub fn effective_video(&self) -> Video {
        if self.open_gate {
            Video::open_gate(self.video.width, self.sensor)
        } else {
            self.video
        }
    }

    pub fn from_toml(text: &str) -> Result<Self, Error> {
        let s: Setup = toml::from_str(text).map_err(|e| Error::Parse(e.to_string()))?;
        s.validate()?;
        Ok(s)
    }

    pub fn to_toml(&self) -> Result<String, Error> {
        toml::to_string_pretty(self).map_err(|e| Error::Parse(e.to_string()))
    }
}

/// Zahl mit Dezimalpunkt oder -komma lesen.
pub fn parse_number(text: &str) -> Option<f64> {
    text.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_roundtrip() {
        let s = Setup {
            sensor_pixels: None,
            barlow: 0.75,
            ..Setup::default()
        };
        // `None` darf beim Lesen nicht zum Vorgabewert werden.
        let text = s.to_toml().unwrap();
        assert_eq!(Setup::from_toml(&text).unwrap(), s, "{text}");
    }

    #[test]
    fn comma_and_point() {
        assert_eq!(parse_number(" 6,17 "), Some(6.17));
        assert_eq!(parse_number("6.17"), Some(6.17));
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("nan"), None);
    }

    #[test]
    fn rejects_zero_negative_and_nan() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let s = Setup {
                aperture_mm: bad,
                ..Setup::default()
            };
            assert!(s.validate().is_err(), "{bad}");
        }
    }
}
