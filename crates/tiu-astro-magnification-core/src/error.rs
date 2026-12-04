//! Fehler des Rechenkerns.

/// Eingabefeld, auf das sich ein Fehler bezieht.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Focal,
    Aperture,
    Barlow,
    SensorWidth,
    SensorHeight,
    SensorPixels,
    VideoWidth,
    VideoHeight,
}

impl Field {
    /// Englischer Name für Fehlermeldungen der Kommandozeile.
    pub fn name(self) -> &'static str {
        match self {
            Field::Focal => "focal length",
            Field::Aperture => "aperture",
            Field::Barlow => "Barlow factor",
            Field::SensorWidth => "sensor width",
            Field::SensorHeight => "sensor height",
            Field::SensorPixels => "sensor pixels",
            Field::VideoWidth => "video width",
            Field::VideoHeight => "video height",
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{} must be between {min} and {max}", field.name())]
    OutOfRange { field: Field, min: f64, max: f64 },
    #[error("invalid setup file: {0}")]
    Parse(String),
}
