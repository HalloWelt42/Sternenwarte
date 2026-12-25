//! Aufnahmen vom Teleskop oder einem anderen Ordner in den Arbeitsordner kopieren.
//!
//! Vorhandene Dateien werden nie überschrieben. Jede Datei bekommt ihren Namen erst, wenn sie vollständig ist; nach
//! einem Abbruch holt der nächste Import nur, was noch fehlt.

use super::{aufnahmen, name, unterordner, VORSILBE};
use crate::{Ergebnis, Fehler, Steuerung};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const PANORAMA: &str = "DWARF_PANORAMA_";

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Importbericht {
    pub neu: u32,
    /// Unvollständige Aufnahmen, denen Dateien fehlten
    pub ergaenzt: u32,
    pub schon_da: u32,
    pub dateien: u32,
    #[cfg_attr(feature = "vertrag", ts(type = "number"))]
    pub bytes: u64,
    /// Dateien, die sich nicht kopieren ließen, mit Grund
    pub fehler: Vec<String>,
}

struct Kopie {
    von: PathBuf,
    nach: PathBuf,
    bytes: u64,
}

pub fn importieren(quelle: &Path, arbeitsordner: &Path, steuerung: &Steuerung) -> Ergebnis<Importbericht> {
    if !quelle.is_dir() {
        return Err(Fehler::inhalt("Die Quelle ist nicht da. Ist das Teleskop angeschlossen?"));
    }
    if arbeitsordner.starts_with(quelle) || quelle.starts_with(arbeitsordner) {
        return Err(Fehler::inhalt("Quelle und Arbeitsordner liegen ineinander"));
    }
    steuerung.weiter("Vergleichen", 0.0)?;
    let mut bericht = Importbericht::default();
    let kopien = planen(quelle, arbeitsordner, &mut bericht);
    let gesamt = kopien.iter().map(|k| k.bytes).sum::<u64>().max(1);
    let mut erledigt = 0;
    for (i, kopie) in kopien.iter().enumerate() {
        let was = format!("Datei {} von {}", i + 1, kopien.len());
        steuerung.weiter(&was, erledigt as f64 / gesamt as f64)?;
        match kopieren(kopie) {
            Ok(()) => {
                bericht.dateien += 1;
                bericht.bytes += kopie.bytes;
            }
            Err(e) => bericht.fehler.push(format!("{}: {e}", name(&kopie.von))),
        }
        erledigt += kopie.bytes;
    }
    Ok(bericht)
}

fn planen(quelle: &Path, arbeitsordner: &Path, bericht: &mut Importbericht) -> Vec<Kopie> {
    let vorhanden: HashMap<String, PathBuf> =
        aufnahmen(arbeitsordner).into_iter().map(|a| (a.kennung, a.ordner)).collect();
    // Aufbau wie auf dem Teleskop; liegen die Aufnahmen schon lose im Arbeitsordner, bleibt es dabei
    let lose = vorhanden.values().any(|p| p.parent() == Some(arbeitsordner));
    let astro = if lose { arbeitsordner.to_path_buf() } else { arbeitsordner.join("Astronomy") };
    let mut kopien = Vec::new();
    let mut aufnehmen = |von: &Path, nach: &Path, kopien: &mut Vec<Kopie>| {
        let neu = !nach.exists();
        let vorher = kopien.len();
        fehlende(von, nach, kopien);
        match (neu, kopien.len() > vorher) {
            (true, _) => bericht.neu += 1,
            (false, true) => bericht.ergaenzt += 1,
            (false, false) => bericht.schon_da += 1,
        }
    };
    let mut offen = vec![(quelle.to_path_buf(), 0)];
    while let Some((ordner, tiefe)) = offen.pop() {
        let n = name(&ordner);
        if n.starts_with(VORSILBE) {
            let nach = vorhanden.get(&n).cloned().unwrap_or_else(|| astro.join(&n));
            aufnehmen(&ordner, &nach, &mut kopien);
        } else if n.starts_with(PANORAMA) {
            aufnehmen(&ordner, &arbeitsordner.join("Panoramas").join(&n), &mut kopien);
        } else if n == "CALI_FRAME" {
            fehlende(&ordner, &astro.join(&n), &mut kopien);
        } else if tiefe < super::TIEFE {
            offen.extend(unterordner(&ordner).into_iter().map(|u| (u, tiefe + 1)));
        }
    }
    kopien
}

