//! Geladene Bilder und laufende Vorgänge. Bilder bleiben im Arbeitsspeicher, damit Umschalten und Vergleichen sofort
//! gehen; die am längsten unbenutzten weichen.

use crate::vertrag::{Bildstand, Fortschritt, Vorgang};
use half::f16;
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use sternenwarte_kern::entwickeln::Grundwerte;
use sternenwarte_kern::ordner::Aufnahme;
use sternenwarte_kern::panorama;
use sternenwarte_kern::stapeln::{Beleg, Stapel};
use sternenwarte_kern::{lesen, Ergebnis, FloatBild, Steuerung};
use tauri::ipc::Channel;

/// Ein Bild der größten Kamera braucht rund 100 MB
const BILDER: usize = 6;
/// Größer zeigt es keine Grafikkarte zuverlässig
pub const KANTE: usize = 8192;
/// Kantenlänge der kleinen Fassung für Stilvorschauen
const KLEIN: usize = 320;

/// Woher ein Bild kommt
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quelle {
    /// Stapel des Teleskops
    Geraet(String),
    /// Eigener Stapel
    Stapel(String),
    Panorama(String),
}

impl Quelle {
    /// Aus "geraet/<Kennung>", "stapel/<Kennung>" oder "panorama/<Kennung>"
    pub fn aus(text: &str) -> Option<Self> {
        let (art, kennung) = text.split_once('/')?;
        // Kennungen sind Ordnernamen; alles andere führte aus dem Arbeitsordner hinaus
        if kennung.is_empty() || kennung.contains('/') || kennung.starts_with('.') {
            return None;
        }
        match art {
            "geraet" => Some(Self::Geraet(kennung.into())),
            "stapel" => Some(Self::Stapel(kennung.into())),
            "panorama" => Some(Self::Panorama(kennung.into())),
            _ => None,
        }
    }
}

pub struct Geladen {
    pub bild: FloatBild,
    pub grund: Grundwerte,
    pub klein: FloatBild,
    pub stand: Bildstand,
}

impl Geladen {
    fn neu(bild: FloatBild, datei: String, beleg: Option<Beleg>) -> Self {
        let klein = bild.verkleinert(KLEIN);
        Self {
            grund: Grundwerte::von(&bild),
            klein,
            stand: Bildstand { breite: bild.breite, hoehe: bild.hoehe, farbig: bild.kanaele == 3, datei, beleg },
            bild,
        }
    }

    /// Lineare Werte von 0 bis 1 für die Grafikkarte, je Pixel vier halbe Gleitkommazahlen
    pub fn textur(&self) -> Vec<u8> {
        let (von, bis) = (self.grund.von, self.grund.bis);
        let faktor = if bis > von { 1.0 / (bis - von) } else { 1.0 };
        let n = self.bild.flaeche();
        let mut aus = vec![0u8; n * 8];
        aus.par_chunks_exact_mut(8).with_min_len(1 << 14).enumerate().for_each(|(i, ziel)| {
            for k in 0..3 {
                let wert = self.bild.daten[k.min(self.bild.kanaele - 1) * n + i];
                let wert = f16::from_f32(((wert - von) * faktor).clamp(0.0, 1.0));
                ziel[k * 2..k * 2 + 2].copy_from_slice(&wert.to_le_bytes());
            }
            ziel[6..8].copy_from_slice(&f16::ONE.to_le_bytes());
        });
        aus
    }
}

#[derive(Default)]
pub struct Werkstatt {
    /// Zuletzt benutzte hinten
    bilder: Mutex<Vec<(Quelle, Arc<Geladen>)>>,
    vorgaenge: Mutex<BTreeMap<Vorgang, Arc<AtomicBool>>>,
}

