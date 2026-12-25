//! Wissen: Artikel der Wikipedia, als Text mit Bildern in einem Ordner gesammelt. Je Artikel ein Unterordner mit
//! article.md, meta.json und den Bildern; so liegen sie seit der ersten Fassung der Sternenwarte da.

pub mod quelle;
pub mod text;

use crate::ausgabe::datei_ersetzen;
use crate::{Ergebnis, Fehler};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use text::Absatz;
use unicode_normalization::UnicodeNormalization;

/// Sekunden vom 1. Januar 1970 bis zum 1. Januar 2001; ab da zählt die Angabe in meta.json
const SEIT_2001: f64 = 978_307_200.0;
/// So lange gilt ein Artikel als frisch
pub const FRISCH_TAGE: f64 = 30.0;
/// Vorsilbe selbst gewählter Bilder; sie überstehen jedes Auffrischen
const EIGENES: &str = "manuell.";

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
#[derive(Default)]
struct Kopfdaten {
    markdown: String,
    requested_title: String,
    title: String,
    fetched_at: f64,
    #[serde(rename = "sourceURL")]
    source_url: String,
    image_files: Vec<String>,
}

/// Artikel, wie er gerade aus dem Netz kam
pub struct Neuer {
    pub titel: String,
    pub markdown: String,
    pub adresse: String,
    pub bilder: Vec<(String, Vec<u8>)>,
    /// Manche Bilder kamen gerade nicht
    pub unvollstaendig: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Artikel {
    /// Unter diesem Titel ist er abgelegt
    pub schluessel: String,
    pub titel: String,
    pub adresse: String,
    /// Millisekunden seit 1970
    pub geholt: f64,
    pub absaetze: Vec<Absatz>,
    /// Alle Bilder im Ordner, selbst gewählte eingeschlossen
    pub bilder: Vec<PathBuf>,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Eintrag {
    pub schluessel: String,
    pub titel: String,
    pub geholt: f64,
    pub bilder: u32,
    #[cfg_attr(feature = "vertrag", ts(type = "number"))]
    pub bytes: u64,
    pub ordner: PathBuf,
}

/// Ordnername zu einem Titel
pub fn ordnername(titel: &str) -> String {
    let glatt: String = titel
        .nfd()
        .filter(|z| !unicode_normalization::char::is_combining_mark(*z))
        .collect::<String>()
        .to_lowercase()
        .chars()
        .map(|z| if z.is_alphanumeric() { z } else { '_' })
        .collect();
    let kurz: String = glatt.trim_matches('_').chars().take(80).collect();
    if kurz.is_empty() {
        "artikel".into()
    } else {
        kurz
    }
}

pub struct Wissensordner {
    wurzel: PathBuf,
}

impl Wissensordner {
    pub fn neu(wurzel: PathBuf) -> Self {
        Self { wurzel }
    }

    pub fn ordner(&self, schluessel: &str) -> PathBuf {
        self.wurzel.join(ordnername(schluessel))
    }

    fn kopfdaten(ordner: &Path) -> Option<Kopfdaten> {
        serde_json::from_str(&std::fs::read_to_string(ordner.join("meta.json")).ok()?).ok()
    }

    pub fn lesen(&self, schluessel: &str) -> Option<Artikel> {
        let ordner = self.ordner(schluessel);
        let kopf = Self::kopfdaten(&ordner)?;
        let markdown = std::fs::read_to_string(ordner.join("article.md")).unwrap_or(kopf.markdown);
        let mut bilder: Vec<PathBuf> =
            kopf.image_files.iter().map(|b| ordner.join(b)).filter(|b| b.is_file()).collect();
        bilder.extend(eigenes_bild(&ordner));
        Some(Artikel {
            schluessel: schluessel.into(),
            titel: kopf.title,
            adresse: kopf.source_url,
            geholt: (kopf.fetched_at + SEIT_2001) * 1000.0,
            absaetze: text::absaetze(&markdown),
            bilder,
        })
    }

    /// Bilder zu einem Schlüssel, auch wenn es keinen Artikel gibt
    pub fn bilder(&self, schluessel: &str) -> Vec<PathBuf> {
        self.lesen(schluessel)
            .map_or_else(|| eigenes_bild(&self.ordner(schluessel)).into_iter().collect(), |a| a.bilder)
    }

    /// Legt einen Artikel ab. Bilder der vorigen Fassung weichen, ein selbst gewähltes bleibt. Fehlen beim Auffrischen
    /// gerade Bilder, bleibt die vorige Fassung stehen; ein anderer Artikel ersetzt sie immer.
    pub fn ablegen(&self, schluessel: &str, neu: &Neuer, jetzt: f64) -> Ergebnis<()> {
        let ordner = self.ordner(schluessel);
        std::fs::create_dir_all(&ordner).map_err(|e| Fehler::schreiben(&ordner, e))?;
        let (bisher, vorige) = Self::kopfdaten(&ordner).map(|k| (k.title, k.image_files)).unwrap_or_default();
        if neu.unvollstaendig && bisher == neu.titel && vorige.len() > neu.bilder.len() {
            return Err(Fehler::inhalt("Die Wikipedia gibt die Bilder gerade nicht heraus"));
        }
        let schreiben = |name: &str, inhalt: &[u8]| {
            datei_ersetzen(&ordner.join(name), |d| d.write_all(inhalt).map_err(|e| e.to_string()))
        };
        for (name, inhalt) in &neu.bilder {
            schreiben(name, inhalt)?;
        }
        schreiben("article.md", neu.markdown.as_bytes())?;
        let kopf = Kopfdaten {
            markdown: String::new(),
            requested_title: schluessel.into(),
            title: neu.titel.clone(),
            fetched_at: jetzt / 1000.0 - SEIT_2001,
            source_url: neu.adresse.clone(),
            image_files: neu.bilder.iter().map(|b| b.0.clone()).collect(),
        };
        let json = serde_json::to_string_pretty(&kopf).map_err(|e| Fehler::inhalt(e.to_string()))?;
        schreiben("meta.json", json.as_bytes())?;
        for alt in vorige.iter().filter(|v| !kopf.image_files.contains(v) && !v.starts_with(EIGENES)) {
            // Nur der reine Dateiname, damit eine verdorbene Angabe nie aus dem Ordner hinausführt
            if let Some(name) = Path::new(alt).file_name() {
                let _ = std::fs::remove_file(ordner.join(name));
            }
        }
        Ok(())
    }

    /// Legt ein selbst gewähltes Bild ab; ein früheres eigenes weicht.
    pub fn eigenes_ablegen(&self, schluessel: &str, bild: &[u8]) -> Ergebnis<PathBuf> {
        let endung = bildart(bild).ok_or_else(|| Fehler::inhalt("Unter dieser Adresse liegt kein Bild"))?;
        let ordner = self.ordner(schluessel);
        std::fs::create_dir_all(&ordner).map_err(|e| Fehler::schreiben(&ordner, e))?;
        let ziel = ordner.join(format!("{EIGENES}{endung}"));
        let frueher = eigenes_bild(&ordner);
        datei_ersetzen(&ziel, |d| d.write_all(bild).map_err(|e| e.to_string()))?;
        if let Some(alt) = frueher.filter(|a| *a != ziel) {
            let _ = std::fs::remove_file(alt);
        }
        Ok(ziel)
    }

    /// Alles Gespeicherte, nach Titel sortiert
    pub fn alle(&self) -> Vec<Eintrag> {
        let mut alle: Vec<Eintrag> = crate::ordner::unterordner(&self.wurzel)
            .into_iter()
            .filter_map(|ordner| {
                let kopf = Self::kopfdaten(&ordner)?;
                let groessen = std::fs::read_dir(&ordner).ok()?.flatten().filter_map(|d| d.metadata().ok());
                Some(Eintrag {
                    schluessel: kopf.requested_title,
                    titel: kopf.title,
                    geholt: (kopf.fetched_at + SEIT_2001) * 1000.0,
                    bilder: kopf.image_files.len() as u32 + eigenes_bild(&ordner).is_some() as u32,
                    bytes: groessen.map(|m| m.len()).sum(),
                    ordner,
                })
            })
            .collect();
        alle.sort_by_key(|e| ordnername(&e.titel));
        alle
    }
}

fn eigenes_bild(ordner: &Path) -> Option<PathBuf> {
    let mut alle = std::fs::read_dir(ordner).ok()?.flatten().map(|d| d.path());
    alle.find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(EIGENES)))
}

