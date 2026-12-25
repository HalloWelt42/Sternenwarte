//! Was Hülle und Oberfläche austauschen. Daraus und aus den Typen des Kerns entstehen die in oberflaeche/src/vertrag
//! (`cargo test --features vertrag`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use sternenwarte_kern::ausgabe::Ausrichtung;
use sternenwarte_kern::entwickeln::Stil;
use sternenwarte_kern::himmel::katalog::{Objekt, Sternbild};
use sternenwarte_kern::himmel::optik::{Instrument, Objektfilter};
use sternenwarte_kern::himmel::Ort;
use sternenwarte_kern::ordner::Aufnahme;
use sternenwarte_kern::panorama::Panorama;
use sternenwarte_kern::stapeln::Beleg;
use sternenwarte_kern::wiki::Artikel;
use ts_rs::TS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum Modus {
    #[default]
    System,
    Hell,
    Dunkel,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum Kartenart {
    #[default]
    Kuppel,
    Panorama,
    Himmel,
}

/// Alles, was die App sich merkt
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase", default)]
pub struct Einstellungen {
    pub arbeitsordner: Option<PathBuf>,
    /// Woher importiert wird
    pub quelle: Option<PathBuf>,
    pub modus: Modus,
    /// Alles in Rot, damit die Augen im Dunkeln bleiben
    pub rotlicht: bool,
    /// Schriftstufe, -1 bis 2
    pub schrift: i8,
    pub seitenleiste: bool,
    /// Breiter Steckbrief, um den Artikel darin zu lesen
    pub lesespalte: bool,
    pub ort: Ort,
    pub instrument: Instrument,
    pub filter: Objektfilter,
    pub nur_sichtbare: bool,
    pub karte: Kartenart,
    pub sterne: bool,
    pub sternbilder: bool,
    pub gitter: bool,
    /// Eigene Aufnahmen an ihrer Stelle in der Karte
    pub aufnahmen: bool,
    /// Je Aufnahme oder Panorama
    pub ausrichtungen: BTreeMap<String, Ausrichtung>,
    /// Gewähltes Bild je Artikel, als Dateiname
    pub bilder: BTreeMap<String, String>,
    /// Abweichender Titel in der Wikipedia je Artikel
    pub verweise: BTreeMap<String, String>,
    /// Eigene Notiz je Objekt
    pub notizen: BTreeMap<String, String>,
}

impl Default for Einstellungen {
    fn default() -> Self {
        let instrument = Instrument::vorgaben().remove(0);
        Self {
            arbeitsordner: None,
            quelle: None,
            modus: Modus::default(),
            rotlicht: false,
            schrift: 0,
            seitenleiste: true,
            lesespalte: false,
            ort: Ort { breite: 52.52, laenge: 13.41 },
            filter: Objektfilter::passend(&instrument),
            instrument,
            nur_sichtbare: true,
            karte: Kartenart::default(),
            sterne: true,
            sternbilder: true,
            gitter: true,
            aufnahmen: true,
            ausrichtungen: BTreeMap::new(),
            bilder: BTreeMap::new(),
            verweise: BTreeMap::new(),
            notizen: BTreeMap::new(),
        }
    }
}

/// Was die Oberfläche beim Start bekommt
#[derive(Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct Anfang {
    pub version: String,
    pub einstellungen: Einstellungen,
    pub instrumente: Vec<Instrument>,
    pub stile: Vec<Stil>,
    pub objekte: Vec<Objekt>,
    pub sternbilder: Vec<Sternbild>,
    /// Nummer und Name der hellsten Sterne
    pub sternnamen: Vec<(u32, String)>,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Aufnahmezeile {
    pub aufnahme: Aufnahme,
    pub name: String,
    pub objekt: Option<Objekt>,
    /// Mond und Planeten werden anders gestapelt und entwickelt
    pub nah: bool,
}

/// Inhalt des Arbeitsordners
#[derive(Serialize, TS)]
#[ts(export)]
pub struct Bestand {
    pub aufnahmen: Vec<Aufnahmezeile>,
    pub panoramen: Vec<Panorama>,
    /// Weshalb nichts da ist
    pub leer: Option<String>,
}

#[derive(Clone, Serialize, TS)]
#[ts(export)]
pub struct Bildstand {
    pub breite: usize,
    pub hoehe: usize,
    pub farbig: bool,
    pub datei: String,
    /// Nur bei eigenen Stapeln
    pub beleg: Option<Beleg>,
}

#[derive(Clone, Serialize, TS)]
#[ts(export)]
pub struct Fortschritt {
    pub was: String,
    pub anteil: f64,
}

#[derive(Clone, Copy, Debug, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum Ordnerart {
    Arbeitsordner,
    Quelle,
}

/// Vorgänge, die sich abbrechen lassen; von jedem läuft höchstens einer
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub enum Vorgang {
    Import,
    Stapeln,
    Sammeln,
    Titel,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct Wetter {
    /// Bedeckung in Prozent; fehlt manchmal bei der nächsten Station
    pub wolken: Option<f64>,
    pub temperatur: Option<f64>,
    /// Bedeckung je volle Stunde, gemessen und vorhergesagt, als Zeitpunkt und Prozent
    pub stunden: Vec<(f64, f64)>,
    pub geholt: f64,
}

#[derive(Serialize, TS)]
#[ts(export)]
pub struct Artikelstand {
    pub artikel: Option<Artikel>,
    /// Ist er älter als 30 Tage, frischt die Oberfläche ihn auf
    pub alt: bool,
    /// Bilder im Ordner, auch ohne Artikel
    pub bilder: Vec<PathBuf>,
}

#[derive(Serialize, TS)]
#[ts(export)]
#[serde(rename_all = "camelCase")]
pub struct Sammelbericht {
    pub geladen: u32,
    pub schon_da: u32,
    pub fehler: u32,
    /// Je Artikel, was aus ihm wurde
    pub verlauf: Vec<(String, String)>,
    pub abgebrochen: bool,
}
