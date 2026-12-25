//! Aufnahmen auf der Platte finden. Gelesen wird nur; an den Originalen ändert die Sternenwarte nie etwas.

pub mod import;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Ordner einer Aufnahme fangen so an
const VORSILBE: &str = "DWARF_RAW_";
/// Tiefer liegt nie etwas; eine ganze Platte zu durchsuchen dauerte ewig
const TIEFE: usize = 4;

/// Eine Aufnahme: ein Ordner mit Einzelbildern und dem Stapel, den das Teleskop daraus gerechnet hat
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Aufnahme {
    /// Name des Ordners, zugleich die feste Kennung
    pub kennung: String,
    pub ordner: PathBuf,
    /// Bezeichnung des Ziels, wie das Teleskop sie schreibt; leer ohne Ziel
    pub ziel: String,
    /// "TELE" oder "WIDE"
    pub kamera: String,
    pub bilder: u32,
    /// Belichtung in der Schreibweise des Teleskops, etwa "15" oder "1/400"
    pub belichtung: String,
    pub sekunden: Option<f64>,
    #[cfg_attr(feature = "vertrag", ts(type = "number"))]
    pub gain: i64,
    pub filter: String,
    #[cfg_attr(feature = "vertrag", ts(type = "number | null"))]
    pub temperatur: Option<i64>,
    /// Beginn, etwa "2026-08-17 01:16"
    pub beginn: String,
    /// Ziel laut Teleskop in Grad
    pub ra: Option<f64>,
    pub dec: Option<f64>,
    pub format: String,
    pub binning: String,
    /// Bilder, die das Teleskop selbst gestapelt hat, und die geplanten
    pub gestapelt: Option<u32>,
    pub geplant: Option<u32>,
    /// Der Stapel des Teleskops
    pub stapel: Option<PathBuf>,
    pub vorschau: Option<PathBuf>,
}

/// Inhalt der Datei shotsInfo.json. Jede Angabe darf fehlen.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Angaben {
    target: String,
    #[serde(rename = "RA")]
    ra: f64,
    #[serde(rename = "DEC")]
    dec: f64,
    exp: String,
    gain: Option<i64>,
    ir: String,
    binning: String,
    format: String,
    #[serde(rename = "maxTemp")]
    waermste: Option<i64>,
    #[serde(rename = "shotsStacked")]
    gestapelt: Option<u32>,
    #[serde(rename = "shotsToTake")]
    geplant: Option<u32>,
}

impl Aufnahme {
    pub(crate) fn leer(ordner: &Path) -> Self {
        Self {
            kennung: name(ordner),
            ordner: ordner.to_path_buf(),
            ziel: String::new(),
            kamera: "TELE".into(),
            bilder: 0,
            belichtung: String::new(),
            sekunden: None,
            gain: 0,
            filter: String::new(),
            temperatur: None,
            beginn: String::new(),
            ra: None,
            dec: None,
            format: String::new(),
            binning: String::new(),
            gestapelt: None,
            geplant: None,
            stapel: None,
            vorschau: None,
        }
    }

    pub fn lesen(ordner: &Path) -> Option<Self> {
        let dateien = dateien(ordner)?;
        let text = std::fs::read_to_string(ordner.join("shotsInfo.json")).unwrap_or_default();
        let angaben: Angaben = serde_json::from_str(&text).unwrap_or_default();
        let kennung = name(ordner);
        let teile = Namensteile::aus(&kennung);
        let vorhanden = |n: &str| dateien.iter().any(|d| d == n).then(|| ordner.join(n));
        let fits = dateien.iter().find(|d| d.starts_with("stacked-16") && d.to_lowercase().ends_with(".fits"));
        let oder = |a: String, b: &str| if a.is_empty() { b.to_string() } else { a };
        let belichtung = oder(angaben.exp, teile.belichtung);
        let hat_ziel = angaben.ra != 0.0 || angaben.dec != 0.0;
        Some(Self {
            ziel: oder(angaben.target, teile.ziel),
            kamera: teile.kamera.into(),
            bilder: dateien.iter().filter(|d| ist_einzelbild(d)).count() as u32,
            sekunden: sekunden(&belichtung),
            belichtung,
            gain: angaben.gain.or_else(|| teile.gain.parse().ok()).unwrap_or(0),
            filter: angaben.ir,
            temperatur: angaben.waermste,
            beginn: beginn(&kennung).unwrap_or_default(),
            // Die Rektaszension steht dort in Stunden
            ra: hat_ziel.then_some(angaben.ra * 15.0),
            dec: hat_ziel.then_some(angaben.dec),
            format: angaben.format,
            binning: angaben.binning.replace('*', " x "),
            gestapelt: angaben.gestapelt,
            geplant: angaben.geplant,
            stapel: vorhanden("img_stacked_all.tif")
                .or_else(|| fits.map(|d| ordner.join(d)))
                .or_else(|| vorhanden("stacked.jpg")),
            vorschau: vorhanden("stacked_thumbnail.jpg").or_else(|| vorhanden("stacked.jpg")),
            ..Self::leer(ordner)
        })
    }