fn sperre<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Werkstatt {
    /// Schon geladenes Bild
    pub fn da(&self, quelle: &Quelle) -> Option<Arc<Geladen>> {
        let mut bilder = sperre(&self.bilder);
        let i = bilder.iter().position(|b| b.0 == *quelle)?;
        let eintrag = bilder.remove(i);
        let bild = eintrag.1.clone();
        bilder.push(eintrag);
        Some(bild)
    }

    fn merken(&self, quelle: Quelle, geladen: Geladen) -> Arc<Geladen> {
        let geladen = Arc::new(geladen);
        let mut bilder = sperre(&self.bilder);
        bilder.retain(|b| b.0 != quelle);
        if bilder.len() >= BILDER {
            // Ein eigener Stapel hat Rechenzeit gekostet und weicht zuletzt
            let i = bilder.iter().position(|b| !matches!(b.0, Quelle::Stapel(_))).unwrap_or(0);
            bilder.remove(i);
        }
        bilder.push((quelle, geladen.clone()));
        geladen
    }

    pub fn laden(&self, quelle: Quelle, arbeitsordner: &Path) -> Ergebnis<Arc<Geladen>> {
        if let Some(da) = self.da(&quelle) {
            return Ok(da);
        }
        let fehlt = || sternenwarte_kern::Fehler::inhalt("Dieses Bild ist nicht mehr da");
        let (bild, datei) = match &quelle {
            Quelle::Geraet(kennung) => {
                let pfad = aufnahme(arbeitsordner, kennung)
                    .ok_or_else(fehlt)?
                    .stapel
                    .ok_or_else(|| sternenwarte_kern::Fehler::inhalt("Das Teleskop hat hier keinen Stapel abgelegt"))?;
                (lesen::bild(&pfad)?, pfad.file_name().unwrap_or_default().to_string_lossy().into_owned())
            }
            Quelle::Panorama(kennung) => {
                let p = panorama::panoramen(arbeitsordner).into_iter().find(|p| p.kennung == *kennung);
                let p = p.ok_or_else(fehlt)?;
                let bild = panorama::zusammensetzen(&p.ordner, Some(KANTE), &Steuerung::still())?;
                (bild, format!("{} Kacheln", p.kacheln))
            }
            Quelle::Stapel(_) => return Err(sternenwarte_kern::Fehler::inhalt("Bitte noch einmal stapeln")),
        };
        Ok(self.merken(quelle, Geladen::neu(bild, datei, None)))
    }

    pub fn stapel_ablegen(&self, kennung: String, stapel: Stapel) -> Bildstand {
        let geladen = Geladen::neu(stapel.bild, "Eigener Stapel".into(), Some(stapel.beleg));
        self.merken(Quelle::Stapel(kennung), geladen).stand.clone()
    }

    /// Führt einen Vorgang mit Meldungen aus. Ein zweiter derselben Art wartet nicht, sondern wird abgelehnt.
    pub fn ausfuehren<T>(
        &self,
        art: Vorgang,
        kanal: &Channel<Fortschritt>,
        tun: impl FnOnce(&Steuerung) -> Result<T, String>,
    ) -> Result<T, String> {
        let halt = Arc::new(AtomicBool::new(false));
        {
            let mut laufend = sperre(&self.vorgaenge);
            if laufend.contains_key(&art) {
                return Err("Das läuft schon".into());
            }
            laufend.insert(art, halt.clone());
        }
        // Räumt auch auf, wenn beim Rechnen etwas zusammenbricht
        struct Aufraeumen<'a>(&'a Werkstatt, Vorgang);
        impl Drop for Aufraeumen<'_> {
            fn drop(&mut self) {
                sperre(&self.0.vorgaenge).remove(&self.1);
            }
        }
        let _ende = Aufraeumen(self, art);
        let steuerung = Steuerung::neu(&halt, |was, anteil| {
            let _ = kanal.send(Fortschritt { was: was.to_string(), anteil });
        });
        tun(&steuerung)
    }

    pub fn abbrechen(&self, art: Vorgang) {
        if let Some(halt) = sperre(&self.vorgaenge).get(&art) {
            halt.store(true, Ordering::Relaxed);
        }
    }

    /// Was beim Beenden verloren ginge
    pub fn laeuft_noch(&self) -> Option<&'static str> {
        let laufend = sperre(&self.vorgaenge);
        match laufend.keys().next()? {
            Vorgang::Import => {
                Some("Der Import ist noch nicht fertig. Was schon da ist, bleibt; den Rest holt der nächste Import.")
            }
            Vorgang::Stapeln => Some("Ein Stapel wird noch gerechnet. Er ginge verloren."),
            Vorgang::Sammeln | Vorgang::Titel => Some("Es werden noch Artikel geladen. Was schon da ist, bleibt."),
        }
    }
}

pub fn aufnahme(arbeitsordner: &Path, kennung: &str) -> Option<Aufnahme> {
    sternenwarte_kern::ordner::aufnahmen(arbeitsordner).into_iter().find(|a| a.kennung == kennung)
}

#[cfg(test)]
mod pruefung {
    use super::*;

    fn bild(wert: f32) -> Geladen {
        Geladen::neu(FloatBild::neu(2, 1, 1, vec![0.0, wert]), String::new(), None)
    }

    #[test]
    fn quellen_fuehren_nie_aus_dem_ordner() {
        assert_eq!(Quelle::aus("geraet/DWARF_RAW_A"), Some(Quelle::Geraet("DWARF_RAW_A".into())));
        for schlecht in ["geraet/../x", "geraet/..", "geraet/", "anders/A", "geraet"] {
            assert_eq!(Quelle::aus(schlecht), None, "{schlecht}");
        }
    }

    #[test]
    fn eigene_stapel_weichen_zuletzt() {
        let w = Werkstatt::default();
        w.merken(Quelle::Stapel("a".into()), bild(1.0));
        for i in 0..BILDER + 2 {
            w.merken(Quelle::Geraet(i.to_string()), bild(1.0));
        }
        assert!(w.da(&Quelle::Stapel("a".into())).is_some());
        assert!(w.da(&Quelle::Geraet("0".into())).is_none());
        assert_eq!(sperre(&w.bilder).len(), BILDER);
    }

    #[test]
    fn textur_reicht_von_null_bis_eins() {
        let t = bild(500.0).textur();
        let wert = |i: usize| f16::from_le_bytes([t[i * 2], t[i * 2 + 1]]).to_f32();
        assert_eq!((wert(0), wert(3), wert(4), wert(6)), (0.0, 1.0, 1.0, 1.0));
    }

    #[test]
    fn von_jeder_art_laeuft_nur_einer() {
        let w = Werkstatt::default();
        let kanal = Channel::new(|_| Ok(()));
        let ergebnis = w.ausfuehren(Vorgang::Import, &kanal, |s| {
            assert!(w.ausfuehren(Vorgang::Import, &kanal, |_| Ok(())).is_err());
            assert!(w.laeuft_noch().is_some());
            w.abbrechen(Vorgang::Import);
            s.pruefen().map_err(|e| e.to_string())
        });
        assert_eq!(ergebnis, Err("Abgebrochen".into()));
        assert!(w.laeuft_noch().is_none());
    }
}