/// Endung nach dem Inhalt, nicht nach dem Namen; `None`, wenn es kein Bild ist
pub fn bildart(inhalt: &[u8]) -> Option<&'static str> {
    let anfang = String::from_utf8_lossy(&inhalt[..inhalt.len().min(512)]).to_lowercase();
    match inhalt {
        [0xff, 0xd8, 0xff, ..] => Some("jpg"),
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        [b'I', b'I', 42, 0, ..] | [b'M', b'M', 0, 42, ..] => Some("tif"),
        _ if anfang.contains("<svg") => Some("svg"),
        _ => None,
    }
}

#[cfg(test)]
mod pruefung {
    use super::*;

    fn neuer(bilder: &[&str]) -> Neuer {
        Neuer {
            titel: "Wega".into(),
            markdown: "# Wega\n\nHeller Stern.\n".into(),
            adresse: "https://de.wikipedia.org/wiki/Wega".into(),
            bilder: bilder.iter().map(|b| (b.to_string(), b"bild".to_vec())).collect(),
            unvollstaendig: false,
        }
    }

    #[test]
    fn ordnernamen_wie_seit_jeher() {
        assert_eq!(ordnername("13 Monocerotis"), "13_monocerotis");
        assert_eq!(ordnername("Bodes Galaxie"), "bodes_galaxie");
        assert_eq!(ordnername("Merkur (Planet)"), "merkur__planet");
        assert_eq!(ordnername("Weißer Zwerg"), "weißer_zwerg");
        assert_eq!(ordnername("Kuipergürtel"), "kuipergurtel");
        assert_eq!(ordnername("../.."), "artikel");
    }

