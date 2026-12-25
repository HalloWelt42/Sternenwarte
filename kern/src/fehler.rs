//! Fehler des Kerns, in Worten, die so in der Oberfläche stehen können.

use std::path::{Path, PathBuf};

pub type Ergebnis<T> = Result<T, Fehler>;

#[derive(Debug, thiserror::Error)]
pub enum Fehler {
    #[error("{} lässt sich nicht lesen: {grund}", name(pfad))]
    Lesen { pfad: PathBuf, grund: String },
    #[error("{} lässt sich nicht schreiben: {grund}", name(pfad))]
    Schreiben { pfad: PathBuf, grund: String },
    #[error("{0}")]
    Inhalt(String),
    #[error("Abgebrochen")]
    Abgebrochen,
}

impl Fehler {
    pub fn lesen(pfad: &Path, grund: impl ToString) -> Self {
        Self::Lesen { pfad: pfad.to_path_buf(), grund: grund.to_string() }
    }
    pub fn schreiben(pfad: &Path, grund: impl ToString) -> Self {
        Self::Schreiben { pfad: pfad.to_path_buf(), grund: grund.to_string() }
    }
    pub fn inhalt(text: impl Into<String>) -> Self {
        Self::Inhalt(text.into())
    }
}

fn name(pfad: &Path) -> String {
    pfad.file_name().unwrap_or(pfad.as_os_str()).to_string_lossy().into_owned()
}