    pub fn weitwinkel(&self) -> bool {
        self.kamera == "WIDE"
    }

    /// Mond und Planeten: kurz belichtet und hell
    pub fn ist_mond_oder_planet(&self) -> bool {
        const NAMEN: [&str; 10] =
            ["moon", "mond", "sun", "sonne", "jupiter", "saturn", "mars", "venus", "merkur", "mercury"];
        let ziel = self.ziel.to_lowercase();
        NAMEN.iter().any(|n| ziel.contains(n))
    }

    pub fn einzelbilder(&self) -> Vec<PathBuf> {
        let mut alle: Vec<String> =
            dateien(&self.ordner).unwrap_or_default().into_iter().filter(|d| ist_einzelbild(d)).collect();
        alle.sort();
        alle.into_iter().map(|d| self.ordner.join(d)).collect()
    }
}

fn ist_einzelbild(datei: &str) -> bool {
    datei.to_lowercase().ends_with(".fits") && !datei.starts_with("stacked") && !datei.starts_with("failed_")
}

fn name(pfad: &Path) -> String {
    pfad.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// Namen der Dateien in einem Ordner; versteckte bleiben außen vor.
fn dateien(ordner: &Path) -> Option<Vec<String>> {
    let eintraege = std::fs::read_dir(ordner).ok()?;
    Some(
        eintraege
            .flatten()
            .filter(|e| !e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|d| !d.starts_with('.'))
            .collect(),
    )
}

pub(crate) fn unterordner(ordner: &Path) -> Vec<PathBuf> {
    let mut alle: Vec<PathBuf> = std::fs::read_dir(ordner)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| !name(p).starts_with('.') && p.is_dir())
        .collect();
    alle.sort();
    alle
}

/// Was der Name eines Ordners verrät, etwa DWARF_RAW_TELE_M 31_EXP_15_GAIN_60_2026-08-17-01-16-12-632
struct Namensteile<'a> {
    kamera: &'a str,
    ziel: &'a str,
    belichtung: &'a str,
    gain: &'a str,
}

impl<'a> Namensteile<'a> {
    fn aus(kennung: &'a str) -> Self {
        let rest = kennung.strip_prefix(VORSILBE).unwrap_or(kennung);
        let zwischen = |a: &str, b: &str| {
            let (_, danach) = rest.split_once(a)?;
            Some(danach.split_once(b)?.0)
        };
        let kamera = if rest.starts_with("WIDE") { "WIDE" } else { "TELE" };
        // Ohne Ziel folgt die Belichtung gleich auf die Kamera
        let ziel = rest[..rest.find("_EXP_").unwrap_or(0)].strip_prefix(kamera).unwrap_or("").trim_matches('_');
        Self {
            kamera,
            ziel,
            belichtung: zwischen("_EXP_", "_").unwrap_or(""),
            gain: zwischen("_GAIN_", "_").unwrap_or(""),
        }
    }
}

/// "15" oder "1/400" in Sekunden
fn sekunden(text: &str) -> Option<f64> {
    let zahl = |t: &str| t.trim().parse::<f64>().ok().filter(|z| *z > 0.0);
    match text.split_once('/') {
        Some((oben, unten)) => Some(zahl(oben)? / zahl(unten)?),
        None => zahl(text),
    }
}

/// "2026-08-17 01:16" aus dem Ende des Ordnernamens
pub(crate) fn beginn(kennung: &str) -> Option<String> {
    let teile: Vec<&str> = kennung.rsplit('_').next()?.split('-').collect();
    let ziffern = teile.iter().all(|t| !t.is_empty() && t.bytes().all(|z| z.is_ascii_digit()));
    match teile[..] {
        [jahr, monat, tag, stunde, minute, ..] if ziffern && jahr.len() == 4 => {
            Some(format!("{jahr}-{monat}-{tag} {stunde}:{minute}"))
        }
        _ => None,
    }
}

