//! Schreibt die Daten für den drehenden Himmel der Projektseite und für die Karte der Seite Draußen: seite <Ordner>
//! Sterne, Sternbilder und Ziele kommen aus den Verzeichnissen der App, Sonne und Mond aus ihrer Rechnung.
use serde_json::json;
use sternenwarte_kern::himmel::katalog::{sternbilder, Katalog, Sternkatalog};
use sternenwarte_kern::himmel::{himmelslage, Ort};

/// So weit reicht das bloße Auge an einem dunklen Ort, dazu ein wenig mehr für die Milchstraße
const BIS_HELLIGKEIT: f32 = 7.0;
const NAMEN_BIS: f32 = 2.6;
/// Wie in der App
const KARTENNAMEN_BIS: f32 = 3.0;
/// Berlin
const ORT: Ort = Ort { breite: 52.52, laenge: 13.41 };
/// 12. Januar 2027, 15 Uhr UTC: kurz vor Sonnenuntergang, ein schmaler Mond am Abendhimmel
const BEGINN: f64 = 1_799_766_000_000.0;
const STUNDE: f64 = 3_600_000.0;
const STUNDEN: usize = 24 * 28;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let ziel = std::path::PathBuf::from(std::env::args().nth(1).ok_or("Ordner fehlt")?);
    std::fs::create_dir_all(&ziel)?;
    let sterne = Sternkatalog::eingebaut();
    std::fs::write(ziel.join("sterne.bin"), sterne.als_bytes(BIS_HELLIGKEIT))?;
    let lagen: Vec<_> = (0..=STUNDEN).map(|i| himmelslage(BEGINN + i as f64 * STUNDE, ORT)).collect();
    let objekte: Vec<_> = Katalog::eingebaut().objekte.iter().filter(|o| o.groesse.is_some()).collect();
    let himmel = json!({
        "ort": ORT, "beginn": BEGINN, "schritt": STUNDE, "lagen": lagen,
        "sternnamen": sterne.helle_namen(NAMEN_BIS), "sternbilder": sternbilder(), "objekte": objekte,
    });
    std::fs::write(ziel.join("himmel.json"), himmel.to_string())?;
    let karte = json!({ "sternnamen": sterne.helle_namen(KARTENNAMEN_BIS), "sternbilder": sternbilder() });
    std::fs::write(ziel.join("karte.json"), karte.to_string())?;
    Ok(())
}
