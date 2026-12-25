//! Kalibrierbilder: das Dunkelbild nimmt Grundsignal und heiße Pixel heraus, das Flatbild gleicht den Lichtabfall zum
//! Rand und Staubschatten aus.

use crate::ordner::Aufnahme;
use crate::{lesen, Ergebnis, FloatBild};
use rayon::prelude::*;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Dunkler als dieser Anteil gilt ein Punkt des Flatbilds als gestört und wird nicht weiter aufgehellt
const UNTERGRENZE: f32 = 0.2;

/// Welche Kalibrierdatei benutzt wurde und was an ihr nicht ganz passt
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Vorlage {
    pub datei: String,
    pub hinweis: Option<String>,
}

#[derive(Default)]
pub struct Kalibrierung {
    abzug: Option<FloatBild>,
    teiler: Option<Vec<f32>>,
    pub dunkel: Option<Vorlage>,
    pub flat: Option<Vorlage>,
}

impl Kalibrierung {
    /// Sucht die passenden Vorlagen neben der Aufnahme und bringt sie auf die Größe der Einzelbilder.
    pub fn suchen(aufnahme: &Aufnahme, masse: (usize, usize), dunkel: bool, flat: bool) -> Self {
        let Some(wurzel) = aufnahme.ordner.parent().map(|o| o.join("CALI_FRAME")) else { return Self::default() };
        let kamera = if aufnahme.weitwinkel() { "cam_1" } else { "cam_0" };
        let dateien = |art: &str| fits_in(&wurzel.join(art).join(kamera));
        let mut k = Self::default();

        if dunkel {
            if let Some((pfad, hinweis)) = dunkelbild(&dateien("dark"), aufnahme) {
                if let Some(bild) = laden(&pfad, masse) {
                    k.abzug = Some(bild);
                    k.dunkel = Some(Vorlage { datei: dateiname(&pfad), hinweis });
                }
            }
        }
        let bias = || dateien("bias").first().cloned();
        if flat {
            let filter = match aufnahme.filter.to_lowercase().as_str() {
                "vis" => "ir_0",
                "astro" => "ir_1",
                _ => "ir_2",
            };
            let vorhanden = dateien("flat");
            let passend = vorhanden.iter().find(|p| dateiname(p).contains(filter));
            if let Some(pfad) = passend.or(vorhanden.first()) {
                if let (Some(bild), grund) = (laden(pfad, masse), bias().and_then(|p| laden(&p, masse))) {
                    k.teiler = Some(teiler(&bild, grund.as_ref()));
                    let fremd = passend.is_none() && dateiname(pfad).contains("ir_");
                    let hinweis = fremd.then(|| "für einen anderen Filter".to_string());
                    k.flat = Some(Vorlage { datei: dateiname(pfad), hinweis });
                }
            }
        }
        // Teilen durch das Flat stimmt nur ohne Grundsignal. Fehlt ein Dunkelbild, nimmt es wenigstens der Bias heraus.
        if k.abzug.is_none() && (dunkel || flat) {
            if let Some(pfad) = bias() {
                k.abzug = laden(&pfad, masse);
                if dunkel && k.abzug.is_some() {
                    let hinweis = Some("Kein Dunkelbild mit dieser Belichtung, nur das Grundsignal".to_string());
                    k.dunkel = Some(Vorlage { datei: dateiname(&pfad), hinweis });
                }
            }
        }
        k
    }

    /// Liest ein Einzelbild, kalibriert es und macht es farbig. Werte unter null bleiben: Abgeschnitten verfälschten sie
    /// den Mittelwert des dunklen Himmels.
    pub fn einzelbild(&self, pfad: &Path) -> Ergebnis<FloatBild> {
        let mut bild = lesen::fits::lesen(pfad)?;
        if let Some(abzug) = self.abzug.as_ref().filter(|a| a.daten.len() == bild.daten.len()) {
            bild.daten.par_iter_mut().zip(&abzug.daten).for_each(|(w, a)| *w -= a);
        }
        if let Some(teiler) = self.teiler.as_ref().filter(|t| t.len() == bild.daten.len()) {
            bild.daten.par_iter_mut().zip(teiler).for_each(|(w, t)| *w /= t);
        }
        Ok(bild.farbig())
    }
}

fn dateiname(pfad: &Path) -> String {
    pfad.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

fn fits_in(ordner: &Path) -> Vec<PathBuf> {
    let mut alle: Vec<PathBuf> = std::fs::read_dir(ordner)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("fits")) && !dateiname(p).starts_with('.'))
        .collect();
    alle.sort();
    alle
}

/// Kleinere Einzelbilder sind ein Ausschnitt aus der Mitte des Sensors; die Vorlage wird ebenso zugeschnitten.
fn laden(pfad: &Path, (b, h): (usize, usize)) -> Option<FloatBild> {
    let bild = lesen::fits::lesen(pfad).ok().filter(|v| v.kanaele == 1)?;
    if (bild.breite, bild.hoehe) == (b, h) {
        return Some(bild);
    }
    bild.mitte(b, h)
}