    #[test]
    fn auffrischen_behaelt_das_eigene_bild() {
        let wo = tempfile::tempdir().unwrap();
        let w = Wissensordner::neu(wo.path().into());
        w.ablegen("Wega", &neuer(&["bild1.jpg", "bild2.jpg"]), 1.8e12).unwrap();
        w.eigenes_ablegen("Wega", b"\x89PNG....").unwrap();
        w.ablegen("Wega", &neuer(&["bild1.png"]), 1.9e12).unwrap();
        let a = w.lesen("Wega").unwrap();
        let namen: Vec<_> = a.bilder.iter().map(|b| b.file_name().unwrap().to_str().unwrap()).collect();
        assert_eq!(namen, ["bild1.png", "manuell.png"]);
        assert!((a.geholt - 1.9e12).abs() < 1.0);
        assert_eq!(std::fs::read_dir(w.ordner("Wega")).unwrap().count(), 4, "alte Bilder sind weg");
        w.eigenes_ablegen("Wega", b"<?xml?><svg xmlns=''/>").unwrap();
        assert_eq!(w.lesen("Wega").unwrap().bilder.len(), 2, "nur ein eigenes Bild");
    }

    #[test]
    fn nur_bilder_werden_bilder() {
        let wo = tempfile::tempdir().unwrap();
        let w = Wissensordner::neu(wo.path().into());
        assert!(w.eigenes_ablegen("X", b"<html>Nicht gefunden</html>").is_err());
        assert_eq!(w.bilder("X").len(), 0);
        w.eigenes_ablegen("X", b"GIF89a").unwrap();
        assert_eq!(w.bilder("X").len(), 1, "auch ohne Artikel");
    }

    #[test]
    fn liste() {
        let wo = tempfile::tempdir().unwrap();
        let w = Wissensordner::neu(wo.path().into());
        w.ablegen("Wega", &neuer(&["bild1.jpg"]), 1.8e12).unwrap();
        assert_eq!(w.alle().iter().map(|e| (e.titel.as_str(), e.bilder)).collect::<Vec<_>>(), [("Wega", 1)]);
    }

    #[test]
    fn fehlende_bilder_verdraengen_nie_gespeicherte() {
        let wo = tempfile::tempdir().unwrap();
        let w = Wissensordner::neu(wo.path().into());
        w.ablegen("Wega", &neuer(&["bild1.tif", "bild2.jpg"]), 0.0).unwrap();
        let halb = Neuer { unvollstaendig: true, ..neuer(&["bild1.jpg"]) };
        assert!(w.ablegen("Wega", &halb, 1.0).is_err());
        assert_eq!(w.bilder("Wega").len(), 2);
        assert!(w.ordner("Wega").join("bild1.tif").is_file());
        let anderer = Neuer { titel: "Dunkelwolke".into(), unvollstaendig: true, ..neuer(&["bild1.jpg"]) };
        assert!(w.ablegen("Wega", &anderer, 1.0).is_ok(), "bewusst zugeordnet");
        assert_eq!(w.lesen("Wega").unwrap().titel, "Dunkelwolke");
        assert!(w.ablegen("Neu", &halb, 1.0).is_ok(), "ohne Vorgänger ist wenig besser als nichts");
    }
}
