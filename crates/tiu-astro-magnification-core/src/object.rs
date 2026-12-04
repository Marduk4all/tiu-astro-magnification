//! Himmelsobjekte und ihr scheinbarer Durchmesser von der Erde aus.
//!
//! Quelle: NASA NSSDCA Planetary Fact Sheets
//! (https://nssdc.gsfc.nasa.gov/planetary/factsheet/, abgerufen 04.12.2026).
//! Mond: das Datenblatt nennt keine Spanne; sie ist geozentrisch berechnet aus
//! Radius 1737,4 km und Entfernung 363 300 / 384 400 / 405 500 km.
//! „Durchschnitt“ ist bei Sonne (Wert bei 1 AE) und Mond (mittlere Entfernung)
//! der Wert bei mittlerem Abstand, bei den Planeten die Mitte der Spanne.
//! Saturn: Planetenscheibe ohne Ringe.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Object {
    Sun,
    Moon,
    Mercury,
    Venus,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
    Pluto,
}

/// Entfernung zur Erde: nah = größter scheinbarer Durchmesser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Distance {
    Nearest,
    Average,
    Farthest,
}

impl Distance {
    pub const ALL: [Distance; 3] = [Distance::Nearest, Distance::Average, Distance::Farthest];
}

impl Object {
    pub const ALL: [Object; 10] = [
        Object::Sun,
        Object::Moon,
        Object::Mercury,
        Object::Venus,
        Object::Mars,
        Object::Jupiter,
        Object::Saturn,
        Object::Uranus,
        Object::Neptune,
        Object::Pluto,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Object::Sun => "Sun",
            Object::Moon => "Moon",
            Object::Mercury => "Mercury",
            Object::Venus => "Venus",
            Object::Mars => "Mars",
            Object::Jupiter => "Jupiter",
            Object::Saturn => "Saturn",
            Object::Uranus => "Uranus",
            Object::Neptune => "Neptune",
            Object::Pluto => "Pluto",
        }
    }

    /// Scheinbarer Durchmesser in Bogensekunden: (fern, Durchschnitt, nah).
    fn range_arcsec(self) -> (f64, f64, f64) {
        let mid = |a: f64, b: f64| (a, (a + b) / 2.0, b);
        match self {
            Object::Sun => (1887.0, 1919.0, 1952.0),
            Object::Moon => (1768.0, 1865.0, 1973.0),
            Object::Mercury => mid(4.5, 13.0),
            Object::Venus => mid(9.7, 66.1),
            Object::Mars => mid(3.5, 25.6),
            Object::Jupiter => mid(30.5, 50.1),
            Object::Saturn => mid(14.5, 19.9),
            Object::Uranus => mid(3.3, 4.1),
            Object::Neptune => mid(2.2, 2.4),
            Object::Pluto => mid(0.06, 0.11),
        }
    }

    pub fn diameter_arcsec(self, d: Distance) -> f64 {
        let (far, avg, near) = self.range_arcsec();
        match d {
            Distance::Farthest => far,
            Distance::Average => avg,
            Distance::Nearest => near,
        }
    }

    /// Darstellungsfarbe (RGB). Das Original gab sie in PureBasics
    /// BGR-Schreibweise an; hier umgerechnet.
    pub fn color(self) -> [u8; 3] {
        match self {
            Object::Sun => [0xFF, 0xFB, 0x00],
            Object::Moon => [0xBE, 0xBE, 0xBE],
            Object::Mercury => [0x7D, 0x7D, 0x7D],
            Object::Venus => [0xCC, 0xA8, 0x28],
            Object::Mars => [0xDE, 0x24, 0x24],
            Object::Jupiter => [0xFA, 0xC9, 0x75],
            Object::Saturn => [0xC7, 0xB0, 0x89],
            Object::Uranus => [0x80, 0x94, 0xC2],
            Object::Neptune => [0x58, 0x8A, 0xFF],
            Object::Pluto => [0x94, 0x08, 0x08],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearer_is_larger() {
        for o in Object::ALL {
            let d = |x| o.diameter_arcsec(x);
            assert!(d(Distance::Nearest) > d(Distance::Average), "{o:?}");
            assert!(d(Distance::Average) > d(Distance::Farthest), "{o:?}");
        }
    }
}