/// Zahl hinter einer Angabe im Dateinamen, etwa 15 zu "exp_" in "dark_exp_15.000000_gain_60_bin_1_27C_stack_3.fits"
fn angabe(name: &str, vor: &str) -> Option<f64> {
    name.split(vor).nth(1)?.split('_').next()?.trim_end_matches(".fits").parse().ok()
}

/// Gleiche Belichtung ist Bedingung; danach zählt die Verstärkung, dann die Temperatur.
fn dunkelbild(dateien: &[PathBuf], aufnahme: &Aufnahme) -> Option<(PathBuf, Option<String>)> {
    let zeit = aufnahme.sekunden?;
    let temperatur =
        |name: &str| -> Option<f64> { name.split('_').find_map(|t| t.strip_suffix('C').and_then(|z| z.parse().ok())) };
    let abstand = |p: &PathBuf| {
        let name = dateiname(p);
        let gain = angabe(&name, "gain_").map_or(1e6, |g| (g - aufnahme.gain as f64).abs());
        let warm = temperatur(&name).zip(aufnahme.temperatur).map_or(1e3, |(d, a)| (d - a as f64).abs());
        (gain, warm)
    };
    let pfad = dateien
        .iter()
        .filter(|p| angabe(&dateiname(p), "exp_").is_some_and(|e| (e - zeit).abs() <= zeit * 0.01))
        .min_by(|a, b| abstand(a).partial_cmp(&abstand(b)).unwrap_or(std::cmp::Ordering::Equal))?;
    let gain = angabe(&dateiname(pfad), "gain_").filter(|g| *g != aufnahme.gain as f64);
    Some((pfad.clone(), gain.map(|g| format!("mit Gain {g} statt {} aufgenommen", aufnahme.gain))))
}

/// Teiler je Pixel, im Mittel 1. Jede Farbe des Sensormusters wird für sich gemittelt, damit die Farbe der Lichtquelle
/// des Flatbilds nicht in die Aufnahme gerät.
fn teiler(flat: &FloatBild, bias: Option<&FloatBild>) -> Vec<f32> {
    let mut werte = flat.daten.clone();
    if let Some(b) = bias.filter(|b| b.daten.len() == werte.len()) {
        werte.par_iter_mut().zip(&b.daten).for_each(|(w, b)| *w -= b);
    }
    let platz = |i: usize| (i / flat.breite % 2) * 2 + i % flat.breite % 2;
    let (mut summe, mut anzahl) = ([0f64; 4], [0f64; 4]);
    for (i, &w) in werte.iter().enumerate().filter(|(_, w)| **w > 0.0) {
        summe[platz(i)] += w as f64;
        anzahl[platz(i)] += 1.0;
    }
    let mittel: [f32; 4] = std::array::from_fn(|p| (summe[p] / anzahl[p].max(1.0)) as f32);
    werte.par_iter_mut().enumerate().for_each(|(i, w)| {
        let m = mittel[platz(i)];
        *w = if m > 0.0 { (*w / m).max(UNTERGRENZE) } else { 1.0 };
    });
    werte
}

#[cfg(test)]
mod pruefung {
    use super::*;

    fn aufnahme(zeit: f64, gain: i64) -> Aufnahme {
        Aufnahme { sekunden: Some(zeit), gain, temperatur: Some(28), ..Aufnahme::leer(Path::new("/x/A")) }
    }

    #[test]
    fn waehlt_nach_belichtung_dann_gain_dann_temperatur() {
        let namen = [
            "dark_exp_15.000000_gain_60_bin_1_12C_stack_3.fits",
            "dark_exp_15.000000_gain_60_bin_1_27C_stack_3.fits",
            "dark_exp_15.000000_gain_120_bin_1_27C_stack_3.fits",
            "dark_exp_30.000000_gain_60_bin_1_28C_stack_1.fits",
        ]
        .map(PathBuf::from);
        let wahl = |z, g| dunkelbild(&namen, &aufnahme(z, g)).map(|(p, h)| (dateiname(&p), h));
        assert_eq!(wahl(15.0, 60), Some((dateiname(&namen[1]), None)));
        assert_eq!(wahl(15.0, 120).unwrap().0, dateiname(&namen[2]));
        assert!(wahl(30.0, 120).unwrap().1.unwrap().contains("Gain 60 statt 120"));
        assert_eq!(wahl(0.0025, 0), None);
    }

    #[test]
    fn farbiges_flatlicht_faerbt_nicht() {
        let werte = (0..16).map(|i| if i % 2 == 0 { 200.0 } else { 50.0 }).collect();
        let t = teiler(&FloatBild::neu(4, 4, 1, werte), None);
        assert!(t.iter().all(|w| (w - 1.0).abs() < 1e-6), "{t:?}");
    }
}
