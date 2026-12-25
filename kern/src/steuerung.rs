//! Fortschritt und Abbruch langer Vorgänge.

use crate::{Ergebnis, Fehler};
use std::sync::atomic::{AtomicBool, Ordering};

/// Was gerade geschieht und wie weit es ist (0 bis 1).
type Melder<'a> = Box<dyn Fn(&str, f64) + Sync + 'a>;

pub struct Steuerung<'a> {
    halt: Option<&'a AtomicBool>,
    melder: Option<Melder<'a>>,
}

impl<'a> Steuerung<'a> {
    pub fn neu(halt: &'a AtomicBool, melder: impl Fn(&str, f64) + Sync + 'a) -> Self {
        Self { halt: Some(halt), melder: Some(Box::new(melder)) }
    }

    /// Ohne Meldungen und ohne Abbruch
    pub fn still() -> Self {
        Self { halt: None, melder: None }
    }

    /// Meldet den Stand; bricht ab, wenn es gewünscht ist.
    pub fn weiter(&self, was: &str, anteil: f64) -> Ergebnis<()> {
        self.pruefen()?;
        if let Some(melder) = &self.melder {
            melder(was, anteil.clamp(0.0, 1.0));
        }
        Ok(())
    }

    pub fn pruefen(&self) -> Ergebnis<()> {
        if self.halt.is_some_and(|h| h.load(Ordering::Relaxed)) {
            return Err(Fehler::Abgebrochen);
        }
        Ok(())
    }
}
