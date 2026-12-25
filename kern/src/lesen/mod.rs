//! Bilddateien lesen: FITS, TIFF, PNG und JPEG. Alle kommen linear an, Zeilen von oben nach unten.

pub mod fits;
mod raster;

use crate::{Ergebnis, FloatBild};
use std::path::Path;

pub fn bild(pfad: &Path) -> Ergebnis<FloatBild> {
    match pfad.extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
        Some("fits" | "fit" | "fts") => fits::lesen(pfad),
        Some("tif" | "tiff") => raster::tiff(pfad),
        _ => raster::uebliches(pfad),
    }
}