/// Alle Dateien unter `von`, die unter `nach` noch nicht stehen
fn fehlende(von: &Path, nach: &Path, kopien: &mut Vec<Kopie>) {
    let mut eintraege: Vec<_> = std::fs::read_dir(von).into_iter().flatten().flatten().collect();
    eintraege.sort_by_key(|e| e.file_name());
    for e in eintraege {
        let ziel = nach.join(e.file_name());
        let Ok(angaben) = e.metadata() else { continue };
        if name(&e.path()).starts_with('.') {
            continue;
        }
        if angaben.is_dir() {
            fehlende(&e.path(), &ziel, kopien);
        } else if angaben.is_file() && !ziel.exists() {
            kopien.push(Kopie { von: e.path(), nach: ziel, bytes: angaben.len() });
        }
    }
}

fn kopieren(kopie: &Kopie) -> std::io::Result<()> {
    let ordner = kopie.nach.parent().unwrap_or(Path::new("/"));
    std::fs::create_dir_all(ordner)?;
    let teil = ordner.join(format!(".{}.teil", name(&kopie.nach)));
    let ablauf = || {
        let bytes = std::fs::copy(&kopie.von, &teil)?;
        if bytes != kopie.bytes {
            return Err(std::io::Error::other("nur teilweise gelesen"));
        }
        std::fs::rename(&teil, &kopie.nach)
    };
    ablauf().inspect_err(|_| {
        let _ = std::fs::remove_file(&teil);
    })
}

#[cfg(test)]
mod pruefung {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    const A: &str = "DWARF_RAW_TELE_M 31_EXP_15_GAIN_60_2026-08-17-01-16-12-632";

    fn legen(wo: &Path, pfad: &str, inhalt: &str) {
        let p = wo.join(pfad);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, inhalt).unwrap();
    }

    fn quelle() -> tempfile::TempDir {
        let q = tempfile::tempdir().unwrap();
        for (p, i) in [("1.fits", "eins"), ("2.fits", "zwei"), ("Thumbnail/1.jpg", "klein"), (".DS_Store", "x")] {
            legen(q.path(), &format!("Astronomy/{A}/{p}"), i);
        }
        legen(q.path(), "Astronomy/CALI_FRAME/dark/cam_0/dark_exp_15.fits", "d");
        legen(q.path(), "Panoramas/DWARF_PANORAMA_2026-05-25-01-16-20-584/00_00.jpg", "p");
        q
    }

    #[test]
    fn holt_alles_und_beim_zweiten_mal_nichts() {
        let (q, z) = (quelle(), tempfile::tempdir().unwrap());
        let erst = importieren(q.path(), z.path(), &Steuerung::still()).unwrap();
        assert_eq!((erst.neu, erst.dateien, erst.fehler.len()), (2, 5, 0));
        assert!(z.path().join("Astronomy").join(A).join("Thumbnail/1.jpg").exists());
        assert!(z.path().join("Panoramas/DWARF_PANORAMA_2026-05-25-01-16-20-584/00_00.jpg").exists());
        let dann = importieren(q.path(), z.path(), &Steuerung::still()).unwrap();
        assert_eq!((dann.neu, dann.schon_da, dann.dateien), (0, 2, 0));
    }

    #[test]
    fn ergaenzt_unvollstaendige_und_ueberschreibt_nie() {
        let (q, z) = (quelle(), tempfile::tempdir().unwrap());
        legen(z.path(), &format!("Astronomy/{A}/1.fits"), "eigenes");
        let b = importieren(q.path(), z.path(), &Steuerung::still()).unwrap();
        assert_eq!((b.neu, b.ergaenzt), (1, 1));
        let lesen = |d| std::fs::read_to_string(z.path().join("Astronomy").join(A).join(d)).unwrap();
        assert_eq!((lesen("1.fits"), lesen("2.fits")), ("eigenes".into(), "zwei".into()));
    }

    #[test]
    fn nach_einem_abbruch_macht_der_naechste_weiter() {
        let (q, z) = (quelle(), tempfile::tempdir().unwrap());
        let halt = AtomicBool::new(false);
        let steuerung = Steuerung::neu(&halt, |was, _| halt.store(was.starts_with("Datei 2"), Ordering::Relaxed));
        assert!(matches!(importieren(q.path(), z.path(), &steuerung), Err(Fehler::Abgebrochen)));
        let b = importieren(q.path(), z.path(), &Steuerung::still()).unwrap();
        assert!(b.dateien > 0 && b.dateien < 5);
        assert_eq!(importieren(q.path(), z.path(), &Steuerung::still()).unwrap().dateien, 0);
    }

    #[test]
    fn nie_in_sich_selbst() {
        let q = quelle();
        assert!(importieren(q.path(), &q.path().join("Astronomy"), &Steuerung::still()).is_err());
        assert!(importieren(&q.path().join("weg"), q.path(), &Steuerung::still()).is_err());
    }
}
