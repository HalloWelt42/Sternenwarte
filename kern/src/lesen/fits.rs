//! FITS: ein Bild im ersten Block, 16 Bit ganzzahlig oder 32 Bit Fließkomma.

use crate::bild::Muster;
use crate::{Ergebnis, Fehler, FloatBild};
use rayon::prelude::*;
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

const BLOCK: usize = 2880;
const KARTE: usize = 80;
/// Mehr Kopfblöcke hat keine Aufnahme; danach ist die Datei keine
const KOPFBLOECKE: usize = 64;

#[derive(Debug, Clone)]
pub struct Kopf {
    pub karten: HashMap<String, String>,
    pub bits: i32,
    pub breite: usize,
    pub hoehe: usize,
    pub ebenen: usize,
    versatz: f64,
    faktor: f64,
    beginn: usize,
}

impl Kopf {
    pub fn zahl(&self, name: &str) -> Option<f64> {
        self.karten.get(name)?.parse().ok()
    }
    pub fn text(&self, name: &str) -> Option<&str> {
        self.karten.get(name).map(String::as_str).filter(|t| !t.is_empty())
    }
}

pub fn lesen(pfad: &Path) -> Ergebnis<FloatBild> {
    let inhalt = std::fs::read(pfad).map_err(|e| Fehler::lesen(pfad, e))?;
    aus_bytes(&inhalt).map_err(|grund| Fehler::lesen(pfad, grund))
}

/// Liest nur den Kopf, ohne die Bilddaten zu laden.
pub fn kopf(pfad: &Path) -> Ergebnis<Kopf> {
    let datei = std::fs::File::open(pfad).map_err(|e| Fehler::lesen(pfad, e))?;
    let mut anfang = Vec::new();
    let mut datei = datei.take((KOPFBLOECKE * BLOCK) as u64);
    loop {
        let vorher = anfang.len();
        (&mut datei).take(BLOCK as u64).read_to_end(&mut anfang).map_err(|e| Fehler::lesen(pfad, e))?;
        match kopf_aus(&anfang) {
            Ok(kopf) => return Ok(kopf),
            Err(grund) if anfang.len() == vorher => return Err(Fehler::lesen(pfad, grund)),
            Err(_) => {}
        }
    }
}

pub fn aus_bytes(inhalt: &[u8]) -> Result<FloatBild, String> {
    let kopf = kopf_aus(inhalt)?;
    let anzahl = kopf.breite * kopf.hoehe * kopf.ebenen;
    let breite = match kopf.bits {
        16 => 2,
        -32 => 4,
        andere => return Err(format!("{andere} Bit je Pixel kennt die Sternenwarte nicht")),
    };
    let daten = inhalt.get(kopf.beginn..kopf.beginn + anzahl * breite).ok_or("Die Datei ist unvollständig")?;
    let (faktor, versatz) = (kopf.faktor, kopf.versatz);
    let umrechnen = |w: f64| (w * faktor + versatz) as f32;
    let werte: Vec<f32> = if kopf.bits == 16 {
        daten.par_chunks_exact(2).map(|b| umrechnen(i16::from_be_bytes([b[0], b[1]]) as f64)).collect()
    } else {
        daten.par_chunks_exact(4).map(|b| umrechnen(f32::from_be_bytes([b[0], b[1], b[2], b[3]]) as f64)).collect()
    };
    let mut bild = if kopf.ebenen == 3 {
        FloatBild::neu(kopf.breite, kopf.hoehe, 3, werte)
    } else {
        // Weitere Ebenen, die kein Farbbild ergeben, bleiben außen vor
        let mut werte = werte;
        werte.truncate(kopf.breite * kopf.hoehe);
        FloatBild::neu(kopf.breite, kopf.hoehe, 1, werte)
    };
    if bild.kanaele == 1 {
        bild.muster = kopf.text("BAYERPAT").and_then(Muster::aus_text);
    }
    Ok(bild)
}

