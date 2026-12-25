//! Artikel holen und sammeln. Wer einen Artikel öffnet, wartet nicht; beim Sammeln vieler liegt zwischen zwei Artikeln
//! eine Pause, um die Wikipedia zu schonen.

use crate::ablage::Ablage;
use crate::netz;
use crate::vertrag::{Artikelstand, Sammelbericht};
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};
use sternenwarte_kern::himmel::katalog::Katalog;
use sternenwarte_kern::wiki::{quelle, FRISCH_TAGE};
use sternenwarte_kern::Steuerung;

const PAUSE: Duration = Duration::from_secs(5);
/// Je Kategorie höchstens so viele Titel für die Liste
const JE_KATEGORIE: usize = 300;

#[derive(serde::Deserialize)]
struct Grundstock {
    titel: Vec<String>,
    kategorien: Vec<String>,
}

fn grundstock() -> Grundstock {
    serde_json::from_str(include_str!("../../../kern/daten/wissen.json")).expect("wissen.json ist lesbar")
}

#[derive(Default)]
pub struct Wissen {
    /// Wann zuletzt ein Artikel geholt wurde
    zuletzt: Mutex<Option<Instant>>,
}

impl Wissen {
    pub fn stand(&self, ablage: &Ablage, schluessel: &str) -> Artikelstand {
        let ordner = ablage.wissensordner();
        let artikel = ordner.lesen(schluessel);
        let alt = artikel.as_ref().is_some_and(|a| netz::jetzt() - a.geholt > FRISCH_TAGE * 86_400_000.0);
        Artikelstand { alt, bilder: ordner.bilder(schluessel), artikel }
    }

    /// Holt einen Artikel neu. Klappt es nicht, bleibt die gespeicherte Fassung.
    pub fn holen(&self, ablage: &Ablage, schluessel: &str) -> Result<(), String> {
        self.holen_mit(ablage, schluessel, &Steuerung::still())
    }

    fn holen_mit(&self, ablage: &Ablage, schluessel: &str, steuerung: &Steuerung) -> Result<(), String> {
        *self.zuletzt.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        let verweise = ablage.einstellungen().verweise;
        let titel = verweise.get(schluessel).map_or(schluessel, String::as_str);
        let neu = quelle::artikel(titel, &|a: &str| netz::laden_mit(a, steuerung)).map_err(|e| e.to_string());
        // Wer mittendrin abbricht, bekommt keinen halben Artikel
        steuerung.pruefen().map_err(|e| e.to_string())?;
        let neu = neu?;
        ablage.wissensordner().ablegen(schluessel, &neu, netz::jetzt()).map_err(|e| e.to_string())
    }

    fn warten(&self, steuerung: &Steuerung) -> Result<(), String> {
        let zuletzt = *self.zuletzt.lock().unwrap_or_else(PoisonError::into_inner);
        zuletzt.map_or(Ok(()), |z| netz::pausieren(z + PAUSE, steuerung))
    }

    /// Lädt die Artikel zum Katalog, je Art höchstens so viele wie gewünscht. Frische werden übersprungen.
    pub fn sammeln(
        &self,
        ablage: &Ablage,
        je_art: Option<u32>,
        steuerung: &Steuerung,
    ) -> Result<Sammelbericht, String> {
        let mut je: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for o in &Katalog::eingebaut().objekte {
            let liste = je.entry(&o.art).or_default();
            if let Some(a) = o.artikel.as_deref().filter(|a| !liste.contains(a)) {
                if je_art.is_none_or(|n| liste.len() < n as usize) {
                    liste.push(a);
                }
            }
        }
        let alle: Vec<&str> = je.into_values().flatten().collect();
        let mut bericht = Sammelbericht { geladen: 0, schon_da: 0, fehler: 0, verlauf: Vec::new(), abgebrochen: false };
        for (i, titel) in alle.iter().enumerate() {
            let was = format!("{titel}, {} von {}", i + 1, alle.len());
            // Auch wer abbricht, soll sehen, was schon geschehen ist
            if steuerung.weiter(&was, i as f64 / alle.len() as f64).is_err() {
                bericht.abgebrochen = true;
                break;
            }
            let stand = self.stand(ablage, titel);
            if stand.artikel.is_some() && !stand.alt {
                bericht.schon_da += 1;
                bericht.verlauf.push((titel.to_string(), "schon da".into()));
                continue;
            }
            if self.warten(steuerung).is_err() {
                bericht.abgebrochen = true;
                break;
            }
            let ergebnis = match self.holen_mit(ablage, titel, steuerung) {
                Ok(()) => {
                    bericht.geladen += 1;
                    "geladen".into()
                }
                Err(_) if steuerung.pruefen().is_err() => {
                    bericht.abgebrochen = true;
                    break;
                }
                Err(e) => {
                    bericht.fehler += 1;
                    e
                }
            };
            bericht.verlauf.push((titel.to_string(), ergebnis));
        }
        Ok(bericht)
    }

    /// Titel für die Liste: der Grundstock und alles, was dazugekommen ist
    pub fn titel(&self, ablage: &Ablage) -> Vec<String> {
        let gemerkt = ablage.titel();
        if gemerkt.is_empty() {
            return sortiert(grundstock().titel);
        }
        sortiert(gemerkt)
    }

    pub fn titel_nachladen(&self, ablage: &Ablage, steuerung: &Steuerung) -> Result<Vec<String>, String> {
        let kategorien = grundstock().kategorien;
        let mut alle = self.titel(ablage);
        for (i, k) in kategorien.iter().enumerate() {
            steuerung.weiter(k, i as f64 / kategorien.len() as f64).map_err(|e| e.to_string())?;
            let titel = quelle::kategorie(k, JE_KATEGORIE, &|a: &str| netz::laden_mit(a, steuerung));
            steuerung.pruefen().map_err(|e| e.to_string())?;
            alle.extend(titel.map_err(|e| e.to_string())?);
        }
        let alle = sortiert(alle);
        ablage.titel_sichern(&alle)?;
        Ok(alle)
    }
}

/// Nach dem Alphabet, Umlaute bei ihren Grundbuchstaben, ohne Doppel
fn sortiert(mut titel: Vec<String>) -> Vec<String> {
    titel.sort_by_cached_key(|t| (sternenwarte_kern::wiki::ordnername(t), t.clone()));
    titel.dedup();
    titel
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn titel_sind_sortiert_und_einmalig() {
        let t = |l: &[&str]| sortiert(l.iter().map(|t| t.to_string()).collect());
        assert_eq!(t(&["Zirkel", "Äquator", "Mond", "Mond", "Adler"]), ["Adler", "Äquator", "Mond", "Zirkel"]);
        assert!(grundstock().titel.len() > 80 && grundstock().kategorien.len() == 10);
    }
}
