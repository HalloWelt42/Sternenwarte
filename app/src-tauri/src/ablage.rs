//! Was die App dauerhaft behält, als lesbare JSON-Dateien. Geschrieben wird erst daneben und dann getauscht, damit ein
//! Absturz nie eine halbe Datei hinterlässt.

use crate::vertrag::Einstellungen;
use serde::{de::DeserializeOwned, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use sternenwarte_kern::ausgabe::datei_ersetzen;
use sternenwarte_kern::wiki::Wissensordner;

pub struct Ablage {
    ordner: PathBuf,
    /// Darf jederzeit gelöscht werden
    pub speicher: PathBuf,
    einstellungen: Mutex<Einstellungen>,
}

impl Ablage {
    pub fn neu(ordner: PathBuf, speicher: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(&ordner)?;
        std::fs::create_dir_all(&speicher)?;
        let einstellungen = Mutex::new(laden(&ordner.join("einstellungen.json")).unwrap_or_default());
        Ok(Self { einstellungen, ordner, speicher })
    }

    fn sperre(&self) -> MutexGuard<'_, Einstellungen> {
        self.einstellungen.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn einstellungen(&self) -> Einstellungen {
        self.sperre().clone()
    }

    pub fn setzen(&self, neu: Einstellungen) -> Result<(), String> {
        let mut jetzt = self.sperre();
        sichern(&self.ordner.join("einstellungen.json"), &neu)?;
        *jetzt = neu;
        Ok(())
    }

    /// Artikel liegen beim Material, damit sie mit ihm umziehen.
    pub fn wissensordner(&self) -> Wissensordner {
        let wurzel = self.sperre().arbeitsordner.clone().unwrap_or_else(|| self.ordner.clone());
        Wissensordner::neu(wurzel.join("wiki"))
    }

    pub fn titel(&self) -> Vec<String> {
        laden(&self.ordner.join("wissenstitel.json")).unwrap_or_default()
    }

    pub fn titel_sichern(&self, titel: &[String]) -> Result<(), String> {
        sichern(&self.ordner.join("wissenstitel.json"), &titel)
    }
}

/// Eine kaputte Datei bleibt daneben liegen, statt überschrieben zu werden.
fn laden<T: DeserializeOwned>(datei: &Path) -> Option<T> {
    let text = std::fs::read_to_string(datei).ok()?;
    serde_json::from_str(&text).map_err(|_| std::fs::rename(datei, datei.with_extension("kaputt.json"))).ok()
}

fn sichern(datei: &Path, wert: &impl Serialize) -> Result<(), String> {
    let text = serde_json::to_string_pretty(wert).map_err(|e| e.to_string())?;
    datei_ersetzen(datei, |d| d.write_all(text.as_bytes()).map_err(|e| e.to_string())).map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn einstellungen_bleiben_und_vertragen_luecken() {
        let wo = tempfile::tempdir().unwrap();
        let neu = || Ablage::neu(wo.path().join("a"), wo.path().join("b")).unwrap();
        let e = Einstellungen { schrift: 2, ..Default::default() };
        neu().setzen(e.clone()).unwrap();
        assert_eq!(neu().einstellungen(), e);
        std::fs::write(wo.path().join("a/einstellungen.json"), r#"{"schrift":1,"frueher":true}"#).unwrap();
        assert_eq!(neu().einstellungen(), Einstellungen { schrift: 1, ..Default::default() });
        std::fs::write(wo.path().join("a/einstellungen.json"), "{halb").unwrap();
        assert_eq!(neu().einstellungen(), Einstellungen::default());
        assert!(wo.path().join("a/einstellungen.kaputt.json").exists());
    }
}