fn kopf_aus(inhalt: &[u8]) -> Result<Kopf, String> {
    let mut karten = HashMap::new();
    let mut beginn = None;
    'bloecke: for (nummer, block) in inhalt.as_chunks::<BLOCK>().0.iter().take(KOPFBLOECKE).enumerate() {
        for karte in block.as_chunks::<KARTE>().0 {
            let name = String::from_utf8_lossy(&karte[..8]).trim().to_string();
            if name == "END" {
                beginn = Some((nummer + 1) * BLOCK);
                break 'bloecke;
            }
            if &karte[8..10] == b"= " {
                karten.insert(name, wert(&String::from_utf8_lossy(&karte[10..])));
            }
        }
    }
    let beginn = beginn.filter(|_| karten.contains_key("SIMPLE")).ok_or("Das ist keine FITS-Datei")?;
    let ganz = |name: &str| karten.get(name).and_then(|w: &String| w.parse::<i64>().ok());
    let pflicht = |name: &str| ganz(name).ok_or_else(|| format!("Im Kopf fehlt {name}"));
    let achsen = pflicht("NAXIS")?;
    if achsen < 2 {
        return Err("Die Datei enthält kein Bild".into());
    }
    let mass = |name: &str| pflicht(name).and_then(|w| usize::try_from(w).map_err(|_| format!("{name} ist ungültig")));
    let zahl = |name: &str, sonst: f64| karten.get(name).and_then(|w| w.parse().ok()).unwrap_or(sonst);
    let (bits, breite, hoehe) = (pflicht("BITPIX")? as i32, mass("NAXIS1")?, mass("NAXIS2")?);
    if breite == 0 || hoehe == 0 || breite.saturating_mul(hoehe) > 1 << 30 {
        return Err("Die Bildgröße ist ungültig".into());
    }
    let ebenen = if achsen > 2 { mass("NAXIS3")?.clamp(1, 64) } else { 1 };
    let (versatz, faktor) = (zahl("BZERO", 0.0), zahl("BSCALE", 1.0));
    Ok(Kopf { bits, breite, hoehe, ebenen, versatz, faktor, beginn, karten })
}

/// Der Wert einer Karte ohne Bemerkung. In Texten steht ein doppelter Strich für einen einfachen.
fn wert(rest: &str) -> String {
    let rest = rest.trim();
    let Some(text) = rest.strip_prefix('\'') else {
        return rest.split('/').next().unwrap_or("").trim().to_string();
    };
    let mut aus = String::new();
    let mut zeichen = text.chars().peekable();
    while let Some(z) = zeichen.next() {
        if z == '\'' && zeichen.next_if_eq(&'\'').is_none() {
            break;
        }
        aus.push(z);
    }
    aus.trim_end().to_string()
}

#[cfg(test)]
mod pruefung {
    use super::*;

    fn datei(karten: &[&str], daten: &[u8]) -> Vec<u8> {
        let mut aus: Vec<u8> = karten.iter().chain(&["END"]).flat_map(|k| format!("{k:<80}").into_bytes()).collect();
        aus.resize(aus.len().next_multiple_of(BLOCK), b' ');
        aus.extend(daten);
        aus.resize(aus.len().next_multiple_of(BLOCK), 0);
        aus
    }

    const KOPF: [&str; 7] = [
        "SIMPLE  =                    T / Standard",
        "BITPIX  =                   16",
        "NAXIS   =                    2",
        "NAXIS1  =                    2",
        "NAXIS2  =                    2",
        "BZERO   =                32768",
        "BAYERPAT= 'RGGB    '           / Muster",
    ];

    #[test]
    fn ganzzahlen_mit_versatz_von_oben_nach_unten() {
        let daten: Vec<u8> = [-32768i16, -32767, 0, 32767].iter().flat_map(|w| w.to_be_bytes()).collect();
        let bild = aus_bytes(&datei(&KOPF, &daten)).unwrap();
        assert_eq!(bild.daten, vec![0.0, 1.0, 32768.0, 65535.0]);
        assert_eq!(bild.muster, Muster::aus_text("RGGB"));
    }

    #[test]
    fn schraegstrich_und_strich_im_text() {
        assert_eq!(wert("'1/400   '   / Zeit"), "1/400");
        assert_eq!(wert("'O''Hara'"), "O'Hara");
        assert_eq!(wert("   15. / [s] Zeit"), "15.");
    }

    #[test]
    fn klare_worte_bei_kaputten_dateien() {
        assert!(aus_bytes(b"irgendwas").unwrap_err().contains("keine FITS-Datei"));
        assert!(aus_bytes(&datei(&KOPF, &[])[..BLOCK]).unwrap_err().contains("unvollständig"));
    }
}
