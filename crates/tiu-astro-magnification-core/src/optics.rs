//! Optische Grundformeln.

/// Bildwinkel in Grad für ein Sensormaß bei gegebener Brennweite.
pub fn field_deg(size_mm: f64, focal_mm: f64) -> f64 {
    (2.0 * (size_mm / (2.0 * focal_mm)).atan()).to_degrees()
}

/// Durchmesser des Bildes eines Objekts in der Brennebene.
pub fn image_size_mm(angle_arcsec: f64, focal_mm: f64) -> f64 {
    2.0 * focal_mm * (angle_arcsec / 3600.0 / 2.0).to_radians().tan()
}

/// Vergrößerung gegenüber dem Normalobjektiv (50 mm an Kleinbild).
pub fn magnification(focal_mm: f64, crop: f64) -> f64 {
    focal_mm * crop / 50.0
}

/// Faustregel: sinnvolle Höchstvergrößerung = 2 × Öffnung in mm.
pub fn max_useful_magnification(aperture_mm: f64) -> f64 {
    2.0 * aperture_mm
}

/// Auflösungsgrenze nach Dawes in Bogensekunden.
pub fn dawes_limit_arcsec(aperture_mm: f64) -> f64 {
    116.0 / aperture_mm
}

/// Pixelgröße in Mikrometern.
pub fn pixel_pitch_um(sensor_width_mm: f64, pixels_wide: u32) -> f64 {
    sensor_width_mm / f64::from(pixels_wide) * 1000.0
}

/// Abbildungsmaßstab in Bogensekunden je Pixel.
pub fn image_scale_arcsec(pitch_um: f64, focal_mm: f64) -> f64 {
    (pitch_um / 1000.0 / focal_mm).atan().to_degrees() * 3600.0
}

/// Abtastung: Pixel je Auflösungsgrenze.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sampling {
    /// weniger als 2 Pixel: Auflösung der Optik wird verschenkt
    Under,
    /// 2 bis 3,5 Pixel
    Good,
    /// mehr als 3,5 Pixel: Vergrößerung ohne Gewinn an Details
    Over,
}

impl Sampling {
    /// Bewertet den auf zwei Stellen gerundeten Wert – so wie er angezeigt
    /// wird, damit nie „2,00 – unterabgetastet“ erscheint.
    pub fn of(pixels_per_limit: f64) -> Self {
        let shown = (pixels_per_limit * 100.0).round() / 100.0;
        if shown < 2.0 {
            Sampling::Under
        } else if shown <= 3.5 {
            Sampling::Good
        } else {
            Sampling::Over
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verdict_matches_the_displayed_value() {
        assert_eq!(Sampling::of(1.955), Sampling::Under);
        assert_eq!(Sampling::of(1.996), Sampling::Good);
        assert_eq!(Sampling::of(3.504), Sampling::Good);
        assert_eq!(Sampling::of(3.506), Sampling::Over);
    }
}
