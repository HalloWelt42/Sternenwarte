//! Bilder für die Oberfläche unter dem eigenen Schema `sternenwarte:`.
//!
//! - `/bild/<Quelle>/<Kennung>`: lineare Werte für die Grafikkarte, siehe [`crate::werkstatt::Geladen::textur`]
//! - `/stil/<Stil>/<Quelle>/<Kennung>`: kleine Vorschau eines Stils, JPEG
//! - `/vorschau/<Aufnahme oder Panorama>`: kleines Bild für die Liste
//! - `/wissen/<Breite>/<Artikel>/<Datei>`: Bild eines Artikels, auf diese Breite
//!   verkleinert; `-` als Datei steht für das gewählte oder erste Bild
//! - `/sterne`: Sternkatalog für die Karte, je Stern vier f32

use crate::ablage::Ablage;
use crate::werkstatt::{self, Quelle, Werkstatt};
use std::io::Write;
use std::path::Path;
use sternenwarte_kern::ausgabe::{datei_ersetzen, jpeg, Ausrichtung};
use sternenwarte_kern::entwickeln::{stile, Tafel};
use sternenwarte_kern::himmel::katalog::Sternkatalog;
use sternenwarte_kern::panorama::panoramen;
use sternenwarte_kern::wiki::{bildart, quelle::entschluesselt};
use tauri::http::{Response, StatusCode};
use tauri::{AppHandle, Manager};

pub const SCHEMA: &str = "sternenwarte";
const ROH: &str = "application/octet-stream";
const JPEG: &str = "image/jpeg";

/// Antwortet auf eine Anfrage. Rechnet, läuft also in einem eigenen Faden.
pub fn antworten(app: &AppHandle, weg: &str) -> Response<Vec<u8>> {
    let teile: Vec<String> = weg.trim_matches('/').split('/').map(entschluesselt).collect();
    let teile: Vec<&str> = teile.iter().map(String::as_str).collect();
    let (ablage, werkstatt) = (app.state::<Ablage>(), app.state::<Werkstatt>());
    let ergebnis = match teile.as_slice() {
        ["bild", art, kennung] => Quelle::aus(&format!("{art}/{kennung}"))
            .and_then(|q| werkstatt.da(&q))
            .map(|g| (ROH.to_string(), g.textur())),
        ["stil", stil, art, kennung] => {
            Quelle::aus(&format!("{art}/{kennung}")).and_then(|q| stilbild(&werkstatt, stil, &q))
        }
        ["vorschau", kennung] => vorschau(&ablage, kennung),
        ["wissen", breite, artikel, datei] => breite.parse().ok().and_then(|b| wissensbild(&ablage, artikel, datei, b)),
        ["sterne"] => Some((ROH.to_string(), Sternkatalog::eingebaut().als_bytes(99.0))),
        _ => None,
    };
    let antwort = Response::builder().header("access-control-allow-origin", "*");
    let antwort = match ergebnis {
        Some((art, inhalt)) => antwort.header("content-type", art).body(inhalt),
        None => antwort.status(StatusCode::NOT_FOUND).body(Vec::new()),
    };
    antwort.expect("Kopfzeilen sind fest")
}

fn stilbild(werkstatt: &Werkstatt, stil: &str, quelle: &Quelle) -> Option<(String, Vec<u8>)> {
    let geladen = werkstatt.da(quelle)?;
    let stil = stile().into_iter().find(|s| s.kennung == stil)?;
    // Dieselben Grundwerte wie das große Bild, sonst sähe die Vorschau anders aus als das Ergebnis
    let tafel = Tafel::neu(&geladen.grund, &stil.werte);
    Some((JPEG.into(), jpeg(&geladen.klein, &tafel, Ausrichtung::default(), 85).ok()?))
}

fn vorschau(ablage: &Ablage, kennung: &str) -> Option<(String, Vec<u8>)> {
    let wurzel = ablage.einstellungen().arbeitsordner?;
    let datei = match werkstatt::aufnahme(&wurzel, kennung) {
        Some(a) => a.vorschau,
        None => panoramen(&wurzel).into_iter().find(|p| p.kennung == kennung)?.vorschau,
    }?;
    verkleinert(ablage, &datei, 400)
}

fn wissensbild(ablage: &Ablage, artikel: &str, datei: &str, breite: u32) -> Option<(String, Vec<u8>)> {
    let wissen = ablage.wissensordner();
    let pfad = if datei == "-" {
        let gewaehlt = ablage.einstellungen().bilder.get(artikel).map(|b| wissen.ordner(artikel).join(b));
        gewaehlt.filter(|b| b.is_file()).or_else(|| wissen.bilder(artikel).into_iter().next())?
    } else {
        // Nur ein reiner Dateiname, nichts außerhalb des Artikels
        wissen.ordner(artikel).join(Path::new(datei).file_name()?)
    };
    verkleinert(ablage, &pfad, breite.clamp(64, 3000))
}

/// Verkleinert ein Bild und merkt sich das Ergebnis im Zwischenspeicher. Vektorbilder gehen unverändert durch.
fn verkleinert(ablage: &Ablage, datei: &Path, breite: u32) -> Option<(String, Vec<u8>)> {
    let stand = datei.metadata().ok()?;
    let geaendert = stand.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis();
    let ordner = ablage.speicher.join("bilder");
    let gemerkt = ordner.join(format!("{:016x}-{geaendert}-{breite}", pruefsumme(&datei.to_string_lossy())));
    if let Ok(inhalt) = std::fs::read(&gemerkt) {
        return Some((art_von(&inhalt)?, inhalt));
    }
    let roh = std::fs::read(datei).ok()?;
    if bildart(&roh)? == "svg" {
        return Some(("image/svg+xml".into(), roh));
    }
    let mut leser = image::ImageReader::new(std::io::Cursor::new(&roh)).with_guessed_format().ok()?;
    leser.no_limits();
    let bild = leser.decode().ok()?;
    let klein_genug = bild.width() <= breite;
    // TIFF zeigt nicht jede Oberfläche, deshalb geht es nie unverändert durch
    let inhalt = if klein_genug && bildart(&roh)? != "tif" {
        roh
    } else {
        let breite = breite.min(bild.width());
        let hoehe = (bild.height() as u64 * breite as u64 / bild.width() as u64).max(1) as u32;
        let klein = bild.thumbnail_exact(breite, hoehe);
        let mut aus = Vec::new();
        if klein.color().has_alpha() {
            klein.write_to(&mut std::io::Cursor::new(&mut aus), image::ImageFormat::Png).ok()?;
        } else {
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut aus, 88).encode_image(&klein.to_rgb8()).ok()?;
        }
        aus
    };
    if std::fs::create_dir_all(&ordner).is_ok() {
        let _ = datei_ersetzen(&gemerkt, |d| d.write_all(&inhalt).map_err(|e| e.to_string()));
    }
    Some((art_von(&inhalt)?, inhalt))
}

fn art_von(inhalt: &[u8]) -> Option<String> {
    Some(match bildart(inhalt)? {
        "jpg" => JPEG.into(),
        "svg" => "image/svg+xml".into(),
        art => format!("image/{art}"),
    })
}

/// FNV-1a: bleibt von Start zu Start gleich, anders als der Hash der Standardbibliothek
fn pruefsumme(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}
