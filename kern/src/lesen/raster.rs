//! TIFF, PNG und JPEG. Fließkommawerte und 16 Bit im TIFF sind schon linear, die üblichen Bildformate tragen die
//! sRGB-Kurve und werden zurückgerechnet.

use crate::{Ergebnis, Fehler, FloatBild};
use rayon::prelude::*;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use tiff::decoder::{Decoder, DecodingResult, Limits};
use tiff::ColorType;

pub fn tiff(pfad: &Path) -> Ergebnis<FloatBild> {
    tiff_lesen(pfad).map_err(|e| Fehler::lesen(pfad, e))
}

fn tiff_lesen(pfad: &Path) -> Result<FloatBild, String> {
    let datei = File::open(pfad).map_err(|e| e.to_string())?;
    let mut leser = Decoder::new(BufReader::new(datei)).map_err(|e| e.to_string())?.with_limits(Limits::unlimited());
    let (b, h) = leser.dimensions().map_err(|e| e.to_string())?;
    let je_pixel = match leser.colortype().map_err(|e| e.to_string())? {
        ColorType::Gray(_) => 1,
        ColorType::RGB(_) => 3,
        ColorType::RGBA(_) => 4,
        andere => return Err(format!("die Farbart {andere:?} kennt die Sternenwarte nicht")),
    };
    let werte: Vec<f32> = match leser.read_image().map_err(|e| e.to_string())? {
        DecodingResult::F32(w) => w,
        DecodingResult::F64(w) => w.into_iter().map(|w| w as f32).collect(),
        DecodingResult::U16(w) => w.into_iter().map(f32::from).collect(),
        DecodingResult::U8(w) => w.into_iter().map(linear).collect(),
        _ => return Err("das Zahlenformat kennt die Sternenwarte nicht".into()),
    };
    if werte.len() != b as usize * h as usize * je_pixel {
        return Err("die Farben liegen in getrennten Ebenen".into());
    }
    Ok(getrennt(b as usize, h as usize, je_pixel, &werte))
}

pub fn uebliches(pfad: &Path) -> Ergebnis<FloatBild> {
    let mut leser =
        image::ImageReader::open(pfad).and_then(|l| l.with_guessed_format()).map_err(|e| Fehler::lesen(pfad, e))?;
    leser.no_limits();
    let bild = leser.decode().map_err(|e| Fehler::lesen(pfad, e))?;
    let (b, h) = (bild.width() as usize, bild.height() as usize);
    let werte: Vec<f32> = if bild.color().bytes_per_pixel() / bild.color().channel_count() > 1 {
        bild.into_rgb16().into_raw().into_par_iter().map(|w| entzerrt(w as f32 / 65535.0)).collect()
    } else {
        let tafel: Vec<f32> = (0..=255u8).map(linear).collect();
        bild.into_rgb8().into_raw().into_par_iter().map(|w| tafel[w as usize]).collect()
    };
    Ok(getrennt(b, h, 3, &werte))
}

/// Aus Pixeln mit nebeneinanderliegenden Farben werden getrennte Kanäle; Deckkraft entfällt.
fn getrennt(b: usize, h: usize, je_pixel: usize, werte: &[f32]) -> FloatBild {
    let kanaele = if je_pixel == 1 { 1 } else { 3 };
    let daten =
        (0..kanaele * b * h).into_par_iter().map(|i| werte[i % (b * h) * je_pixel + i / (b * h)]).collect::<Vec<_>>();
    FloatBild::neu(b, h, kanaele, daten)
}

fn linear(w: u8) -> f32 {
    entzerrt(w as f32 / 255.0)
}

fn entzerrt(w: f32) -> f32 {
    if w <= 0.04045 {
        w / 12.92
    } else {
        ((w + 0.055) / 1.055).powf(2.4)
    }
}
