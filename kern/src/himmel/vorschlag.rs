//! Was sich in einer Nacht lohnt: Jedes Ziel bekommt eine Note aus Höhe, Dauer, Mondlicht, Größe im Bild und Helligkeit.

use super::gestirne::{abstand, blick, mond, mondphase, sonne};
use super::katalog::Objekt;
use super::nacht::{dunkelheit, Zeitraum, DUNKEL, MINUTE, TAG};
use super::optik::{Objektfilter, Sichtfeld};
use super::Ort;
use serde::Serialize;
use std::collections::HashSet;

/// Darunter stören Dunst, Dächer und Bäume
const NUTZBAR: f64 = 25.0;
const SCHRITT: f64 = 15.0 * MINUTE;
/// Bleibt weniger Dunkelheit übrig, geht es um die nächste Nacht
const REST: f64 = 60.0 * MINUTE;

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Vorschlag {
    pub objekt: Objekt,
    /// 0 bis 100
    pub note: f64,
    /// Zeit und Höhe des besten Stands, solange es dunkel ist
    pub zeit: f64,
    pub hoehe: f64,
    /// So lange steht das Ziel hoch genug
    pub minuten: f64,
    pub mondabstand: f64,
    /// Der Mond hellt den Himmel um das Ziel merklich auf
    pub mondlicht: bool,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Nachtplan {
    /// Mittag vor der Nacht
    pub mittag: f64,
    /// Ab jetzt nutzbare Dunkelheit; fehlt, wenn es gar nicht dunkel wird
    pub dunkel: Option<Zeitraum>,
    /// Die besten zuerst
    pub ziele: Vec<Vorschlag>,
}

/// Plan für die laufende Nacht, oder für die nächste, wenn diese fast vorbei ist. `mittag` ist der Mittag vor `zeit`.
pub fn nachtplan(
    objekte: &[Objekt],
    filter: &Objektfilter,
    feld: &Sichtfeld,
    ort: Ort,
    mittag: f64,
    zeit: f64,
) -> Nachtplan {
    let (mut mittag, mut dunkel) = (mittag, dunkle_zeit(mittag, ort));
    if dunkel.is_some_and(|d| d.bis - zeit < REST) {
        mittag += TAG;
        dunkel = dunkle_zeit(mittag, ort);
    }
    let dunkel = dunkel.map(|d| Zeitraum { von: d.von.max(zeit), bis: d.bis });
    let Some(d) = dunkel else { return Nachtplan { mittag, dunkel, ziele: Vec::new() } };

    let zeiten: Vec<f64> = (0..=((d.bis - d.von) / SCHRITT) as usize).map(|i| d.von + i as f64 * SCHRITT).collect();
    let monde: Vec<_> = zeiten.iter().map(|&t| (mond(t, ort), blick(mond(t, ort), t, ort).hoehe)).collect();
    let beleuchtet = mondphase((d.von + d.bis) / 2.0).beleuchtet;
    let mut ziele: Vec<Vorschlag> = objekte
        .iter()
        .filter(|o| o.groesse.is_some_and(|g| g > 0.0) && filter.ablehnung(o).is_none())
        .filter_map(|o| {
            let hoehen = zeiten.iter().map(|&t| blick(o.stelle(), t, ort).hoehe);
            let nutzbar = hoehen.clone().filter(|h| *h >= NUTZBAR).count();
            let (i, hoehe) = hoehen.enumerate().max_by(|a, b| a.1.total_cmp(&b.1))?;
            if nutzbar == 0 {
                return None;
            }
            let minuten = (nutzbar as f64 * SCHRITT / MINUTE).min((d.bis - d.von) / MINUTE);
            let (stelle, mondhoehe) = monde[i];
            let mondabstand = abstand(o.stelle(), stelle);
            let licht = if mondhoehe > 0.0 { beleuchtet * (1.0 - mondabstand / 150.0).max(0.1) } else { 0.0 };
            let note = 100.0
                * ((hoehe - 10.0) / 50.0).clamp(0.0, 1.0)
                * (0.5 + 0.5 * (minuten / 180.0).min(1.0))
                // Sternhaufen vertragen Mondlicht, Nebel und Galaxien kaum
                * (1.0 - licht * if o.art.contains("haufen") { 0.25 } else { 0.7 })
                * bildanteil(o.groesse? / 60.0 / feld.breite.min(feld.hoehe))
                * ((13.0 - o.mag.unwrap_or(9.0)) / 8.0).clamp(0.3, 1.0);
            Some(Vorschlag {
                objekt: o.clone(),
                note,
                zeit: zeiten[i],
                hoehe,
                minuten,
                mondabstand,
                mondlicht: licht > 0.35,
            })
        })
        .collect();
    ziele.sort_by(|a, b| b.note.total_cmp(&a.note));
    // Doppelsternhaufen stehen je Haufen im Verzeichnis, heißen aber gleich
    let mut namen = HashSet::new();
    ziele.retain(|v| namen.insert(v.objekt.name.clone()));
    Nachtplan { mittag, dunkel, ziele }
}

/// Am schönsten füllt ein Ziel ein gutes Stück des Bildes, ohne hinauszuragen.
fn bildanteil(anteil: f64) -> f64 {
    match anteil {
        a if a < 0.12 => 0.35 + a / 0.12 * 0.65,
        a if a <= 0.9 => 1.0,
        a => (1.0 - (a - 0.9) * 0.4).max(0.5),
    }
}

fn dunkle_zeit(mittag: f64, ort: Ort) -> Option<Zeitraum> {
    let zeiten: Vec<f64> = (0..=144).map(|i| mittag + i as f64 * 10.0 * MINUTE).collect();
    DUNKEL.iter().find_map(|&stufe| dunkelheit(&|t| blick(sonne(t), t, ort).hoehe, stufe, &zeiten))
}

#[cfg(test)]
mod pruefung {
    use super::super::katalog::Katalog;
    use super::super::optik::Instrument;
    use super::*;

    const ORT: Ort = Ort { breite: 52.52, laenge: 13.41 };
    /// 25. Dezember 2026, 12 Uhr MEZ
    const MITTAG: f64 = 1_798_196_400_000.0;

    fn plan(zeit: f64) -> Nachtplan {
        let i = &Instrument::vorgaben()[0];
        nachtplan(&Katalog::eingebaut().objekte, &Objektfilter::passend(i), &i.sichtfeld(), ORT, MITTAG, zeit)
    }

    #[test]
    fn im_winter_lohnen_sich_wintersternbilder() {
        let p = plan(MITTAG);
        assert_eq!(p.mittag, MITTAG);
        let vorn: Vec<&str> = p.ziele.iter().take(25).map(|v| v.objekt.name.as_str()).collect();
        assert!(vorn.contains(&"Andromedagalaxie") || vorn.contains(&"Plejaden"), "{vorn:?}");
        assert_eq!(p.ziele.iter().filter(|v| v.objekt.name == "h und Chi Persei").count(), 1);
        assert!(p.ziele.windows(2).all(|w| w[0].note >= w[1].note));
        let d = p.dunkel.unwrap();
        assert!(p.ziele.iter().all(|v| v.hoehe >= NUTZBAR && v.zeit >= d.von && v.zeit <= d.bis));
        assert!(p.ziele.iter().all(|v| (0.0..=100.0).contains(&v.note) && v.objekt.art != "Stern"));
    }

    #[test]
    fn gegen_morgen_geht_es_um_die_naechste_nacht() {
        let spaet = plan(MITTAG + 20.0 * 60.0 * MINUTE);
        assert_eq!(spaet.mittag, MITTAG + TAG);
        let mitten = plan(MITTAG + 12.0 * 60.0 * MINUTE);
        assert_eq!((mitten.mittag, mitten.dunkel.unwrap().von), (MITTAG, MITTAG + 12.0 * 60.0 * MINUTE));
    }
}
