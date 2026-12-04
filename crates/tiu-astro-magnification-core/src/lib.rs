//! Rechenkern von TIU Astro Magnification: Bildfeld, Vergrößerung und Größe
//! eines Himmelsobjekts im Bild. Ohne GUI- und CLI-Abhängigkeiten.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::panic))]

pub mod error;
pub mod job;
pub mod object;
pub mod optics;
pub mod sensor;
pub mod setup;
pub mod video;

pub use error::Error;
pub use job::{Report, calculate};
pub use object::{Distance, Object};
pub use sensor::Sensor;
pub use setup::Setup;
pub use video::Video;
