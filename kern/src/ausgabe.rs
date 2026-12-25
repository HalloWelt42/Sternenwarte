//! Fertige Bilder: entwickelt, ausgerichtet und als Datei gesichert. Die Datei zeigt genau das Bild der Ansicht, aber
//! nie ihre Hilfen wie die Marken für Überbelichtung.

use crate::entwickeln::Tafel;
use crate::{Ergebnis, Fehler, FloatBild};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::io::{BufWriter, Write};
use std::path::Path;

/// Wie das Bild gezeigt wird: erst im Uhrzeigersinn gedreht, dann waagerecht gespiegelt
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Ausrichtung {
    /// Vierteldrehungen, 0 bis 3
    pub viertel: u8,
    pub gespiegelt: bool,
}

impl Ausrichtung {
    /// Größe nach dem Drehen
    pub fn masse(&self, b: usize, h: usize) -> (usize, usize) {
        if self.viertel % 2 == 1 {
            (h, b)
        } else {
            (b, h)
        }
    }

    /// Woher der Pixel an dieser Stelle des fertigen Bildes kommt
    fn quelle(&self, x: usize, y: usize, b: usize, h: usize) -> (usize, usize) {
        let (breite, _) = self.masse(b, h);
        let x = if self.gespiegelt { breite - 1 - x } else { x };
        match self.viertel % 4 {
            0 => (x, y),
            1 => (y, h - 1 - x),
            2 => (b - 1 - x, h - 1 - y),
            _ => (b - 1 - y, x),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dateiart {
    Png,
    Tiff,
    Jpeg,
}

impl Dateiart {
    pub fn aus(pfad: &Path) -> Option<Self> {
        match pfad.extension()?.to_str()?.to_lowercase().as_str() {
            "png" => Some(Self::Png),
            "tif" | "tiff" => Some(Self::Tiff),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            _ => None,
        }
    }
}

/// Farben nebeneinander, 16 Bit je Farbe
fn rgb16(bild: &FloatBild, tafel: &Tafel, lage: Ausrichtung) -> (usize, usize, Vec<u16>) {
    let (b, h) = lage.masse(bild.breite, bild.hoehe);
    let mut aus = vec![0u16; b * h * 3];
    aus.par_chunks_mut(b * 3).enumerate().for_each(|(y, zeile)| {
        for (x, ziel) in zeile.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let (qx, qy) = lage.quelle(x, y, bild.breite, bild.hoehe);
            let farben = tafel.farben(bild, qy * bild.breite + qx);
            *ziel = farben.map(|w| (w * 65535.0 + 0.5) as u16);
        }
    });
    (b, h, aus)
}

fn rgb8(werte: &[u16]) -> Vec<u8> {
    werte.par_iter().map(|&w| ((w as u32 + 128) / 257) as u8).collect()
}

/// Als JPEG im Speicher, etwa für kleine Vorschauen
pub fn jpeg(bild: &FloatBild, tafel: &Tafel, lage: Ausrichtung, guete: u8) -> Ergebnis<Vec<u8>> {
    let (b, h, werte) = rgb16(bild, tafel, lage);
    let mut aus = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut aus, guete)
        .encode(&rgb8(&werte), b as u32, h as u32, image::ExtendedColorType::Rgb8)
        .map_err(|e| Fehler::inhalt(format!("Die Vorschau ließ sich nicht packen: {e}")))?;
    Ok(aus)
}

/// Sichert das entwickelte Bild: PNG und TIFF mit 16 Bit je Farbe, JPEG mit 8. Bis alles geschrieben ist, steht es unter
/// einem vorläufigen Namen; eine vorhandene Datei bleibt so bei einem Fehler heil.
pub fn sichern(bild: &FloatBild, tafel: &Tafel, lage: Ausrichtung, ziel: &Path) -> Ergebnis<()> {
    let art = Dateiart::aus(ziel).ok_or_else(|| Fehler::inhalt("Möglich sind PNG, TIFF und JPEG"))?;
    let (b, h, werte) = rgb16(bild, tafel, lage);
    datei_ersetzen(ziel, |datei| {
        match art {
            Dateiart::Tiff => tiff::encoder::TiffEncoder::new(&mut *datei)
                .and_then(|mut t| t.write_image::<tiff::encoder::colortype::RGB16>(b as u32, h as u32, &werte))
                .map_err(|e| e.to_string()),
            Dateiart::Png => {
                let bytes: Vec<u8> = werte.par_iter().flat_map_iter(|w| w.to_ne_bytes()).collect();
                image::ImageEncoder::write_image(
                    image::codecs::png::PngEncoder::new(&mut *datei),
                    &bytes,
                    b as u32,
                    h as u32,
                    image::ExtendedColorType::Rgb16,
                )
                .map_err(|e| e.to_string())
            }
            Dateiart::Jpeg => image::codecs::jpeg::JpegEncoder::new_with_quality(&mut *datei, 95)
                .encode(&rgb8(&werte), b as u32, h as u32, image::ExtendedColorType::Rgb8)
                .map_err(|e| e.to_string()),
        }?;
        datei.flush().map_err(|e| e.to_string())
    })
}

/// Schreibt daneben und tauscht erst zum Schluss.
pub fn datei_ersetzen(
    ziel: &Path,
    schreiben: impl FnOnce(&mut BufWriter<std::fs::File>) -> Result<(), String>,
) -> Ergebnis<()> {
    let mut name = std::ffi::OsString::from(".");
    name.push(ziel.file_name().unwrap_or_default());
    name.push(".teil");
    let teil = ziel.with_file_name(name);
    let ablauf = || -> Result<(), String> {
        let mut datei = BufWriter::new(std::fs::File::create(&teil).map_err(|e| e.to_string())?);
        schreiben(&mut datei)?;
        datei.into_inner().map_err(|e| e.to_string())?.sync_all().map_err(|e| e.to_string())?;
        std::fs::rename(&teil, ziel).map_err(|e| e.to_string())
    };
    ablauf().map_err(|grund| {
        // Nur die eigene, unfertige Datei
        let _ = std::fs::remove_file(&teil);
        Fehler::schreiben(ziel, grund)
    })
}

#[cfg(test)]
mod pruefung {
    use super::*;
    use crate::entwickeln::{stile, Grundwerte};

