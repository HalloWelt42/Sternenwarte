//! Kern der Sternenwarte: liest Aufnahmen, entwickelt und stapelt sie, rechnet den Himmel und verwaltet den
//! Wissensordner. Ohne Oberfläche und ohne Netz.
//!
//! Zeilen liegen überall von oben nach unten, so wie die Dateien des Teleskops sie liefern. Gedreht oder gespiegelt wird
//! erst bei der Ansicht und beim Export ([`ausgabe`]).

pub mod ausgabe;
pub mod bild;
pub mod entwickeln;
pub mod fehler;
pub mod himmel;
pub mod lesen;
pub mod ordner;
pub mod panorama;
pub mod stapeln;
pub mod statistik;
pub mod steuerung;
pub mod wiki;

pub use bild::FloatBild;
pub use fehler::{Ergebnis, Fehler};
pub use steuerung::Steuerung;