/// Alle Aufnahmen unter einem Ordner, die neueste zuerst
pub fn aufnahmen(wurzel: &Path) -> Vec<Aufnahme> {
    let mut alle = Vec::new();
    let mut offen = vec![(wurzel.to_path_buf(), 0)];
    while let Some((ordner, tiefe)) = offen.pop() {
        if name(&ordner).starts_with(VORSILBE) {
            alle.extend(Aufnahme::lesen(&ordner));
        } else if tiefe < TIEFE && !matches!(name(&ordner).as_str(), "Thumbnail" | "wiki" | "CALI_FRAME") {
            offen.extend(unterordner(&ordner).into_iter().map(|u| (u, tiefe + 1)));
        }
    }
    alle.sort_by(|a, b| b.beginn.cmp(&a.beginn).then_with(|| a.kennung.cmp(&b.kennung)));
    // Dieselbe Aufnahme kann aus früheren Importen doppelt daliegen; gezeigt wird die vollständigere
    alle.sort_by_key(|a| std::cmp::Reverse(a.beginn.clone()));
    let mut einmalig: Vec<Aufnahme> = Vec::new();
    for a in alle {
        match einmalig.iter_mut().find(|e| e.kennung == a.kennung) {
            Some(da) if a.bilder > da.bilder => *da = a,
            Some(_) => {}
            None => einmalig.push(a),
        }
    }
    einmalig
}

/// Warum ein Ordner leer aussieht, in einem Satz
pub fn warum_leer(wurzel: &Path) -> String {
    if !wurzel.is_dir() {
        return format!("Der Ordner {} ist nicht da. Ist der Datenträger angeschlossen?", wurzel.display());
    }
    let himmel = Some(wurzel.join("Astronomy")).filter(|p| p.is_dir()).unwrap_or_else(|| wurzel.to_path_buf());
    let misslungen = unterordner(&himmel.join("Solving_Failed")).len();
    let kalibrierung = himmel.join("CALI_FRAME").is_dir();
    match (misslungen, kalibrierung) {
        (0, false) => "In diesem Ordner liegen keine Aufnahmen des Teleskops.".into(),
        (0, true) => "Hier liegen nur Kalibrierbilder, aber keine Aufnahmen.".into(),
        (n, _) => format!("Keine fertigen Aufnahmen, aber {n} Versuche, bei denen das Teleskop sein Ziel nicht fand."),
    }
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn ordnername_mit_und_ohne_ziel() {
        let mit = Namensteile::aus("DWARF_RAW_TELE_M 31_EXP_15_GAIN_60_2026-08-17-01-16-12-632");
        assert_eq!((mit.kamera, mit.ziel, mit.belichtung, mit.gain), ("TELE", "M 31", "15", "60"));
        let ohne = Namensteile::aus("DWARF_RAW_WIDE_EXP_0.0004_GAIN_0_2026-05-28-20-39-18-294");
        assert_eq!((ohne.kamera, ohne.ziel, ohne.belichtung), ("WIDE", "", "0.0004"));
    }

    #[test]
    fn zeiten() {
        assert_eq!(sekunden("1/400"), Some(0.0025));
        assert_eq!(sekunden("15"), Some(15.0));
        assert_eq!((sekunden(""), sekunden("0"), sekunden("1/0")), (None, None, None));
        assert_eq!(beginn("DWARF_RAW_X_2026-08-17-01-16-12-632").unwrap(), "2026-08-17 01:16");
        assert_eq!(beginn("Irgendwas"), None);
    }

    #[test]
    fn findet_aufnahmen_auch_ohne_angaben_und_nur_einmal() {
        let wo = tempfile::tempdir().unwrap();
        let legen = |pfad: &str| {
            let p = wo.path().join(pfad);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "").unwrap();
        };
        let a = "DWARF_RAW_TELE_M 31_EXP_15_GAIN_60_2026-08-17-01-16-12-632";
        let b = "DWARF_RAW_WIDE_EXP_0.0004_GAIN_0_2026-05-28-20-39-18-294";
        for datei in ["1.fits", "2.fits", "failed_3.fits", "stacked-16_x.fits", ".4.fits"] {
            legen(&format!("Astronomy/{a}/{datei}"));
        }
        legen(&format!("{a}/1.fits"));
        legen(&format!("Astronomy/{b}/1.fits"));
        let alle = aufnahmen(wo.path());
        assert_eq!(alle.iter().map(|x| x.kennung.as_str()).collect::<Vec<_>>(), [a, b], "neueste zuerst");
        assert_eq!((alle[0].bilder, alle[0].ziel.as_str()), (2, "M 31"));
        assert!(alle[0].stapel.as_ref().unwrap().ends_with("stacked-16_x.fits"));
        assert!(alle[1].weitwinkel() && alle[1].ziel.is_empty());
    }

    #[test]
    fn leere_ordner_werden_erklaert() {
        let wo = tempfile::tempdir().unwrap();
        assert!(warum_leer(wo.path()).contains("keine Aufnahmen"));
        std::fs::create_dir_all(wo.path().join("Astronomy/Solving_Failed/DWARF_GOTO_1")).unwrap();
        assert!(warum_leer(wo.path()).contains("1 Versuche"));
        assert!(warum_leer(&wo.path().join("weg")).contains("nicht da"));
    }
}