    /// 3 x 2 Pixel mit den Werten 0 bis 5, linear entwickelt
    fn beispiel() -> (FloatBild, Tafel) {
        let bild = FloatBild::neu(3, 2, 1, (0..6).map(|w| w as f32).collect());
        let tafel = Tafel::neu(&Grundwerte::von(&bild), &stile()[0].werte);
        (bild, tafel)
    }

    fn gelegt(viertel: u8, gespiegelt: bool) -> Vec<u16> {
        let (bild, tafel) = beispiel();
        let (_, _, w) = rgb16(&bild, &tafel, Ausrichtung { viertel, gespiegelt });
        w.chunks(3).map(|p| (p[0] as f32 / 13107.0).round() as u16).collect()
    }

    #[test]
    fn drehen_und_spiegeln() {
        assert_eq!(gelegt(0, false), [0, 1, 2, 3, 4, 5]);
        assert_eq!(gelegt(1, false), [3, 0, 4, 1, 5, 2], "im Uhrzeigersinn");
        assert_eq!(gelegt(2, false), [5, 4, 3, 2, 1, 0]);
        assert_eq!(gelegt(3, false), [2, 5, 1, 4, 0, 3]);
        assert_eq!(gelegt(0, true), [2, 1, 0, 5, 4, 3]);
        assert_eq!(gelegt(1, true), [0, 3, 1, 4, 2, 5], "erst gedreht, dann gespiegelt");
    }

    #[test]
    fn dateien_tragen_groesse_und_werte() {
        let ordner = tempfile::tempdir().unwrap();
        let (bild, tafel) = beispiel();
        for name in ["a.png", "a.tiff", "a.jpg"] {
            let ziel = ordner.path().join(name);
            sichern(&bild, &tafel, Ausrichtung { viertel: 1, gespiegelt: false }, &ziel).unwrap();
            let zurueck = crate::lesen::bild(&ziel).unwrap();
            assert_eq!((zurueck.breite, zurueck.hoehe, zurueck.kanaele), (2, 3, 3), "{name}");
        }
        let zurueck = crate::lesen::bild(&ordner.path().join("a.tiff")).unwrap();
        assert!((zurueck.daten[4] - 65535.0).abs() < 1.0, "16 Bit im TIFF: {:?}", &zurueck.daten[..6]);
        assert_eq!(std::fs::read_dir(ordner.path()).unwrap().count(), 3, "nichts Unfertiges bleibt liegen");
    }

    #[test]
    fn bei_einem_fehler_bleibt_die_alte_datei() {
        let ordner = tempfile::tempdir().unwrap();
        let ziel = ordner.path().join("bild.png");
        std::fs::write(&ziel, "alt").unwrap();
        assert!(datei_ersetzen(&ziel, |_| Err("voll".into())).is_err());
        assert_eq!(std::fs::read_to_string(&ziel).unwrap(), "alt");
        assert_eq!(std::fs::read_dir(ordner.path()).unwrap().count(), 1);
    }
}
